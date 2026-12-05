//! The journal in one SQLite file, with a SHA3-512 hash chain over its events.

use std::error::Error;
use std::fs::{self, File, Permissions};
use std::io;
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use mu_config::stream::{StreamName, Streams};
use rusqlite::{Connection, OpenFlags, Row, Transaction, params};
use sha3::{Digest as _, Sha3_512};
use thiserror::Error;
use tokio::sync::broadcast;
use ulid::Ulid;

use super::{DEFAULT_CAPACITY, Journal, JournalError, Opened, Page};
use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::id::WorldId;
use crate::lock::{LockError, lock_file};

/// The `application_id` of a journal file: the bytes `mujl`.
pub const APPLICATION_ID: i64 = 0x6d75_6a6c;

/// The format of a journal file, as its `user_version`.
pub const FORMAT: i64 = 1;

/// The text at the start of the genesis hash.
pub const GENESIS_TAG: &[u8] = b"mu-journal-v1";

/// A SHA3-512 hash.
pub type Hash = [u8; 64];

const SCHEMA: &str = "
CREATE TABLE meta (key TEXT PRIMARY KEY, value ANY NOT NULL) STRICT;
CREATE TABLE events (
    seq INTEGER PRIMARY KEY,
    id BLOB NOT NULL UNIQUE,
    origin_journal BLOB NOT NULL,
    origin_seq INTEGER NOT NULL,
    world TEXT NOT NULL,
    kind TEXT NOT NULL,
    source TEXT NOT NULL,
    text TEXT NOT NULL,
    time_ns INTEGER NOT NULL,
    depth INTEGER NOT NULL,
    streams TEXT NOT NULL,
    hash BLOB NOT NULL
) STRICT;
CREATE INDEX events_world ON events (world, seq);
";

const COLUMNS: &str = "seq, id, world, kind, source, text, time_ns, depth, streams";

/// A journal file that cannot open. Each error names the file.
#[derive(Debug, Error)]
pub enum OpenError {
    /// Another process holds the lock of the file.
    #[error("another server uses the journal {}", .0.display())]
    Held(PathBuf),
    /// A file operation failed.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path of the failed operation.
        path: PathBuf,
        /// The error.
        source: io::Error,
    },
    /// SQLite refused the file or a statement.
    #[error("{}: {source}", path.display())]
    Sqlite {
        /// The journal file.
        path: PathBuf,
        /// The error.
        source: rusqlite::Error,
    },
    /// The file is a database of another application.
    #[error("{} is not a mu journal", .0.display())]
    NotAJournal(PathBuf),
    /// The file has a format that this build does not read.
    #[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]
    Format {
        /// The journal file.
        path: PathBuf,
        /// The format of the file.
        found: i64,
    },
    /// The hash chain of the file breaks.
    #[error("{}: the hash chain breaks at event {seq}", path.display())]
    Chain {
        /// The journal file.
        path: PathBuf,
        /// The first event that does not match.
        seq: u64,
    },
}

/// A row that does not read as an event.
#[derive(Debug, Error)]
#[error("a row of the journal does not read as an event: {0}")]
struct BadRow(String);

fn failed(error: impl Error + Send + Sync + 'static) -> JournalError {
    JournalError::Failed(Box::new(error))
}

/// The genesis hash of the journal `id`: SHA3-512 of [`GENESIS_TAG`], a zero byte and the 16
/// bytes of the id.
#[must_use]
pub fn genesis(id: Ulid) -> Hash {
    let mut hasher = Sha3_512::new();
    hasher.update(GENESIS_TAG);
    hasher.update([0]);
    hasher.update(id.to_bytes());
    hasher.finalize().into()
}

fn number(hasher: &mut Sha3_512, value: u64) {
    hasher.update(value.to_be_bytes());
}

fn bytes(hasher: &mut Sha3_512, value: &[u8]) {
    number(hasher, value.len() as u64);
    hasher.update(value);
}

