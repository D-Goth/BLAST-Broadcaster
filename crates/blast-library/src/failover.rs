use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::{
    HistoryRow, HistoryStore, Kind, LibraryStats, LibraryTrack, MysqlConfig, MysqlStore, NewPlay,
    PlayLookup, SqliteStore, StoreError, TrackMeta,
};

// [LIB-83]
pub const LOCAL_ID_BASE: i64 = 1 << 40;
// [LIB-84]
const RETRY: Duration = Duration::from_secs(60);
// [LIB-85]
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

// [LIB-86]
pub struct FailoverStore {
    cfg: MysqlConfig,
    remote: RefCell<Option<MysqlStore>>,
    local: RefCell<SqliteStore>,
    down_since: Cell<Option<i64>>,
    last_try: Cell<Instant>,
    message: RefCell<Option<String>>,
}

impl FailoverStore {
    // [LIB-87]
    pub fn open(cfg: MysqlConfig, local: SqliteStore, now: i64) -> Self {
        let store = Self {
            cfg,
            remote: RefCell::new(None),
            local: RefCell::new(local),
            down_since: Cell::new(None),
            last_try: Cell::new(Instant::now()),
            message: RefCell::new(None),
        };
        match MysqlStore::connect(&store.cfg, CONNECT_TIMEOUT) {
            Ok(r) => *store.remote.borrow_mut() = Some(r),
            Err(e) => store.go_down(now, &e),
        }
        store
    }

    pub fn online(&self) -> bool {
        self.remote.borrow().is_some()
    }

    fn go_down(&self, now: i64, e: &StoreError) {
        *self.remote.borrow_mut() = None;
        if self.down_since.get().is_none() {
            self.down_since.set(Some(now));
        }
        self.last_try.set(Instant::now());
        *self.message.borrow_mut() = Some(format!(
            "MariaDB injoignable ({e}) : l'historique est écrit sur ce poste en attendant ; nouvel essai chaque minute."
        ));
    }

    fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64)
    }

    // [LIB-88]
    fn read<R>(
        &self,
        remote: impl FnOnce(&MysqlStore) -> Result<R, StoreError>,
        local: impl FnOnce(&SqliteStore) -> Result<R, StoreError>,
    ) -> Result<R, StoreError> {
        let failed = {
            let guard = self.remote.borrow();
            match guard.as_ref() {
                Some(r) => match remote(r) {
                    Ok(v) => return Ok(v),
                    Err(e) if r.is_broken() => e,
                    Err(e) => return Err(e),
                },
                None => return local(&self.local.borrow()),
            }
        };
        self.go_down(Self::now(), &failed);
        local(&self.local.borrow())
    }

    // [LIB-89]
    fn write<R>(
        &mut self,
        remote: impl FnOnce(&mut MysqlStore) -> Result<R, StoreError>,
        local: impl FnOnce(&mut SqliteStore) -> Result<R, StoreError>,
    ) -> Result<R, StoreError> {
        let failed = {
            let mut guard = self.remote.borrow_mut();
            match guard.as_mut() {
                Some(r) => match remote(r) {
                    Ok(v) => return Ok(v),
                    Err(e) if r.is_broken() => e,
                    Err(e) => return Err(e),
                },
                None => return local(&mut self.local.borrow_mut()),
            }
        };
        self.go_down(Self::now(), &failed);
        local(&mut self.local.borrow_mut())
    }
}

impl PlayLookup for FailoverStore {
    fn last_title_play(
        &self,
        path: &str,
        title: &str,
        artist: &str,
        since: i64,
    ) -> Result<Option<i64>, StoreError> {
        self.read(
            |r| r.last_title_play(path, title, artist, since),
            |l| l.last_title_play(path, title, artist, since),
        )
    }

    fn last_artist_play(&self, artist: &str, since: i64) -> Result<Option<i64>, StoreError> {
        self.read(
            |r| r.last_artist_play(artist, since),
            |l| l.last_artist_play(artist, since),
        )
    }
}

impl HistoryStore for FailoverStore {
    fn backend(&self) -> String {
        if self.online() {
            self.cfg.label()
        } else {
            format!(
                "{} — injoignable, {} en attendant",
                self.cfg.label(),
                self.local.borrow().backend()
            )
        }
    }

    fn shared(&self) -> bool {
        self.online()
    }

