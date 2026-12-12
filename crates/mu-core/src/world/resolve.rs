//! The resolver: it builds the chain of each world, merges the fields with `figment2`,
//! accumulates the rules and the scripts, and checks the result.

use crate::rules::Rules;
use std::collections::BTreeMap;

use crate::framer::Charset;
use crate::id::WorldId;
use crate::secret::SecretRef;
use crate::tls::FingerprintError;

use super::builtin::built_in_layers;
use super::check::{SERVER_SECRET, check_first_wait, check_layer};
use super::error::ConfigError;
use super::layer::{
    AntiIdleFields, DisableFields, KeepaliveFields, Layer, LayerFields, LayerKey, LayerOrigin,
    LayerSource, LoginFields, NamesFields, ReconnectFields, TlsFields,
};
use super::merge::merge_layers;
use super::{
    AntiIdle, Backoff, Entry, Keepalive, KeepaliveMode, LineBreak, Login, MatchKib, Names,
    Reconnect, ReconnectMode, ResolvedWorld, Script, TlsSettings, WorldDefaults,
};

/// The paths of the fields that a resolved world can have, in the order of `mu world show`. A
/// field of [`LayerFields`] that is not here gets no source.
pub const FIELD_PATHS: &[&str] = &[
    "host",
    "port",
    "autoconnect",
    "charset",
    "columns",
    "rows",
    "line_break",
    "match_kib",
    "tls.enabled",
    "tls.pin",
    "login.template",
    "login.name",
    "login.secret",
    "keepalive.mode",
    "keepalive.seconds",
    "anti_idle.mode",
    "anti_idle.command",
    "anti_idle.seconds",
    "reconnect.mode",
    "reconnect.initial",
    "reconnect.max",
    "reconnect.attempts",
    "names.commands",
    "names.patterns",
];

/// The field of the ids of the rules that a layer disables.
const DISABLE_RULES: &str = "disable.rules";

/// The field of the ids of the scripts that a layer disables.
const DISABLE_SCRIPTS: &str = "disable.scripts";

/// Resolves each world of the layers of `sources`, in the order of their ids.
///
/// The resolver reads no secret.
///
/// # Errors
///
/// The first error of a layer, a chain, the merge or a world. It names the file or the world,
/// and the field.
pub fn resolve(sources: &[&dyn LayerSource]) -> Result<Vec<ResolvedWorld>, ConfigError> {
    resolve_with_global(sources).map(|(worlds, _)| worlds)
}

/// What the global layer alone gives. With no global layer, it is empty.
#[derive(Clone, Debug, Default)]
pub struct GlobalLayer {
    /// The line rules.
    pub rules: Rules,
    /// The scripts, in the byte order of their file names.
    pub scripts: Vec<Script>,
}

/// Resolves each world as [`resolve`] does, and also gives the line rules and the scripts of
/// the global layer alone.
///
/// # Errors
///
/// The errors of [`resolve`].
pub fn resolve_with_global(
    sources: &[&dyn LayerSource],
) -> Result<(Vec<ResolvedWorld>, GlobalLayer), ConfigError> {
    let mut layers = Vec::new();
    for source in sources {
        layers.extend(source.layers()?);
    }
    resolve_layers(&layers, &built_in_layers()?)
}

/// Resolves each world of `layers` with the built-in types `built_in`.
fn resolve_layers(
    layers: &[Layer],
    built_in: &[Layer],
) -> Result<(Vec<ResolvedWorld>, GlobalLayer), ConfigError> {
    for layer in layers {
        check_layer(layer)?;
    }
    for layer in layers {
        if let LayerKey::Type(name) = &layer.key
            && built_in.iter().any(|built| built.key == layer.key)
        {
            return Err(ConfigError::new(
                &layer.origin,
                format!("{name} is the name of a built-in type"),
            ));
        }
    }
    let index = Index::new(layers, built_in);
    if let Some(global) = index.global {
        check_global_disable(global, built_in)?;
    }
    for layer in layers {
        if matches!(layer.key, LayerKey::Game(_) | LayerKey::Type(_)) {
            index.types_of(layer)?;
        }
    }
    let mut worlds = Vec::new();
    for layer in layers {
        if let LayerKey::Character(id) = &layer.key {
            let chain = index.chain(id, layer)?;
            worlds.push(world(id.clone(), &chain)?);
        }
    }
    worlds.sort_by(|a, b| a.id.cmp(&b.id));
    let global: Vec<&Layer> = index.global.into_iter().collect();
    let global = GlobalLayer {
        rules: Rules::new(accumulate_rules(&global)?)?,
        scripts: accumulate_scripts(&global)?,
    };
    Ok((worlds, global))
}