/// The hash of `event` with the origin `origin`, after the hash `previous`.
fn link(previous: &Hash, event: &Event, origin: (Ulid, Seq)) -> Hash {
    let mut hasher = Sha3_512::new();
    hasher.update(previous);
    number(&mut hasher, event.seq.0);
    hasher.update(event.id.to_bytes());
    hasher.update(origin.0.to_bytes());
    number(&mut hasher, origin.1.0);
    bytes(&mut hasher, event.world.to_string().as_bytes());
    bytes(&mut hasher, event.kind.name().as_bytes());
    bytes(&mut hasher, event.source.name().as_bytes());
    bytes(&mut hasher, event.text.as_bytes());
    hasher.update(time_ns(event.time).to_be_bytes());
    number(&mut hasher, u64::from(event.depth));
    let names = event.streams.names();
    number(&mut hasher, names.len() as u64);
    for name in names {
        bytes(&mut hasher, name.as_str().as_bytes());
    }
    hasher.finalize().into()
}

/// Nanoseconds since the Unix epoch, negative before it, saturated at the bounds of `i64`.
fn time_ns(time: SystemTime) -> i64 {
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_nanos()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_nanos()).map_or(i64::MIN, |ns| -ns),
    }
}

fn time_of(ns: i64) -> SystemTime {
    let span = Duration::from_nanos(ns.unsigned_abs());
    if ns >= 0 {
        SystemTime::UNIX_EPOCH + span
    } else {
        SystemTime::UNIX_EPOCH - span
    }
}

fn sql_seq(seq: Seq) -> i64 {
    i64::try_from(seq.0).unwrap_or(i64::MAX)
}

fn hash_of(value: &[u8]) -> Result<Hash, BadRow> {
    value
        .try_into()
        .map_err(|_| BadRow(format!("a hash has {} bytes", value.len())))
}

fn ulid_of(value: &[u8]) -> Result<Ulid, BadRow> {
    let bytes: [u8; 16] = value
        .try_into()
        .map_err(|_| BadRow(format!("an id has {} bytes", value.len())))?;
    Ok(Ulid::from_bytes(bytes))
}

/// Reads one event from a row of [`COLUMNS`].
fn event_of(row: &Row<'_>) -> rusqlite::Result<Result<Event, BadRow>> {
    let seq: i64 = row.get(0)?;
    let id: Vec<u8> = row.get(1)?;
    let world: String = row.get(2)?;
    let kind: String = row.get(3)?;
    let source: String = row.get(4)?;
    let text: String = row.get(5)?;
    let time: i64 = row.get(6)?;
    let depth: i64 = row.get(7)?;
    let streams: String = row.get(8)?;
    Ok(build(
        seq, &id, &world, &kind, &source, text, time, depth, &streams,
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "one argument for each column of an event row"
)]
fn build(
    seq: i64,
    id: &[u8],
    world: &str,
    kind: &str,
    source: &str,
    text: String,
    time: i64,
    depth: i64,
    streams: &str,
) -> Result<Event, BadRow> {
    let names = streams
        .split(' ')
        .map(StreamName::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|reason| BadRow(reason.to_owned()))?;
    Ok(Event {
        seq: Seq(u64::try_from(seq).map_err(|_| BadRow(format!("the number {seq}")))?),
        id: ulid_of(id)?,
        world: world
            .parse::<WorldId>()
            .map_err(|error| BadRow(error.to_string()))?,
        kind: EventKind::from_name(kind).ok_or_else(|| BadRow(format!("the kind {kind}")))?,
        source: Source::from_name(source).ok_or_else(|| BadRow(format!("the source {source}")))?,
        text,
        time: time_of(time),
        depth: u8::try_from(depth).map_err(|_| BadRow(format!("the depth {depth}")))?,
        streams: Streams::new(names).map_err(BadRow)?,
    })
}

struct Inner {
    conn: Connection,
    live: broadcast::Sender<Event>,
    ids: ulid::Generator,
    /// The oldest number in the file, or 0 with no event.
    first: Seq,
    last: Seq,
    last_hash: Hash,
    last_id: Option<Ulid>,
}

impl Inner {
    /// A new id after the last id of the file, also when the clock went back.
    fn next_id(&mut self, time: SystemTime) -> Ulid {
        let id = match self.ids.generate_from_datetime(time) {
            Ok(id) => id,
            Err(overflow) => overflow.commit_overflow_increment(),
        };
        match self.last_id {
            Some(last) if id <= last => last.increment().unwrap_or(id),
            _ => id,
        }
    }

    fn rows(&self, sql: &str, params: impl rusqlite::Params) -> Result<Vec<Event>, JournalError> {
        let mut statement = self.conn.prepare_cached(sql).map_err(failed)?;
        let rows = statement.query_map(params, event_of).map_err(failed)?;
        let mut events = Vec::new();
        for row in rows {
            events.push(row.map_err(failed)?.map_err(failed)?);
        }
        Ok(events)
    }

    fn from(&self, from: Seq, limit: usize) -> Result<Vec<Event>, JournalError> {
        let sql = format!("SELECT {COLUMNS} FROM events WHERE seq >= ?1 ORDER BY seq LIMIT ?2");
        self.rows(
            &sql,
            params![sql_seq(from.max(self.first)), limit_of(limit)],
        )
    }

    fn insert(
        tx: &Transaction<'_>,
        event: &Event,
        origin: (Ulid, Seq),
        hash: &Hash,
    ) -> rusqlite::Result<()> {
        tx.execute(
            "INSERT INTO events (seq, id, origin_journal, origin_seq, world, kind, source, text, \
             time_ns, depth, streams, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                sql_seq(event.seq),
                &event.id.to_bytes()[..],
                &origin.0.to_bytes()[..],
                sql_seq(origin.1),
                event.world.to_string(),
                event.kind.name(),
                event.source.name(),
                event.text,
                time_ns(event.time),
                i64::from(event.depth),
                event.streams.to_wire().join(" "),
                &hash[..],
            ],
        )?;
        tx.execute(
            "UPDATE meta SET value = ?1 WHERE key = 'last_seq'",
            params![sql_seq(event.seq)],
        )?;
        tx.execute(
            "UPDATE meta SET value = ?1 WHERE key = 'last_hash'",
            params![&hash[..]],
        )?;
        Ok(())
    }
}