    // [LIB-90]
    fn poll(&mut self, _now: i64) -> Option<String> {
        if let Some(m) = self.message.borrow_mut().take() {
            return Some(m);
        }
        let since = self.down_since.get()?;
        if self.last_try.get().elapsed() < RETRY {
            return None;
        }
        self.last_try.set(Instant::now());
        let mut remote = MysqlStore::connect(&self.cfg, CONNECT_TIMEOUT).ok()?;
        let pending = self
            .local
            .borrow()
            .history_between(since, i64::MAX, None, u32::MAX)
            .unwrap_or_default();
        let copied = remote.import_plays(&pending);
        *self.remote.borrow_mut() = Some(remote);
        self.down_since.set(None);
        Some(match copied {
            Ok(n) => format!("MariaDB de nouveau joignable : {n} diffusion(s) faite(s) entre-temps recopiée(s)."),
            Err(e) => format!("MariaDB de nouveau joignable, mais la recopie des diffusions faites entre-temps a échoué : {e}"),
        })
    }

    fn upsert_tracks(&mut self, tracks: &[TrackMeta], now: i64) -> Result<usize, StoreError> {
        let _ = self.local.get_mut().upsert_tracks(tracks, now);
        self.write(|r| r.upsert_tracks(tracks, now), |_| Ok(tracks.len()))
    }

    // [LIB-91]
    fn record_play(&mut self, play: &NewPlay) -> Result<i64, StoreError> {
        self.write(
            |r| r.record_play(play),
            |l| l.record_play(play).map(|id| id + LOCAL_ID_BASE),
        )
    }

    fn finish_play(&mut self, id: i64, duration_played: f64) -> Result<(), StoreError> {
        if id >= LOCAL_ID_BASE {
            return self
                .local
                .get_mut()
                .finish_play(id - LOCAL_ID_BASE, duration_played);
        }
        self.write(|r| r.finish_play(id, duration_played), |_| Ok(()))
    }

    fn history_between(
        &self,
        from: i64,
        to: i64,
        kind: Option<Kind>,
        limit: u32,
    ) -> Result<Vec<HistoryRow>, StoreError> {
        self.read(
            |r| r.history_between(from, to, kind, limit),
            |l| l.history_between(from, to, kind, limit),
        )
    }

    fn purge_older_than(&mut self, cutoff: i64) -> Result<usize, StoreError> {
        let _ = self.local.get_mut().purge_older_than(cutoff);
        self.write(|r| r.purge_older_than(cutoff), |_| Ok(0))
    }

    fn clear_history(&mut self) -> Result<usize, StoreError> {
        self.write(|r| r.clear_history(), |l| l.clear_history())
    }

    fn stats(&self) -> Result<LibraryStats, StoreError> {
        self.read(|r| r.stats(), |l| l.stats())
    }

    fn tracks(&self) -> Result<Vec<LibraryTrack>, StoreError> {
        self.read(|r| r.tracks(), |l| l.tracks())
    }

    fn track_mtimes(&self) -> Result<HashMap<String, i64>, StoreError> {
        self.local.borrow().track_mtimes()
    }

    fn set_kind(
        &mut self,
        path: &str,
        kind: Option<Kind>,
        effective: Kind,
        now: i64,
    ) -> Result<(), StoreError> {
        let _ = self.local.get_mut().set_kind(path, kind, effective, now);
        self.write(|r| r.set_kind(path, kind, effective, now), |_| Ok(()))
    }

    fn kind_overrides(&self) -> Result<HashMap<String, Kind>, StoreError> {
        self.read(|r| r.kind_overrides(), |l| l.kind_overrides())
    }

    fn import_plays(&mut self, rows: &[HistoryRow]) -> Result<usize, StoreError> {
        self.write(|r| r.import_plays(rows), |l| l.import_plays(rows))
    }
}