/// The layers by what they configure.
struct Index<'a> {
    global: Option<&'a Layer>,
    types: BTreeMap<&'a str, &'a Layer>,
    games: BTreeMap<&'a str, &'a Layer>,
    plugins: Vec<&'a Layer>,
}

impl<'a> Index<'a> {
    fn new(layers: &'a [Layer], built_in: &'a [Layer]) -> Self {
        let mut index = Self {
            global: None,
            types: BTreeMap::new(),
            games: BTreeMap::new(),
            plugins: Vec::new(),
        };
        for layer in built_in.iter().chain(layers) {
            match &layer.key {
                LayerKey::Global => index.global = Some(layer),
                LayerKey::Type(name) => {
                    index.types.insert(name, layer);
                }
                LayerKey::Game(name) => {
                    index.games.insert(name, layer);
                }
                LayerKey::Plugin(_) => index.plugins.push(layer),
                LayerKey::Character(_) => {}
            }
        }
        index
    }

    /// The types that `layer` extends, from the most specific to the most general.
    fn types_of(&self, layer: &'a Layer) -> Result<Vec<&'a Layer>, ConfigError> {
        let mut seen: Vec<&Layer> = Vec::new();
        if matches!(layer.key, LayerKey::Type(_)) {
            seen.push(layer);
        }
        let mut current = layer;
        while let Some(name) = &current.extends {
            let Some(&parent) = self.types.get(name.as_str()) else {
                return Err(ConfigError::field(
                    &current.origin,
                    "extends",
                    format!("{name} is neither a built-in type nor a file in types/"),
                ));
            };
            if let Some(start) = seen.iter().position(|type_| type_.key == parent.key) {
                let files: Vec<String> = seen[start..]
                    .iter()
                    .map(|type_| type_.origin.to_string())
                    .collect();
                return Err(ConfigError::field(
                    &parent.origin,
                    "extends",
                    format!("the types make a loop: {}", files.join(", ")),
                ));
            }
            seen.push(parent);
            current = parent;
        }
        if matches!(layer.key, LayerKey::Type(_)) {
            seen.remove(0);
        }
        Ok(seen)
    }

    /// The layers of the world `id`, from the most general to the character.
    fn chain(&self, id: &WorldId, character: &'a Layer) -> Result<Vec<&'a Layer>, ConfigError> {
        let game = self.games.get(id.game()).ok_or_else(|| {
            ConfigError::new(
                &character.origin,
                format!("the game has no file games/{}.toml", id.game()),
            )
        })?;
        let mut chain: Vec<&Layer> = self.global.into_iter().collect();
        chain.extend(self.types_of(game)?.into_iter().rev());
        chain.push(game);
        chain.extend(&self.plugins);
        chain.push(character);
        Ok(chain)
    }
}

/// The TLS of the world `id`. A pin turns TLS on when no layer sets `tls.enabled`, so a pin
/// never goes with a plain TCP connection that sends the password in clear text. The source
/// of `tls.enabled` is then the source of the pin, and the server logs a warning.
fn tls(
    id: &WorldId,
    fields: TlsFields,
    sources: &mut BTreeMap<String, LayerOrigin>,
) -> Result<TlsSettings, ConfigError> {
    let pin = fields
        .pin
        .map(|pin| pin.parse())
        .transpose()
        .map_err(|error: FingerprintError| ConfigError::field(id, "tls.pin", error.to_string()))?;
    let mut enabled = fields.enabled.unwrap_or(WorldDefaults::default().tls);
    if pin.is_some() && !enabled {
        let set_by = sources
            .get("tls.enabled")
            .filter(|origin| **origin != LayerOrigin::Default);
        if let Some(origin) = set_by {
            return Err(ConfigError::field(
                id,
                "tls.pin",
                format!("needs TLS, but {origin} sets tls.enabled = false"),
            ));
        }
        tracing::warn!("{id}: the pin turns TLS on. Add `enabled = true` to the table `tls`.");
        enabled = true;
        if let Some(origin) = sources.get("tls.pin").cloned() {
            sources.insert("tls.enabled".to_owned(), origin);
        }
    }
    Ok(TlsSettings { enabled, pin })
}

/// The layer of the defaults.
fn defaults() -> LayerFields {
    let defaults = WorldDefaults::default();
    LayerFields {
        tls: Some(TlsFields {
            enabled: Some(defaults.tls),
            pin: None,
        }),
        charset: Some(defaults.charset.name().to_owned()),
        columns: Some(defaults.columns),
        rows: Some(defaults.rows),
        match_kib: Some(defaults.match_kib.kib()),
        login: Some(LoginFields {
            template: Some(defaults.login_template.to_owned()),
            ..LoginFields::default()
        }),
        autoconnect: Some(defaults.autoconnect),
        keepalive: Some(KeepaliveFields {
            mode: Some(defaults.keepalive_mode),
            seconds: Some(defaults.keepalive_seconds),
        }),
        anti_idle: Some(AntiIdleFields {
            mode: Some(defaults.anti_idle_mode),
            seconds: Some(defaults.anti_idle_seconds),
            command: None,
        }),
        reconnect: Some(ReconnectFields {
            mode: Some(ReconnectMode::Backoff),
            initial: Some(defaults.reconnect.initial()),
            max: Some(defaults.reconnect.max()),
            attempts: Some(defaults.reconnect.attempts()),
        }),
        names: Some(NamesFields {
            commands: Some(Vec::new()),
            patterns: Some(Vec::new()),
        }),
        ..LayerFields::default()
    }
}

/// Merges `chain` into the world `id`.
fn world(id: WorldId, chain: &[&Layer]) -> Result<ResolvedWorld, ConfigError> {
    let defaults = defaults();
    let mut origins = vec![LayerOrigin::Default];
    let mut layers = vec![&defaults];
    for layer in chain {
        origins.push(layer.origin.clone());
        layers.push(&layer.fields);
    }
    let paths: Vec<String> = FIELD_PATHS.iter().map(|path| (*path).to_owned()).collect();
    let (merged, places) =
        merge_layers(&layers, &paths).map_err(|error| ConfigError::new(&id, error))?;
    let sources = places
        .into_iter()
        .filter_map(|(path, place)| origins.get(place).map(|origin| (path, origin.clone())))
        .collect();
    let rules = accumulate_rules(chain)?;
    let scripts = accumulate_scripts(chain)?;
    // The chain goes from the most general layer to the character.
    let types = chain
        .iter()
        .rev()
        .filter_map(|layer| match &layer.key {
            LayerKey::Type(name) => Some(name.clone()),
            _ => None,
        })
        .collect();
    finish(id, merged, sources, rules, scripts, types)
}

/// The rank of the layer at `place` of `chain` in the run order of the scripts. The character
/// is first, then a plugin, the game and the global layer. The types are last, from the type
/// of the game to the last type of its chain.
fn rank(chain: &[&Layer], place: usize) -> usize {
    match &chain[place].key {
        LayerKey::Character(_) => 0,
        LayerKey::Plugin(_) => 1,
        LayerKey::Game(_) => 2,
        LayerKey::Global => 3,
        // The types are in the chain from the last type to the type of the game.
        LayerKey::Type(_) => {
            let after = chain[place..]
                .iter()
                .filter(|layer| matches!(layer.key, LayerKey::Type(_)))
                .count();
            3 + after
        }
    }
}

/// Removes the inherited entries of `ids`, which `layer` lists in the field `field`.
fn remove<T>(
    items: &mut Vec<T>,
    id_of: fn(&T) -> &str,
    layer: &Layer,
    field: &str,
    ids: &[String],
) -> Result<(), ConfigError> {
    for id in ids {
        let Some(place) = items.iter().position(|item| id_of(item) == id) else {
            return Err(ConfigError::field(
                &layer.origin,
                field,
                format!("{id} names no inherited entry of this kind"),
            ));
        };
        items.remove(place);
    }
    Ok(())
}

/// What the global layer of `chain` disables in the built-in types.
fn global_disable(chain: &[&Layer]) -> DisableFields {
    chain
        .iter()
        .find(|layer| layer.key == LayerKey::Global)
        .map_or_default(|layer| layer.fields.disable.clone())
}

/// Checks that some type of `built_in` holds each id that the layer `global` disables. The
/// global layer inherits nothing, so its lists name the entries of those types.
fn check_global_disable(global: &Layer, built_in: &[Layer]) -> Result<(), ConfigError> {
    let disable = &global.fields.disable;
    let unknown = |field: &str, id: &str| {
        ConfigError::field(
            &global.origin,
            field,
            format!("no built-in type has an entry of this kind with the id {id}"),
        )
    };
    for id in &disable.rules {
        if !built_in
            .iter()
            .any(|layer| layer.fields.rules.contains_key(id))
        {
            return Err(unknown(DISABLE_RULES, id));
        }
    }
    for id in &disable.scripts {
        if !built_in
            .iter()
            .any(|layer| layer.fields.scripts.iter().any(|script| script.id == *id))
        {
            return Err(unknown(DISABLE_SCRIPTS, id));
        }
    }
    Ok(())
}

/// The rules of `chain` in the order that their ids were added.
fn accumulate_rules(chain: &[&Layer]) -> Result<Vec<Entry>, ConfigError> {
    let off = global_disable(chain).rules;
    let mut rules: Vec<Entry> = Vec::new();
    for layer in chain {
        let fields = &layer.fields;
        if layer.key != LayerKey::Global {
            remove(
                &mut rules,
                |rule| &rule.id,
                layer,
                DISABLE_RULES,
                &fields.disable.rules,
            )?;
        }
        for (id, rule) in &fields.rules {
            if is_built_in(layer) && off.contains(id) {
                continue;
            }
            let entry = Entry {
                id: id.clone(),
                table: rule.as_table().cloned().unwrap_or_default(),
                origin: layer.origin.clone(),
            };
            match rules.iter_mut().find(|old| old.id == entry.id) {
                Some(old) => *old = entry,
                None => rules.push(entry),
            }
        }
    }
    Ok(rules)
}

/// The scripts of `chain` in their run order.
fn accumulate_scripts(chain: &[&Layer]) -> Result<Vec<Script>, ConfigError> {
    let off = global_disable(chain).scripts;
    // Each script has the rank of the layer that first held its place.
    let mut scripts: Vec<(usize, Script)> = Vec::new();
    for (place, layer) in chain.iter().enumerate() {
        let fields = &layer.fields;
        if layer.key != LayerKey::Global {
            remove(
                &mut scripts,
                |(_, script)| &script.id,
                layer,
                DISABLE_SCRIPTS,
                &fields.disable.scripts,
            )?;
        }
        for file in &fields.scripts {
            if is_built_in(layer) && off.contains(&file.id) {
                continue;
            }
            let script = Script {
                id: file.id.clone(),
                origin: match &layer.origin {
                    LayerOrigin::File(_) => LayerOrigin::File(file.path.clone()),
                    origin => origin.clone(),
                },
                text: file.text.clone(),
            };
            match scripts.iter_mut().find(|(_, old)| old.id == script.id) {
                Some((_, old)) => *old = script,
                None => scripts.push((rank(chain, place), script)),
            }
        }
    }
    // The file name is the id and then `.lua`, so `a-x` is before `a`.
    let name = |script: &Script| format!("{}.lua", script.id).into_bytes();
    scripts
        .sort_by(|(a_rank, a), (b_rank, b)| a_rank.cmp(b_rank).then_with(|| name(a).cmp(&name(b))));
    Ok(scripts.into_iter().map(|(_, script)| script).collect())
}

/// Whether `layer` is a built-in type.
fn is_built_in(layer: &Layer) -> bool {
    matches!(layer.origin, LayerOrigin::BuiltIn(_))
}

/// Checks the merged fields of the world `id`, and builds the world.
fn finish(
    id: WorldId,
    merged: LayerFields,
    sources: BTreeMap<String, LayerOrigin>,
    rules: Vec<Entry>,
    scripts: Vec<Script>,
    types: Vec<String>,
) -> Result<ResolvedWorld, ConfigError> {
    let missing = |field: &str| ConfigError::field(&id, field, "no layer sets it");
    let host = merged
        .host
        .filter(|host| !host.is_empty())
        .ok_or_else(|| missing("host"))?;
    let port = merged.port.ok_or_else(|| missing("port"))?;
    let charset = merged
        .charset
        .as_deref()
        .and_then(Charset::from_name)
        .ok_or_else(|| missing("charset"))?;
    let line_break = merged
        .line_break
        .map(LineBreak::new)
        .transpose()
        .map_err(|error| ConfigError::of_field(&id, &error))?;
    let defaults = WorldDefaults::default();
    let match_kib = merged
        .match_kib
        .map(MatchKib::new)
        .transpose()
        .map_err(|error| ConfigError::of_field(&id, &error))?
        .unwrap_or(defaults.match_kib);
    let login = merged.login.unwrap_or_default();
    let login = match (login.name, login.secret) {
        (Some(name), Some(secret)) => {
            let template = login.template.ok_or_else(|| missing("login.template"))?;
            let secret = secret.parse::<SecretRef>().map_err(|_| {
                ConfigError::field(&id, "login.secret", "is not a secret reference")
            })?;
            if secret.is_of_the_server() {
                return Err(ConfigError::field(&id, "login.secret", SERVER_SECRET));
            }
            Some(
                Login::new(template, name, secret)
                    .map_err(|error| ConfigError::of_field(&id, &error))?,
            )
        }
        (Some(_), None) => return Err(missing("login.secret")),
        (None, Some(_)) => return Err(missing("login.name")),
        (None, None) => None,
    };
    let keepalive_fields = merged.keepalive.unwrap_or_default();
    let keepalive = keepalive(&id, &keepalive_fields)?;
    let anti_idle = anti_idle(&id, merged.anti_idle.unwrap_or_default())?;
    let reconnect = reconnect(&id, &merged.reconnect.unwrap_or_default())?;
    let names = merged.names.unwrap_or_default();
    let names = Names::new(
        names.commands.unwrap_or_default(),
        &names.patterns.unwrap_or_default(),
    )
    .map_err(|error| ConfigError::of_field(&id, &error))?;
    let mut sources = sources;
    let tls = tls(&id, merged.tls.unwrap_or_default(), &mut sources)?;
    if login.is_none() {
        sources.retain(|path, _| !path.starts_with("login."));
    }
    let rules = Rules::new(rules)?;
    Ok(ResolvedWorld {
        id,
        host,
        port,
        tls,
        autoconnect: merged.autoconnect.unwrap_or(defaults.autoconnect),
        charset,
        columns: merged.columns.unwrap_or(defaults.columns),
        rows: merged.rows.unwrap_or(defaults.rows),
        match_kib,
        line_break,
        login,
        keepalive,
        anti_idle,
        reconnect,
        names,
        rules,
        scripts,
        types,
        sources,
    })
}

/// The keepalive of the world `id` from its merged table. The mode `off` has no keepalive.
fn keepalive(id: &WorldId, fields: &KeepaliveFields) -> Result<Option<Keepalive>, ConfigError> {
    if fields.mode == Some(KeepaliveMode::Off) {
        return Ok(None);
    }
    let seconds = fields
        .seconds
        .unwrap_or(WorldDefaults::default().keepalive_seconds);
    Keepalive::new(seconds)
        .map(Some)
        .map_err(|error| ConfigError::of_field(id, &error))
}

/// The anti-idle line of the world `id` from its merged table. The mode `idle` needs a command.
fn anti_idle(id: &WorldId, fields: AntiIdleFields) -> Result<AntiIdle, ConfigError> {
    let defaults = WorldDefaults::default();
    AntiIdle::new(
        fields.mode.unwrap_or(defaults.anti_idle_mode),
        fields.command,
        fields.seconds.unwrap_or(defaults.anti_idle_seconds),
    )
    .map_err(|error| ConfigError::of_field(id, &error))
}

/// The reconnect of the world `id` from its merged table.
fn reconnect(id: &WorldId, fields: &ReconnectFields) -> Result<Reconnect, ConfigError> {
    let defaults = WorldDefaults::default().reconnect;
    let initial = fields.initial.unwrap_or(defaults.initial());
    let max = fields.max.unwrap_or(defaults.max());
    // The rule holds for the merged values whatever the mode.
    check_first_wait(initial, max).map_err(|error| ConfigError::of_field(id, &error))?;
    if fields.mode == Some(ReconnectMode::Off) {
        return Ok(Reconnect::Off);
    }
    Backoff::new(initial, max, fields.attempts.unwrap_or(defaults.attempts()))
        .map(Reconnect::Backoff)
        .map_err(|error| ConfigError::of_field(id, &error))
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;

    use figment2::Figment;
    use figment2::providers::Serialized;
    use proptest::prelude::*;

    use super::*;
    use crate::world::layer::{LayerKey, ScriptFile, Trust};

    /// The paths of `fields` that a figment of it holds.
    fn keys(fields: &LayerFields) -> Vec<&'static str> {
        let figment = Figment::from(Serialized::defaults(fields));
        FIELD_PATHS
            .iter()
            .copied()
            .filter(|path| figment.find_value(path).is_ok())
            .collect()
    }

    #[test]
    fn empty_layer_gives_figment_no_keys() {
        assert_eq!(keys(&LayerFields::default()), Vec::<&str>::new());
    }

    #[test]
    fn each_nested_field_alone_gives_one_key() {
        let text = || Some("x".to_owned());
        let login = |login: LoginFields| LayerFields {
            login: Some(login),
            ..LayerFields::default()
        };
        let keepalive = |keepalive: KeepaliveFields| LayerFields {
            keepalive: Some(keepalive),
            ..LayerFields::default()
        };
        let anti_idle = |anti_idle: AntiIdleFields| LayerFields {
            anti_idle: Some(anti_idle),
            ..LayerFields::default()
        };
        let cases = [
            (
                "login.template",
                login(LoginFields {
                    template: text(),
                    ..LoginFields::default()
                }),
            ),
            (
                "login.name",
                login(LoginFields {
                    name: text(),
                    ..LoginFields::default()
                }),
            ),
            (
                "login.secret",
                login(LoginFields {
                    secret: text(),
                    ..LoginFields::default()
                }),
            ),
            (
                "anti_idle.command",
                anti_idle(AntiIdleFields {
                    command: text(),
                    ..AntiIdleFields::default()
                }),
            ),
            (
                "anti_idle.seconds",
                anti_idle(AntiIdleFields {
                    seconds: Some(600),
                    ..AntiIdleFields::default()
                }),
            ),
            (
                "keepalive.seconds",
                keepalive(KeepaliveFields {
                    seconds: Some(60),
                    ..KeepaliveFields::default()
                }),
            ),
        ];
        for (path, fields) in cases {
            assert_eq!(keys(&fields), [path], "{path}");
        }
    }

    /// The ids of one kind in one layer of the model: the ones that it disables, and the ones
    /// that it holds.
    #[derive(Clone, Debug)]
    struct Ids {
        disable: Vec<String>,
        held: Vec<String>,
    }

    /// One layer of the model.
    #[derive(Clone, Debug)]
    struct Step {
        rules: Ids,
        scripts: Ids,
    }

    fn model_ids() -> impl Strategy<Value = Ids> {
        let id = prop::sample::select(vec!["a", "b", "c", "d"]).prop_map(str::to_owned);
        (
            prop::collection::btree_set(id.clone(), 0..2),
            prop::collection::btree_set(id, 0..4),
        )
            .prop_map(|(disable, held)| Ids {
                disable: disable.into_iter().collect(),
                held: held.into_iter().collect(),
            })
    }

    fn step() -> impl Strategy<Value = Step> {
        (model_ids(), model_ids()).prop_map(|(rules, scripts)| Step { rules, scripts })
    }

    /// The user type `<index>` with the entries of `step`.
    fn layer(index: usize, step: &Step) -> Layer {
        let mut layer = scripted(LayerKey::Type(index.to_string()), None, &[]);
        layer.fields.rules = rule_tables(&step.rules.held);
        layer.fields.scripts = script_files(&index.to_string(), &step.scripts.held);
        layer.fields.disable = DisableFields {
            rules: step.rules.disable.clone(),
            scripts: step.scripts.disable.clone(),
        };
        layer
    }

    /// An empty rule for each id of `ids`.
    fn rule_tables(ids: &[impl AsRef<str>]) -> toml::Table {
        ids.iter()
            .map(|id| (id.as_ref().to_owned(), toml::Table::new().into()))
            .collect()
    }

    /// An empty script in `directory` for each id of `ids`.
    fn script_files(directory: &str, ids: &[impl AsRef<str>]) -> Vec<ScriptFile> {
        ids.iter()
            .map(|id| ScriptFile {
                id: id.as_ref().to_owned(),
                path: format!("{directory}/{}.lua", id.as_ref()),
                text: Vec::new(),
            })
            .collect()
    }

    /// The entries that `layers` leave, as the model has them: each id with the layer that
    /// added it and the layer that holds its last version, in the order of the first. With an
    /// id in `disable` that no earlier layer left, it is `None`.
    fn model(layers: &[&Ids]) -> Option<Vec<(String, usize, usize)>> {
        let mut left: Vec<(String, usize, usize)> = Vec::new();
        for (index, layer) in layers.iter().enumerate() {
            for id in &layer.disable {
                let place = left.iter().position(|(old, ..)| old == id)?;
                left.remove(place);
            }
            for id in &layer.held {
                match left.iter_mut().find(|(old, ..)| old == id) {
                    Some((_, _, last)) => *last = index,
                    None => left.push((id.clone(), index, index)),
                }
            }
        }
        Some(left)
    }

    /// A layer with the key `key`, the parent `extends`, and one script for each id of `ids`.
    fn scripted(key: LayerKey, extends: Option<&str>, ids: &[&str]) -> Layer {
        let (origin, directory) = match &key {
            LayerKey::Global => ("global.toml".to_owned(), "scripts/global".to_owned()),
            LayerKey::Type(name) | LayerKey::Plugin(name) => (
                format!("types/{name}.toml"),
                format!("scripts/types/{name}"),
            ),
            LayerKey::Game(game) => (
                format!("games/{game}.toml"),
                format!("scripts/games/{game}"),
            ),
            LayerKey::Character(id) => (
                format!("characters/{id}.toml"),
                format!("scripts/characters/{id}"),
            ),
        };
        let fields = match &key {
            LayerKey::Game(_) => LayerFields {
                host: Some("mux.example.org".to_owned()),
                port: Some(4201),
                ..LayerFields::default()
            },
            _ => LayerFields::default(),
        };
        Layer {
            key,
            origin: LayerOrigin::File(origin),
            trust: Trust::Owner,
            extends: extends.map(str::to_owned),
            fields: LayerFields {
                scripts: script_files(&directory, ids),
                ..fields
            },
        }
    }

    fn character(ids: &[&str]) -> Layer {
        scripted(
            LayerKey::Character("alpha/aria".parse().unwrap()),
            None,
            ids,
        )
    }

    /// The built-in type `tinymux` with one script for each id of `ids`.
    fn tinymux(ids: &[&str]) -> Layer {
        Layer {
            origin: LayerOrigin::BuiltIn("tinymux".to_owned()),
            ..scripted(LayerKey::Type("tinymux".to_owned()), None, ids)
        }
    }

    /// The one world of `layers` with the built-in types `built_in`.
    fn one_world(layers: &[Layer], built_in: &[Layer]) -> ResolvedWorld {
        let (mut worlds, _) = resolve_layers(layers, built_in).unwrap();
        assert_eq!(worlds.len(), 1);
        worlds.remove(0)
    }

    fn script_ids(world: &ResolvedWorld) -> Vec<&str> {
        world
            .scripts
            .iter()
            .map(|script| script.id.as_str())
            .collect()
    }

    #[test]
    fn the_types_of_a_world_are_its_chain() {
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("pennmush"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, &built_in_layers().unwrap());
        assert_eq!(world.types, ["pennmush", "tinymux"]);
    }

    #[test]
    fn a_name_that_is_the_start_of_another_name() {
        let layers = [
            scripted(LayerKey::Global, None, &["a", "a-x"]),
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, &[tinymux(&[])]);
        assert_eq!(script_ids(&world), ["a-x", "a"]);
    }

    #[test]
    fn a_script_of_a_built_in_type() {
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, &[tinymux(&["t"])]);
        assert_eq!(script_ids(&world), ["t"]);
        assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");
    }