fn limit_of(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

/// A journal in one SQLite file that keeps every event, with a hash chain over the events. A
/// restart of the server keeps it.
pub struct FileJournal {
    inner: Mutex<Inner>,
    id: Ulid,
    _lock: File,
}

/// What the check of an existing file found.
struct Checked {
    id: Ulid,
    first: Seq,
    last: Seq,
    last_hash: Hash,
    last_id: Option<Ulid>,
}

impl FileJournal {
    /// Opens the journal file at `path`, or creates it. It takes the lock `<path>.lock`, checks
    /// the format and the hash chain of an existing file with no write, and then sets the file
    /// to WAL mode with the mode 0600.
    ///
    /// # Errors
    ///
    /// An [`OpenError`] that names the file.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let io = |at: &Path| {
            let at = at.to_owned();
            move |source| OpenError::Io { path: at, source }
        };
        let sqlite = |source| OpenError::Sqlite {
            path: path.to_owned(),
            source,
        };
        let mut lock_path = path.as_os_str().to_owned();
        lock_path.push(".lock");
        let lock_path = PathBuf::from(lock_path);
        let lock = lock_file(&lock_path).map_err(|error| match error {
            LockError::Held => OpenError::Held(path.to_owned()),
            LockError::Io(source) => OpenError::Io {
                path: lock_path.clone(),
                source,
            },
        })?;
        let fresh = match fs::metadata(path) {
            Ok(metadata) => metadata.len() == 0,
            Err(error) if error.kind() == io::ErrorKind::NotFound => true,
            Err(error) => return Err(io(path)(error)),
        };
        if fresh {
            File::options()
                .create(true)
                .truncate(true)
                .write(true)
                .mode(0o600)
                .open(path)
                .map_err(io(path))?;
        }
        let mut conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(sqlite)?;
        conn.pragma_update_and_check(None, "locking_mode", "EXCLUSIVE", |row| {
            row.get::<_, String>(0)
        })
        .map_err(sqlite)?;
        let checked = if fresh {
            create(&mut conn).map_err(sqlite)?
        } else {
            check(&conn, path)?
        };
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get::<_, String>(0))
            .map_err(sqlite)?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(sqlite)?;
        private(path)?;
        let mut wal = path.as_os_str().to_owned();
        wal.push("-wal");
        let wal = PathBuf::from(wal);
        if wal.exists() {
            private(&wal)?;
        }
        let (live, _) = broadcast::channel(DEFAULT_CAPACITY);
        Ok(Self {
            inner: Mutex::new(Inner {
                conn,
                live,
                ids: ulid::Generator::new(),
                first: checked.first,
                last: checked.last,
                last_hash: checked.last_hash,
                last_id: checked.last_id,
            }),
            id: checked.id,
            _lock: lock,
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic under the lock leaves the connection and the counters as the last commit
        // left them, so the data stays usable.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn private(path: &Path) -> Result<(), OpenError> {
    fs::set_permissions(path, Permissions::from_mode(0o600)).map_err(|source| OpenError::Io {
        path: path.to_owned(),
        source,
    })
}

/// Writes the format, the schema and the `meta` rows of a new journal in one transaction.
fn create(conn: &mut Connection) -> rusqlite::Result<Checked> {
    let id = Ulid::generate();
    let genesis = genesis(id);
    let created_ms = i64::try_from(id.timestamp_ms()).unwrap_or(i64::MAX);
    let tx = conn.transaction()?;
    tx.pragma_update(None, "application_id", APPLICATION_ID)?;
    tx.pragma_update(None, "user_version", FORMAT)?;
    tx.execute_batch(SCHEMA)?;
    let mut insert = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)")?;
    insert.execute(params!["journal_id", id.to_string()])?;
    insert.execute(params!["created_ms", created_ms])?;
    insert.execute(params!["anchor_seq", 0_i64])?;
    insert.execute(params!["anchor_hash", &genesis[..]])?;
    insert.execute(params!["last_seq", 0_i64])?;
    insert.execute(params!["last_hash", &genesis[..]])?;
    drop(insert);
    tx.commit()?;
    Ok(Checked {
        id,
        first: Seq(0),
        last: Seq(0),
        last_hash: genesis,
        last_id: None,
    })
}

