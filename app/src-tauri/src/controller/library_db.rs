use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use blast_library::{HistoryRow, Kind};

use super::{now_secs, open_library, Controller};
use crate::config::DatabaseSettings;
use crate::database::{LibInfo, SharedLibInfo};
use crate::journal;
use crate::playlist::classify;

// [DBS-04]
const SHARED_REFRESH: Duration = Duration::from_secs(30);

// [DBS-05]
pub struct DbState {
    pub settings: DatabaseSettings,
    pub path: PathBuf,
    pub info: SharedLibInfo,
    last_refresh: Instant,
}

impl DbState {
    pub fn new(settings: DatabaseSettings) -> Self {
        Self {
            settings,
            path: PathBuf::new(),
            info: SharedLibInfo::default(),
            last_refresh: Instant::now(),
        }
    }
}

impl Controller {
    // [DBS-06]
    pub(super) fn refresh_lib_info(&self) {
        let info = match &self.auto.history {
            Some(h) => {
                let stats = h.stats().ok();
                LibInfo {
                    tracks: stats.map_or(0, |s| s.tracks),
                    plays: stats.map_or(0, |s| s.plays),
                    backend: h.backend(),
                    shared: h.shared(),
                }
            }
            None => LibInfo {
                backend: "indisponible".into(),
                ..Default::default()
            },
        };
        if let Ok(mut slot) = self.db.info.lock() {
            *slot = info;
        }
    }

    // [DBS-07]
    pub(super) fn load_kind_overrides(&mut self) {
        let map = self
            .auto
            .history
            .as_ref()
            .and_then(|h| h.kind_overrides().ok())
            .unwrap_or_default();
        self.categories.overrides = Arc::new(map);
        let changed = self.playlist.reclassify(&self.categories);
        let queued = self.upnext.reclassify(&self.categories);
        if changed || queued {
            self.emit_playlist();
        }
    }

    // [DBS-08]
    pub(super) fn apply_database(&mut self, settings: DatabaseSettings) {
        if settings == self.db.settings {
            return;
        }
        self.db.settings = settings;
        self.library_reload();
    }

    // [DBS-09]
    pub(super) fn library_reload(&mut self) {
        if self.db.path.as_os_str().is_empty() {
            return;
        }
        let (library, warning) = open_library(
            &self.db.path,
            &self.db.settings,
            &self.secrets,
            self.auto.settings.memory_size,
            None,
        );
        if let Some(w) = warning {
            self.notice("error", w);
        }
        self.auto.history = library;
        if let Some(h) = &self.auto.history {
            journal::info(format!("base : {}", h.backend()));
        }
        self.load_kind_overrides();
        self.load_library_tracks();
        self.refresh_lib_info();
        self.emit_history();
    }

    // [DBS-10]
    pub(super) fn library_poll(&mut self) {
        let refresh = self.db.last_refresh.elapsed() >= SHARED_REFRESH;
        if refresh {
            self.db.last_refresh = Instant::now();
        }
        let Some(h) = self.auto.history.as_mut() else {
            return;
        };
        let (message, reloaded) = h.poll(now_secs(), refresh);
        if let Some(m) = message {
            let level = if h.shared() { "info" } else { "warn" };
            journal::warn(&m);
            self.notice(level, m);
        }
        if reloaded {
            self.load_kind_overrides();
            self.emit_history();
        }
        if reloaded || refresh {
            self.refresh_lib_info();
        }
    }

    // [DBS-11]
    pub(super) fn set_track_kind(&mut self, path: PathBuf, kind: Option<Kind>) {
        let key = path.to_string_lossy().into_owned();
        let mut overrides = (*self.categories.overrides).clone();
        match kind {
            Some(k) => overrides.insert(key.clone(), k),
            None => overrides.remove(&key),
        };
        self.categories.overrides = Arc::new(overrides);
        let effective = classify(&path, &self.categories);
        if let Some(h) = self.auto.history.as_mut() {
            if let Err(e) = h.set_kind(&key, kind, effective, now_secs()) {
                self.notice("error", format!("Type non enregistré dans la base : {e}"));
            }
        }
        let changed = self.playlist.reclassify(&self.categories);
        let queued = self.upnext.reclassify(&self.categories);
        if changed || queued {
            self.emit_playlist();
        }
        for t in self.rot.tracks.iter_mut().filter(|t| t.path == key) {
            t.kind = effective;
        }
        self.emit_history();
    }

    // [DBS-12]
    pub(super) fn history_rows(
        &self,
        from: i64,
        to: i64,
        kind: Option<Kind>,
    ) -> Result<Vec<HistoryRow>, String> {
        self.auto
            .history
            .as_ref()
            .ok_or_else(|| "Base de données indisponible.".to_string())?
            .between(from, to, kind)
            .map_err(|e| e.to_string())
    }
}
