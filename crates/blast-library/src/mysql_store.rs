use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::Duration;

use mysql::prelude::Queryable;
use mysql::{params, Conn, OptsBuilder, SslOpts, TxOpts};

use crate::{
    path_hash, HistoryRow, HistoryStore, Kind, LibraryStats, LibraryTrack, NewPlay, PlayLookup,
    StoreError, TrackMeta,
};

// [LIB-70]
const SCHEMA_VERSION: &str = "1";

// [LIB-71]
const TABLES: [&str; 3] = [
    "CREATE TABLE IF NOT EXISTS blast_meta (
        k VARCHAR(64) NOT NULL PRIMARY KEY,
        v VARCHAR(255) NOT NULL
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    "CREATE TABLE IF NOT EXISTS tracks (
        id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
        path_hash     BIGINT NOT NULL,
        path          TEXT NOT NULL,
        title         VARCHAR(500) NOT NULL DEFAULT '',
        artist        VARCHAR(500) NOT NULL DEFAULT '',
        album         VARCHAR(500) NOT NULL DEFAULT '',
        genre         VARCHAR(255) NOT NULL DEFAULT '',
        year          INT NULL,
        duration      DOUBLE NULL,
        kind          VARCHAR(16) NOT NULL DEFAULT 'morceau',
        kind_override VARCHAR(16) NULL,
        bpm           DOUBLE NULL,
        mtime         BIGINT NULL,
        added_at      BIGINT NOT NULL,
        play_count    BIGINT NOT NULL DEFAULT 0,
        last_played   BIGINT NULL,
        UNIQUE KEY uq_tracks_path (path_hash),
        KEY idx_tracks_artist (artist(191))
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    "CREATE TABLE IF NOT EXISTS historique_diffusion (
        id              BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
        path_hash       BIGINT NOT NULL,
        path            TEXT NOT NULL,
        title           VARCHAR(500) NOT NULL,
        artist          VARCHAR(500) NOT NULL,
        kind            VARCHAR(16) NOT NULL DEFAULT 'morceau',
        started_at      BIGINT NOT NULL,
        duration_played DOUBLE NULL,
        on_air          TINYINT NOT NULL DEFAULT 0,
        listeners       INT NULL,
        UNIQUE KEY uq_hist_play (path_hash, started_at),
        KEY idx_hist_started (started_at),
        KEY idx_hist_artist (artist(191), started_at),
        KEY idx_hist_kind (kind, started_at)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
];

// [LIB-72]
pub const MYSQL_SCRIPT: &str = include_str!("../sql/mariadb.sql");

// [LIB-73]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MysqlConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: String,
    pub tls: bool,
    pub accept_invalid_certs: bool,
}

impl MysqlConfig {
    pub fn label(&self) -> String {
        format!(
            "MariaDB / MySQL ({}@{}:{}/{})",
            self.user, self.host, self.port, self.database
        )
    }
}

// [LIB-74]
pub struct MysqlStore {
    conn: RefCell<Conn>,
    label: String,
    version: String,
    broken: Cell<bool>,
}