/// Checks the format and the hash chain of an existing file, with no write.
fn check(conn: &Connection, path: &Path) -> Result<Checked, OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let chain = |seq: u64| OpenError::Chain {
        path: path.to_owned(),
        seq,
    };
    let application: i64 = conn
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .map_err(sqlite)?;
    if application != APPLICATION_ID {
        return Err(OpenError::NotAJournal(path.to_owned()));
    }
    let format: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(sqlite)?;
    if format != FORMAT {
        return Err(OpenError::Format {
            path: path.to_owned(),
            found: format,
        });
    }
    let meta = |key: &str| -> Result<rusqlite::types::Value, OpenError> {
        conn.query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .map_err(sqlite)
    };
    let text = |key: &str| match meta(key)? {
        rusqlite::types::Value::Text(text) => Ok(text),
        _ => Err(chain(1)),
    };
    let integer = |key: &str| match meta(key)? {
        rusqlite::types::Value::Integer(value) => u64::try_from(value).map_err(|_| chain(1)),
        _ => Err(chain(1)),
    };
    let blob = |key: &str| match meta(key)? {
        rusqlite::types::Value::Blob(value) => hash_of(&value).map_err(|_| chain(1)),
        _ => Err(chain(1)),
    };
    let id = Ulid::from_string(&text("journal_id")?).map_err(|_| chain(1))?;
    let anchor_seq = integer("anchor_seq")?;
    let anchor_hash = blob("anchor_hash")?;
    let last_seq = integer("last_seq")?;
    let last_hash = blob("last_hash")?;
    if anchor_seq == 0 && anchor_hash != genesis(id) {
        return Err(chain(1));
    }
    let mut statement = conn
        .prepare(&format!(
            "SELECT {COLUMNS}, origin_journal, origin_seq, hash FROM events ORDER BY seq"
        ))
        .map_err(sqlite)?;
    let mut rows = statement.query([]).map_err(sqlite)?;
    let mut seq = anchor_seq;
    let mut hash = anchor_hash;
    let mut last_id = None;
    while let Some(row) = rows.next().map_err(sqlite)? {
        let expected = seq + 1;
        let Ok(event) = event_of(row).map_err(sqlite)? else {
            return Err(chain(expected));
        };
        if event.seq.0 != expected {
            return Err(chain(expected));
        }
        let origin_journal: Vec<u8> = row.get(9).map_err(sqlite)?;
        let origin_seq: i64 = row.get(10).map_err(sqlite)?;
        let stored: Vec<u8> = row.get(11).map_err(sqlite)?;
        let origin = (
            ulid_of(&origin_journal).map_err(|_| chain(expected))?,
            Seq(u64::try_from(origin_seq).map_err(|_| chain(expected))?),
        );
        let computed = link(&hash, &event, origin);
        if stored != computed {
            return Err(chain(expected));
        }
        seq = expected;
        hash = computed;
        last_id = Some(event.id);
    }
    if seq != last_seq {
        return Err(chain(seq.min(last_seq) + 1));
    }
    if hash != last_hash {
        return Err(chain(seq.max(1)));
    }
    Ok(Checked {
        id,
        first: if seq > anchor_seq {
            Seq(anchor_seq + 1)
        } else {
            Seq(0)
        },
        last: Seq(seq),
        last_hash: hash,
        last_id,
    })
}

