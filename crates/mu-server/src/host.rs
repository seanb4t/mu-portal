//! The host of the server: the recipe of a configured world, and the builder that takes the
//! parts that vary from one server to another.

use std::sync::Arc;

use mu_core::connection::Quiet;
use mu_core::{
    ResolvedWorld, SecretSource, SecretStore, TcpTransport, TelnetFramer, TelnetSettings,
    WorldSetup,
};

/// The setup of each configured world: the one recipe that the start, a reload and an add use.
#[derive(Clone)]
pub struct WorldRecipe {
    kind: Kind,
}

#[derive(Clone)]
enum Kind {
    /// TCP and telnet, with the secrets of `store`.
    Network(Arc<dyn SecretStore + Send + Sync>),
    /// No transport, for an engine with no game.
    Offline,
}

impl WorldRecipe {
    /// The recipe of a server: each world reads its secret from `secrets` at each connect.
    #[must_use]
    pub fn new(secrets: Arc<dyn SecretStore + Send + Sync>) -> Self {
        Self {
            kind: Kind::Network(secrets),
        }
    }

    /// A recipe that gives each world no transport, for an engine with no game.
    #[must_use]
    pub fn offline() -> Self {
        Self {
            kind: Kind::Offline,
        }
    }

    /// The setup of `world`: TCP, telnet in its character set and window size, the login after
    /// a quiet second or after 10 seconds at the latest, and its secret read from the store at
    /// each connect. A TLS world gets no transport.
    #[must_use]
    pub fn setup(&self, world: ResolvedWorld) -> WorldSetup {
        let Kind::Network(store) = &self.kind else {
            return WorldSetup::without_transport(world);
        };
        if world.tls {
            return WorldSetup::without_transport(world);
        }
        let transport = TcpTransport::new(world.host.clone(), world.port);
        let settings = TelnetSettings {
            charset: world.charset,
            columns: world.columns,
            rows: world.rows,
            ..TelnetSettings::default()
        };
        let secret = world
            .login
            .as_ref()
            .map(|login| SecretSource::Store(login.secret().clone(), Arc::clone(store)));
        let setup = WorldSetup::new(world, None, Arc::new(transport))
            .with_framer(Arc::new(move || {
                Box::new(TelnetFramer::new(settings.clone()))
            }))
            .with_login_moment(Arc::new(Quiet::default()));
        match secret {
            Some(source) => setup.with_secret_source(source),
            None => setup,
        }
    }
}