// [LIB-92]
pub fn copy_store(
    from: &dyn HistoryStore,
    to: &mut dyn HistoryStore,
    now: i64,
) -> Result<(usize, usize), StoreError> {
    let tracks: Vec<TrackMeta> = from
        .tracks()?
        .into_iter()
        .map(|t| TrackMeta {
            path: t.path,
            title: t.title,
            artist: t.artist,
            genre: t.genre,
            year: t.year,
            duration: t.duration,
            kind: t.kind,
            bpm: t.bpm,
            ..Default::default()
        })
        .collect();
    for chunk in tracks.chunks(500) {
        to.upsert_tracks(chunk, now)?;
    }
    for (path, kind) in from.kind_overrides()? {
        to.set_kind(&path, Some(kind), kind, now)?;
    }
    let plays = from.history_between(0, i64::MAX, None, u32::MAX)?;
    let added = to.import_plays(&plays)?;
    Ok((tracks.len(), added))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Option<MysqlConfig> {
        let url = std::env::var("BLAST_TEST_MYSQL").ok()?;
        let mut it = url.split(':');
        Some(MysqlConfig {
            host: it.next()?.into(),
            port: it.next()?.parse().ok()?,
            database: it.next()?.into(),
            user: it.next()?.into(),
            password: it.next()?.into(),
            tls: false,
            accept_invalid_certs: false,
        })
    }

    fn play(path: &str, artist: &str, at: i64) -> NewPlay {
        NewPlay {
            path: path.into(),
            title: format!("titre {path}"),
            artist: artist.into(),
            kind: Kind::Morceau,
            started_at: at,
            on_air: true,
            listeners: Some(3),
        }
    }

    #[test]
    fn mysql_store_round_trip_and_failover() {
        let Some(cfg) = cfg() else {
            return;
        };
        let mut r = MysqlStore::connect(&cfg, CONNECT_TIMEOUT).unwrap();
        r.wipe();
        let meta = TrackMeta {
            path: "/m/Ghost/Mary on a Cross.mp3".into(),
            title: "Mary on a Cross".into(),
            artist: "Ghost".into(),
            ..Default::default()
        };
        r.upsert_tracks(std::slice::from_ref(&meta), 1).unwrap();
        let id = r.record_play(&play(&meta.path, "Ghost", 1000)).unwrap();
        assert_eq!(
            r.record_play(&play(&meta.path, "Ghost", 1000)).unwrap(),
            id,
            "même diffusion vue par deux postes"
        );
        r.finish_play(id, 245.0).unwrap();
        assert_eq!(
            r.last_artist_play("ghost", 900).unwrap(),
            Some(1000),
            "artiste sans tenir compte de la casse"
        );
        assert_eq!(
            r.last_title_play(
                "/autre.mp3",
                "TITRE /m/Ghost/Mary on a Cross.mp3",
                "GHOST",
                0
            )
            .unwrap(),
            Some(1000)
        );
        let t = r
            .tracks()
            .unwrap()
            .into_iter()
            .find(|t| t.path == meta.path)
            .unwrap();
        assert_eq!((t.play_count, t.last_played), (1, Some(1000)));

        r.set_kind(&meta.path, Some(Kind::Jingle), Kind::Jingle, 2)
            .unwrap();
        assert_eq!(
            r.kind_overrides().unwrap().get(&meta.path),
            Some(&Kind::Jingle)
        );
        assert_eq!(
            r.tracks()
                .unwrap()
                .into_iter()
                .find(|t| t.path == meta.path)
                .unwrap()
                .kind,
            Kind::Jingle
        );
        assert_eq!(
            r.history_between(0, i64::MAX, Some(Kind::Jingle), 10)
                .unwrap()
                .len(),
            1
        );
        r.set_kind(&meta.path, None, Kind::Morceau, 2).unwrap();
        assert!(r.kind_overrides().unwrap().is_empty());

        let mut local = SqliteStore::open_in_memory().unwrap();
        local.record_play(&play("/m/a.mp3", "A", 2000)).unwrap();
        local.record_play(&play(&meta.path, "Ghost", 1000)).unwrap();
        let (_, added) = copy_store(&local, &mut r, 3).unwrap();
        assert_eq!(added, 1, "la diffusion déjà présente n'est pas doublée");
        assert_eq!(copy_store(&local, &mut r, 3).unwrap().1, 0);

        let mut bad = cfg.clone();
        bad.port = 1;
        let mut f = FailoverStore::open(bad, SqliteStore::open_in_memory().unwrap(), 5000);
        assert!(!f.online() && !f.shared());
        assert!(f.poll(5000).unwrap().contains("injoignable"));
        let lid = f.record_play(&play("/m/b.mp3", "B", 5001)).unwrap();
        assert!(lid >= LOCAL_ID_BASE);
        f.finish_play(lid, 10.0).unwrap();
        f.cfg = cfg.clone();
        f.last_try.set(Instant::now() - RETRY);
        assert!(f.poll(5100).unwrap().contains("1 diffusion"));
        assert!(f.online() && f.shared());
        assert_eq!(
            r.last_artist_play("B", 5000).unwrap(),
            Some(5001),
            "rattrapage après la panne"
        );
        r.clear_history().unwrap();
    }
}