impl Journal for FileJournal {
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
        let mut inner = self.lock();
        let time = SystemTime::now();
        let id = inner.next_id(time);
        let event = Event {
            seq: inner.last.next(),
            id,
            world: event.world.clone(),
            kind: event.kind,
            source: event.source,
            text: event.text.clone(),
            time,
            depth: event.depth,
            streams: event.streams.clone(),
        };
        let origin = (self.id, event.seq);
        let hash = link(&inner.last_hash, &event, origin);
        let tx = inner.conn.transaction().map_err(failed)?;
        Inner::insert(&tx, &event, origin, &hash).map_err(failed)?;
        tx.commit().map_err(failed)?;
        if inner.first == Seq(0) {
            inner.first = event.seq;
        }
        inner.last = event.seq;
        inner.last_hash = hash;
        inner.last_id = Some(id);
        // No receiver is not an error: the event stays in the journal.
        let _ = inner.live.send(event.clone());
        Ok(event)
    }

    fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
        let inner = self.lock();
        Ok(Page {
            events: inner.from(from, limit)?,
            first: inner.first,
            last: inner.last,
        })
    }

    fn read_world(
        &self,
        world: &WorldId,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<Event>, JournalError> {
        let inner = self.lock();
        let sql = format!(
            "SELECT {COLUMNS} FROM events WHERE world = ?1 AND seq >= ?2 ORDER BY seq LIMIT ?3"
        );
        inner.rows(
            &sql,
            params![
                world.to_string(),
                sql_seq(from.max(inner.first)),
                limit_of(limit)
            ],
        )
    }

    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
        let inner = self.lock();
        Ok(Opened {
            first: inner.first,
            last: inner.last,
            live: inner.live.subscribe(),
            events: inner.from(from, limit)?,
        })
    }

    fn last(&self) -> Seq {
        self.lock().last
    }

    fn journal_id(&self) -> Ulid {
        self.id
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use proptest::prelude::*;
    use tempfile::TempDir;

    use super::*;
    use crate::journal::contract::new_event;

    /// A file journal that keeps its temporary directory as long as it lives.
    struct InTemp {
        journal: FileJournal,
        _dir: TempDir,
    }

    impl Journal for InTemp {
        fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
            self.journal.append(event)
        }

        fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
            self.journal.read(from, limit)
        }

        fn read_world(
            &self,
            world: &WorldId,
            from: Seq,
            limit: usize,
        ) -> Result<Vec<Event>, JournalError> {
            self.journal.read_world(world, from, limit)
        }

        fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
            self.journal.open(from, limit)
        }

        fn last(&self) -> Seq {
            self.journal.last()
        }

        fn journal_id(&self) -> Ulid {
            self.journal.journal_id()
        }
    }

    fn make() -> Arc<dyn Journal> {
        let dir = tempfile::tempdir().unwrap();
        let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
        Arc::new(InTemp { journal, _dir: dir })
    }

    crate::journal_contract!(make);

    /// A directory with the journal file `j.db` that holds `count` events of `alpha/aria`.
    fn file_of(count: u64) -> (TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        let journal = FileJournal::open(&path).unwrap();
        for i in 1..=count {
            journal
                .append(&new_event("alpha/aria", &i.to_string()))
                .unwrap();
        }
        (dir, path)
    }

    /// Runs `sql` on the file at `path` through a plain connection, as a hand edit does.
    fn edit(path: &Path, sql: &str) {
        Connection::open(path).unwrap().execute_batch(sql).unwrap();
    }

    /// Opens `path`, expects the refusal of the chain at `seq`, and expects the bytes of the
    /// file to stay the same.
    fn refused_at(path: &Path, seq: u64) {
        let before = fs::read(path).unwrap();
        let error = FileJournal::open(path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::Chain { seq: at, .. } if at == seq),
            "{error}"
        );
        let text = error.to_string();
        assert!(text.contains(&format!("event {seq}")), "{text}");
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn events_outlive_a_reopen() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let written: Vec<Event> = (1..=5)
            .map(|i| {
                journal
                    .append(&new_event("alpha/aria", &i.to_string()))
                    .unwrap()
            })
            .collect();
        let id = journal.journal_id();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        let page = journal.read(Seq(1), 10).unwrap();
        assert_eq!(page.events, written);
        assert_eq!((page.first, page.last), (Seq(1), Seq(5)));
        assert_eq!(journal.journal_id(), id);
        let next = journal.append(&new_event("alpha/aria", "6")).unwrap();
        assert_eq!(next.seq, Seq(6));
    }

    #[test]
    fn a_read_of_one_world_after_a_restart() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        journal.append(&new_event("alpha/aria", "a1")).unwrap();
        journal.append(&new_event("beta/bryn", "b1")).unwrap();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        let events = journal
            .read_world(&"alpha/aria".parse().unwrap(), Seq(1), 10)
            .unwrap();
        let texts: Vec<&str> = events.iter().map(|event| event.text.as_str()).collect();
        assert_eq!(texts, ["a1"]);
    }

    #[test]
    fn ids_after_a_reopen_sort_after_the_file() {
        let (_dir, path) = file_of(3);
        let journal = FileJournal::open(&path).unwrap();
        let last = journal.read(Seq(3), 1).unwrap().events[0].clone();
        let earlier = last.time - Duration::from_secs(3600);
        let id = journal.lock().next_id(earlier);
        assert!(id > last.id, "{id} {}", last.id);
    }

    #[test]
    fn a_changed_first_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 1");
        refused_at(&path, 1);
    }

    #[test]
    fn a_changed_middle_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 3");
        refused_at(&path, 3);
    }

    #[test]
    fn a_changed_last_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 5");
        refused_at(&path, 5);
    }

    #[test]
    fn a_changed_journal_id_is_refused() {
        let (_dir, path) = file_of(5);
        edit(
            &path,
            &format!(
                "UPDATE meta SET value = '{}' WHERE key = 'journal_id'",
                Ulid::generate()
            ),
        );
        refused_at(&path, 1);
    }

    #[test]
    fn a_deleted_middle_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "DELETE FROM events WHERE seq = 3");
        refused_at(&path, 3);
    }

    #[test]
    fn a_deleted_last_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "DELETE FROM events WHERE seq = 5");
        refused_at(&path, 5);
    }

    #[test]
    fn another_application_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        edit(
            &path,
            "PRAGMA application_id = 7; CREATE TABLE t (x INTEGER);",
        );
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::NotAJournal(_)), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn another_format_is_refused() {
        let (_dir, path) = file_of(1);
        edit(&path, "PRAGMA user_version = 2");
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::Format { found: 2, .. }),
            "{error}"
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_held_lock_is_refused() {
        let (_dir, path) = file_of(1);
        let _first = FileJournal::open(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::Held(_)), "{error}");
    }

    #[test]
    fn a_failed_append_keeps_the_chain() {
        let (_dir, path) = file_of(2);
        let journal = FileJournal::open(&path).unwrap();
        let pages: i64 = journal
            .lock()
            .conn
            .pragma_query_value(None, "page_count", |row| row.get(0))
            .unwrap();
        journal
            .lock()
            .conn
            .pragma_update(None, "max_page_count", pages)
            .unwrap();
        let large = "x".repeat(64 * 1024);
        assert!(journal.append(&new_event("alpha/aria", &large)).is_err());
        journal
            .lock()
            .conn
            .pragma_update(None, "max_page_count", 1_000_000_i64)
            .unwrap();
        assert_eq!(
            journal.append(&new_event("alpha/aria", "3")).unwrap().seq,
            Seq(3)
        );
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.last(), Seq(3));
    }

    #[test]
    fn an_empty_file_reopens() {
        let (_dir, path) = file_of(0);
        let id = FileJournal::open(&path).unwrap().journal_id();
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!((journal.last(), journal.journal_id()), (Seq(0), id));
        assert_eq!(
            journal.append(&new_event("alpha/aria", "1")).unwrap().seq,
            Seq(1)
        );
        drop(journal);
        assert_eq!(FileJournal::open(&path).unwrap().last(), Seq(1));
    }

    #[test]
    fn a_zero_byte_file_is_set_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        File::create(&path).unwrap();
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(
            journal.append(&new_event("alpha/aria", "1")).unwrap().seq,
            Seq(1)
        );
    }

    /// The hash of D3, written again here from the byte layout, apart from [`link`].
    fn expected_hash(previous: &[u8], row: &rusqlite::Row<'_>) -> Vec<u8> {
        fn len(value: &[u8]) -> [u8; 8] {
            (value.len() as u64).to_be_bytes()
        }
        let seq: i64 = row.get("seq").unwrap();
        let id: Vec<u8> = row.get("id").unwrap();
        let origin_journal: Vec<u8> = row.get("origin_journal").unwrap();
        let origin_seq: i64 = row.get("origin_seq").unwrap();
        let time: i64 = row.get("time_ns").unwrap();
        let depth: i64 = row.get("depth").unwrap();
        let streams: String = row.get("streams").unwrap();
        let mut message = previous.to_vec();
        message.extend(seq.to_be_bytes());
        message.extend(&id);
        message.extend(&origin_journal);
        message.extend(origin_seq.to_be_bytes());
        for column in ["world", "kind", "source", "text"] {
            let value: String = row.get(column).unwrap();
            message.extend(len(value.as_bytes()));
            message.extend(value.as_bytes());
        }
        message.extend(time.to_be_bytes());
        message.extend(depth.to_be_bytes());
        let names: Vec<&str> = streams.split(' ').collect();
        message.extend((names.len() as u64).to_be_bytes());
        for name in names {
            message.extend(len(name.as_bytes()));
            message.extend(name.as_bytes());
        }
        Sha3_512::digest(&message).to_vec()
    }

    fn new_events() -> impl Strategy<Value = Vec<NewEvent>> {
        let name = "[a-z]{2,6}".prop_filter_map("a stream name", |name| {
            StreamName::new(&format!("s{name}")).ok()
        });
        let event = (
            prop::sample::select(vec!["alpha/aria", "beta/bryn"]),
            prop::sample::select(EventKind::ALL.to_vec()),
            prop::sample::select(Source::ALL.to_vec()),
            any::<String>(),
            any::<u8>(),
            prop::collection::vec(name, 1..=8),
        )
            .prop_filter_map("streams", |(world, kind, source, text, depth, names)| {
                Some(NewEvent {
                    world: world.parse().ok()?,
                    kind,
                    source,
                    text,
                    depth,
                    streams: Streams::new(names).ok()?,
                })
            });
        prop::collection::vec(event, 1..12)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn chain_holds_for_any_events(events in new_events()) {
            let (_dir, path) = file_of(0);
            let journal = FileJournal::open(&path).unwrap();
            let id = journal.journal_id();
            let written: Vec<Event> =
                events.iter().map(|event| journal.append(event).unwrap()).collect();
            drop(journal);
            let conn = Connection::open(&path).unwrap();
            let mut previous = {
                let mut message = b"mu-journal-v1\0".to_vec();
                message.extend(id.to_bytes());
                Sha3_512::digest(&message).to_vec()
            };
            let mut statement = conn.prepare("SELECT * FROM events ORDER BY seq").unwrap();
            let mut rows = statement.query([]).unwrap();
            let mut count = 0;
            while let Some(row) = rows.next().unwrap() {
                let stored: Vec<u8> = row.get("hash").unwrap();
                let expected = expected_hash(&previous, row);
                prop_assert_eq!(&stored, &expected);
                let origin: Vec<u8> = row.get("origin_journal").unwrap();
                prop_assert_eq!(origin, id.to_bytes().to_vec());
                previous = stored;
                count += 1;
            }
            prop_assert_eq!(count, written.len());
            drop(rows);
            drop(statement);
            drop(conn);
            let journal = FileJournal::open(&path).unwrap();
            prop_assert_eq!(journal.read(Seq(1), 100).unwrap().events, written);
        }
    }
}
