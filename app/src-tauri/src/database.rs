use std::path::Path;
use std::sync::{Arc, Mutex};

use blast_library::{FailoverStore, HistoryStore, SqliteStore, StoreError};
use serde::Serialize;

use crate::config::{DatabaseSettings, DbBackend};
use crate::secrets::{Secrets, DB_KEY};

// [DBS-01]
#[derive(Debug, Clone, Default, Serialize)]
pub struct LibInfo {
    pub tracks: i64,
    pub plays: i64,
    pub backend: String,
    pub shared: bool,
}

// [DBS-02]
pub type SharedLibInfo = Arc<Mutex<LibInfo>>;

// [DBS-03]
pub fn open_store(
    db_path: &Path,
    settings: &DatabaseSettings,
    secrets: &Secrets,
    now: i64,
) -> Result<Box<dyn HistoryStore>, StoreError> {
    let local = SqliteStore::open(db_path)?;
    Ok(match settings.backend {
        DbBackend::Sqlite => Box::new(local),
        DbBackend::Mysql => {
            let password = secrets.get(DB_KEY).unwrap_or_default();
            Box::new(FailoverStore::open(settings.mysql(password), local, now))
        }
    })
}