    #[test]
    fn a_character_disables_the_script_of_a_built_in_type() {
        let mut aria = character(&[]);
        aria.fields.disable.scripts = vec!["t".to_owned()];
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            aria,
        ];
        let world = one_world(&layers, &[tinymux(&["t"])]);
        assert_eq!(script_ids(&world), Vec::<&str>::new());
    }

    /// The global layer with the rules `rules`, which disables `disable`.
    fn global(rules: &[&str], disable: DisableFields) -> Layer {
        let mut layer = scripted(LayerKey::Global, None, &[]);
        layer.fields.rules = rule_tables(rules);
        layer.fields.disable = disable;
        layer
    }

    /// A `disable` of the rules `ids`.
    fn no_rules(ids: &[&str]) -> DisableFields {
        DisableFields {
            rules: ids.iter().map(|id| (*id).to_owned()).collect(),
            scripts: Vec::new(),
        }
    }

    /// The built-in type `tinymux` with the rules `rules` and the scripts `scripts`.
    fn tinymux_with_rules(rules: &[&str], scripts: &[&str]) -> Layer {
        let mut layer = tinymux(scripts);
        layer.fields.rules = rule_tables(rules);
        layer
    }

    /// The global layer `global`, and the world `alpha/aria` on the type `tinymux`.
    fn on_tinymux(global: Layer) -> [Layer; 3] {
        [
            global,
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ]
    }

    /// The id and the source of each rule of `rules`.
    fn rule_sources(rules: &Rules) -> Vec<(String, String)> {
        rules
            .entries()
            .iter()
            .map(|rule| (rule.id.clone(), rule.origin.to_string()))
            .collect()
    }

    #[test]
    fn the_global_layer_disables_a_built_in_rule() {
        let layers = on_tinymux(global(&[], no_rules(&["page"])));
        let world = one_world(&layers, &[tinymux_with_rules(&["page"], &[])]);
        assert_eq!(rule_sources(&world.rules), []);
    }

    #[test]
    fn a_global_disable_keeps_the_other_kind() {
        let layers = on_tinymux(global(&[], no_rules(&["page"])));
        let world = one_world(&layers, &[tinymux_with_rules(&["page"], &["page"])]);
        assert_eq!(
            (rule_sources(&world.rules), script_ids(&world)),
            (vec![], vec!["page"])
        );
    }

    #[test]
    fn a_global_disable_keeps_the_global_entry() {
        let layers = on_tinymux(global(&["page"], no_rules(&["page"])));
        let built_in = [tinymux_with_rules(&["page"], &[])];
        let (worlds, alone) = resolve_layers(&layers, &built_in).unwrap();
        let page = [("page".to_owned(), "global.toml".to_owned())];
        assert_eq!(
            (rule_sources(&worlds[0].rules), rule_sources(&alone.rules)),
            (page.to_vec(), page.to_vec())
        );
    }

    /// The ids that a layer of the run-order model can hold.
    const RUN_IDS: [&str; 6] = ["a", "a-x", "b", "10", "9", "z_1"];

    fn run_ids() -> impl Strategy<Value = Vec<&'static str>> {
        prop::collection::btree_set(prop::sample::select(RUN_IDS.to_vec()), 0..4)
            .prop_map(|ids| ids.into_iter().collect())
    }

    proptest! {
        #[test]
        fn the_run_order_holds_for_any_layers(
            global in run_ids(),
            last_type in run_ids(),
            first_type in run_ids(),
            game in run_ids(),
            aria in run_ids(),
        ) {
            // The chain of the game: `one`, which extends `two`, which extends `tinymux`.
            let layers = [
                scripted(LayerKey::Global, None, &global),
                scripted(LayerKey::Type("two".to_owned()), Some("tinymux"), &last_type),
                scripted(LayerKey::Type("one".to_owned()), Some("two"), &first_type),
                scripted(LayerKey::Game("alpha".to_owned()), Some("one"), &game),
                character(&aria),
            ];
            let world = one_world(&layers, &[tinymux(&[])]);
            // The model: an id runs in the place of the layer that held it first in the
            // merge order. Inside a layer, the file names are in byte order.
            let merge_order = [&global, &last_type, &first_type, &game, &aria];
            let run_order = [&aria, &game, &global, &first_type, &last_type];
            let mut want: Vec<&str> = Vec::new();
            for layer in run_order {
                let mut held: Vec<&str> = RUN_IDS
                    .into_iter()
                    .filter(|id| {
                        let first = merge_order.iter().find(|ids| ids.contains(id));
                        first.is_some_and(|first| std::ptr::eq(*first, layer))
                    })
                    .collect();
                held.sort_by_key(|id| format!("{id}.lua"));
                want.extend(held);
            }
            prop_assert_eq!(script_ids(&world), want);
        }
    }

    proptest! {
        #[test]
        fn accumulation_matches_a_model(steps in prop::collection::vec(step(), 1..6)) {
            let layers: Vec<Layer> = steps.iter().enumerate().map(|(i, s)| layer(i, s)).collect();
            let chain: Vec<&Layer> = layers.iter().collect();
            let rules = model(&steps.iter().map(|step| &step.rules).collect::<Vec<_>>());
            let want = rules.map(|left| {
                left.into_iter()
                    .map(|(id, _, last)| (id, format!("types/{last}.toml")))
                    .collect::<Vec<_>>()
            });
            let got = accumulate_rules(&chain).ok().map(|rules| {
                rules
                    .into_iter()
                    .map(|rule| (rule.id, rule.origin.to_string()))
                    .collect::<Vec<_>>()
            });
            prop_assert_eq!(got, want);

            let scripts = model(&steps.iter().map(|step| &step.scripts).collect::<Vec<_>>());
            let want = scripts.map(|mut left| {
                // The type that the game names is last in the chain, and its scripts run first.
                left.sort_by_key(|(id, first, _)| (Reverse(*first), id.clone()));
                left.into_iter()
                    .map(|(id, _, last)| (format!("{last}/{id}.lua"), id))
                    .collect::<Vec<_>>()
            });
            let got = accumulate_scripts(&chain).ok().map(|scripts| {
                scripts
                    .into_iter()
                    .map(|script| (script.origin.to_string(), script.id))
                    .collect::<Vec<_>>()
            });
            prop_assert_eq!(got, want);
        }
    }
}