// [LIB-75]
fn cut(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

impl MysqlStore {
    // [LIB-76]
    pub fn connect(cfg: &MysqlConfig, timeout: Duration) -> Result<Self, StoreError> {
        let mut opts = OptsBuilder::new()
            .ip_or_hostname(Some(cfg.host.trim()))
            .tcp_port(cfg.port)
            .user(Some(cfg.user.trim()))
            .pass(Some(cfg.password.as_str()))
            .db_name(Some(cfg.database.trim()))
            .prefer_socket(false)
            .tcp_connect_timeout(Some(timeout))
            .read_timeout(Some(Duration::from_secs(5)))
            .write_timeout(Some(Duration::from_secs(5)));
        if cfg.tls {
            opts = opts.ssl_opts(
                SslOpts::default().with_danger_accept_invalid_certs(cfg.accept_invalid_certs),
            );
        }
        let mut conn = Conn::new(opts).map_err(describe)?;
        for t in TABLES {
            conn.query_drop(t).map_err(describe)?;
        }
        conn.exec_drop(
            "INSERT INTO blast_meta(k, v) VALUES ('schema_version', :v)
             ON DUPLICATE KEY UPDATE v = VALUES(v)",
            params! { "v" => SCHEMA_VERSION },
        )
        .map_err(describe)?;
        let version: String = conn
            .query_first("SELECT VERSION()")
            .map_err(describe)?
            .unwrap_or_default();
        Ok(Self {
            conn: RefCell::new(conn),
            label: cfg.label(),
            version,
            broken: Cell::new(false),
        })
    }

    #[cfg(test)]
    pub(crate) fn wipe(&self) {
        self.with(|c| c.query_drop("DELETE FROM tracks; DELETE FROM historique_diffusion"))
            .unwrap();
    }

    pub fn server_version(&self) -> &str {
        &self.version
    }

    pub fn is_broken(&self) -> bool {
        self.broken.get()
    }

    fn fail(&self, e: mysql::Error) -> StoreError {
        if matches!(
            e,
            mysql::Error::IoError(_)
                | mysql::Error::CodecError(_)
                | mysql::Error::DriverError(_)
                | mysql::Error::TlsError(_)
        ) {
            self.broken.set(true);
        }
        describe(e)
    }

    fn with<R>(&self, f: impl FnOnce(&mut Conn) -> mysql::Result<R>) -> Result<R, StoreError> {
        let mut conn = self.conn.borrow_mut();
        f(&mut conn).map_err(|e| self.fail(e))
    }
}

// [LIB-77]
fn describe(e: mysql::Error) -> StoreError {
    let text = match &e {
        mysql::Error::MySqlError(m) if m.code == 1045 => {
            "accès refusé : vérifie l'utilisateur et le mot de passe".to_string()
        }
        mysql::Error::MySqlError(m) if m.code == 1049 => {
            "la base n'existe pas : lance d'abord le script SQL de création".to_string()
        }
        mysql::Error::MySqlError(m) if m.code == 1142 || m.code == 1044 => format!(
            "droits insuffisants pour cet utilisateur ({}) : voir le script SQL de création",
            m.message
        ),
        mysql::Error::TlsError(t) => {
            format!("connexion chiffrée impossible ({t}) ; certificat auto-signé ? coche « Accepter un certificat auto-signé »")
        }
        _ => e.to_string(),
    };
    StoreError(text)
}

type HistTuple = (
    i64,
    String,
    String,
    String,
    String,
    i64,
    Option<f64>,
    i64,
    Option<u32>,
);

fn hist_row(t: HistTuple) -> HistoryRow {
    HistoryRow {
        id: t.0,
        path: t.1,
        title: t.2,
        artist: t.3,
        kind: Kind::parse(&t.4).unwrap_or_default(),
        started_at: t.5,
        duration_played: t.6,
        on_air: t.7 != 0,
        listeners: t.8,
    }
}

// [LIB-78]
impl PlayLookup for MysqlStore {
    fn last_title_play(
        &self,
        path: &str,
        title: &str,
        artist: &str,
        since: i64,
    ) -> Result<Option<i64>, StoreError> {
        self.with(|c| {
            c.exec_first::<Option<i64>, _, _>(
                "SELECT MAX(started_at) FROM historique_diffusion
                 WHERE started_at >= :since AND kind = 'morceau'
                   AND (path_hash = :h OR (:title <> '' AND title = :title AND artist = :artist))",
                params! { "since" => since, "h" => path_hash(path), "title" => title, "artist" => artist },
            )
            .map(Option::flatten)
        })
    }

    fn last_artist_play(&self, artist: &str, since: i64) -> Result<Option<i64>, StoreError> {
        self.with(|c| {
            c.exec_first::<Option<i64>, _, _>(
                "SELECT MAX(started_at) FROM historique_diffusion
                 WHERE started_at >= :since AND kind = 'morceau' AND artist = :artist",
                params! { "since" => since, "artist" => artist },
            )
            .map(Option::flatten)
        })
    }
}

impl HistoryStore for MysqlStore {
    fn backend(&self) -> String {
        self.label.clone()
    }

    fn shared(&self) -> bool {
        true
    }

    // [LIB-79]
    fn upsert_tracks(&mut self, tracks: &[TrackMeta], now: i64) -> Result<usize, StoreError> {
        self.with(|c| {
            let mut tx = c.start_transaction(TxOpts::default())?;
            tx.exec_batch(
                "INSERT INTO tracks(path_hash, path, title, artist, album, genre, year, duration, kind, bpm, mtime, added_at)
                 VALUES (:h, :path, :title, :artist, :album, :genre, :year, :duration, :kind, :bpm, :mtime, :now)
                 ON DUPLICATE KEY UPDATE
                    path = VALUES(path), title = VALUES(title), artist = VALUES(artist), album = VALUES(album),
                    genre = VALUES(genre), year = VALUES(year), duration = VALUES(duration), kind = VALUES(kind),
                    bpm = COALESCE(VALUES(bpm), bpm), mtime = COALESCE(VALUES(mtime), mtime)",
                tracks.iter().map(|t| {
                    params! {
                        "h" => path_hash(&t.path),
                        "path" => &t.path,
                        "title" => cut(&t.title, 500),
                        "artist" => cut(&t.artist, 500),
                        "album" => cut(&t.album, 500),
                        "genre" => cut(&t.genre, 255),
                        "year" => t.year,
                        "duration" => t.duration,
                        "kind" => t.kind.as_str(),
                        "bpm" => t.bpm.map(|b| b as f64),
                        "mtime" => t.mtime,
                        "now" => now,
                    }
                }),
            )?;
            tx.commit()
        })?;
        Ok(tracks.len())
    }

    // [LIB-80]
    fn record_play(&mut self, p: &NewPlay) -> Result<i64, StoreError> {
        let h = path_hash(&p.path);
        self.with(|c| {
            c.exec_drop(
                "INSERT INTO historique_diffusion(path_hash, path, title, artist, kind, started_at, on_air, listeners)
                 VALUES (:h, :path, :title, :artist, :kind, :at, :on_air, :listeners)
                 ON DUPLICATE KEY UPDATE id = LAST_INSERT_ID(id)",
                params! {
                    "h" => h,
                    "path" => &p.path,
                    "title" => cut(&p.title, 500),
                    "artist" => cut(&p.artist, 500),
                    "kind" => p.kind.as_str(),
                    "at" => p.started_at,
                    "on_air" => p.on_air as i64,
                    "listeners" => p.listeners,
                },
            )?;
            let id = c.last_insert_id() as i64;
            if c.affected_rows() != 1 {
                return Ok(id);
            }
            c.exec_drop(
                "UPDATE tracks SET play_count = play_count + 1, last_played = :at WHERE path_hash = :h",
                params! { "h" => h, "at" => p.started_at },
            )?;
            Ok(id)
        })
    }

    fn finish_play(&mut self, id: i64, duration_played: f64) -> Result<(), StoreError> {
        self.with(|c| {
            c.exec_drop(
                "UPDATE historique_diffusion SET duration_played = :d WHERE id = :id",
                params! { "id" => id, "d" => duration_played },
            )
        })
    }

    fn history_between(
        &self,
        from: i64,
        to: i64,
        kind: Option<Kind>,
        limit: u32,
    ) -> Result<Vec<HistoryRow>, StoreError> {
        self.with(|c| {
            c.exec::<HistTuple, _, _>(
                "SELECT id, path, title, artist, kind, started_at, duration_played, on_air, listeners
                 FROM historique_diffusion
                 WHERE started_at >= :from AND started_at < :to AND (:kind IS NULL OR kind = :kind)
                 ORDER BY started_at DESC, id DESC LIMIT :lim",
                params! { "from" => from, "to" => to, "kind" => kind.map(Kind::as_str), "lim" => limit as u64 },
            )
        })
        .map(|rows| rows.into_iter().map(hist_row).collect())
    }

    fn purge_older_than(&mut self, cutoff: i64) -> Result<usize, StoreError> {
        self.with(|c| {
            c.exec_drop(
                "DELETE FROM historique_diffusion WHERE started_at < :cutoff",
                params! { "cutoff" => cutoff },
            )?;
            Ok(c.affected_rows() as usize)
        })
    }

    fn clear_history(&mut self) -> Result<usize, StoreError> {
        self.with(|c| {
            c.query_drop("DELETE FROM historique_diffusion")?;
            Ok(c.affected_rows() as usize)
        })
    }

    fn stats(&self) -> Result<LibraryStats, StoreError> {
        self.with(|c| {
            let tracks: Option<i64> = c.query_first("SELECT COUNT(*) FROM tracks")?;
            let plays: Option<i64> = c.query_first("SELECT COUNT(*) FROM historique_diffusion")?;
            Ok(LibraryStats {
                tracks: tracks.unwrap_or(0),
                plays: plays.unwrap_or(0),
            })
        })
    }

    fn tracks(&self) -> Result<Vec<LibraryTrack>, StoreError> {
        type T = (
            String,
            String,
            String,
            String,
            Option<i32>,
            Option<f64>,
            Option<f64>,
            String,
            i64,
            Option<i64>,
        );
        self.with(|c| {
            c.query_map(
                "SELECT path, title, artist, genre, year, bpm, duration, COALESCE(kind_override, kind),
                        play_count, last_played
                 FROM tracks ORDER BY path",
                |t: T| LibraryTrack {
                    path: t.0,
                    title: t.1,
                    artist: t.2,
                    genre: t.3,
                    year: t.4,
                    bpm: t.5.map(|b| b as f32),
                    duration: t.6,
                    kind: Kind::parse(&t.7).unwrap_or_default(),
                    play_count: t.8,
                    last_played: t.9,
                },
            )
        })
    }

    fn track_mtimes(&self) -> Result<HashMap<String, i64>, StoreError> {
        self.with(|c| {
            c.query_map(
                "SELECT path, mtime FROM tracks WHERE mtime IS NOT NULL",
                |(p, m): (String, i64)| (p, m),
            )
        })
        .map(|v| v.into_iter().collect())
    }

    // [LIB-81]
    fn set_kind(
        &mut self,
        path: &str,
        kind: Option<Kind>,
        effective: Kind,
        now: i64,
    ) -> Result<(), StoreError> {
        let h = path_hash(path);
        self.with(|c| {
            let mut tx = c.start_transaction(TxOpts::default())?;
            tx.exec_drop(
                "INSERT INTO tracks(path_hash, path, kind, kind_override, added_at)
                 VALUES (:h, :path, :kind, :ov, :now)
                 ON DUPLICATE KEY UPDATE kind_override = VALUES(kind_override)",
                params! { "h" => h, "path" => path, "kind" => effective.as_str(), "ov" => kind.map(Kind::as_str), "now" => now },
            )?;
            tx.exec_drop(
                "UPDATE historique_diffusion SET kind = :kind WHERE path_hash = :h",
                params! { "h" => h, "kind" => effective.as_str() },
            )?;
            tx.commit()
        })
    }

    fn kind_overrides(&self) -> Result<HashMap<String, Kind>, StoreError> {
        self.with(|c| {
            c.query_map(
                "SELECT path, kind_override FROM tracks WHERE kind_override IS NOT NULL",
                |(p, k): (String, String)| (p, k),
            )
        })
        .map(|v| {
            v.into_iter()
                .filter_map(|(p, k)| Kind::parse(&k).map(|k| (p, k)))
                .collect()
        })
    }

    // [LIB-82]
    fn import_plays(&mut self, rows: &[HistoryRow]) -> Result<usize, StoreError> {
        if rows.is_empty() {
            return Ok(0);
        }
        self.with(|c| {
            let before: Option<i64> = c.query_first("SELECT COUNT(*) FROM historique_diffusion")?;
            let mut tx = c.start_transaction(TxOpts::default())?;
            for chunk in rows.chunks(500) {
                tx.exec_batch(
                    "INSERT IGNORE INTO historique_diffusion(path_hash, path, title, artist, kind, started_at, duration_played, on_air, listeners)
                     VALUES (:h, :path, :title, :artist, :kind, :at, :d, :on_air, :listeners)",
                    chunk.iter().map(|r| {
                        params! {
                            "h" => path_hash(&r.path),
                            "path" => &r.path,
                            "title" => cut(&r.title, 500),
                            "artist" => cut(&r.artist, 500),
                            "kind" => r.kind.as_str(),
                            "at" => r.started_at,
                            "d" => r.duration_played,
                            "on_air" => r.on_air as i64,
                            "listeners" => r.listeners,
                        }
                    }),
                )?;
            }
            tx.query_drop(
                "UPDATE tracks t
                 JOIN (SELECT path_hash, COUNT(*) AS n, MAX(started_at) AS last
                       FROM historique_diffusion GROUP BY path_hash) h ON h.path_hash = t.path_hash
                 SET t.play_count = h.n, t.last_played = h.last",
            )?;
            tx.commit()?;
            let after: Option<i64> = c.query_first("SELECT COUNT(*) FROM historique_diffusion")?;
            Ok((after.unwrap_or(0) - before.unwrap_or(0)).max(0) as usize)
        })
    }
}
