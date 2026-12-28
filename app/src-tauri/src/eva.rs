use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

// [EVA-01]
const TIMEOUT: Duration = Duration::from_secs(8);
// [EVA-02]
const MAX_BODY: usize = 8 * 1024;

// [EVA-03]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Deviner {
    #[default]
    Artiste,
    Titre,
}

// [EVA-04]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "type")]
pub enum EvaMessage {
    Debut,
    Manche {
        deviner: Deviner,
        artiste: String,
        titre: String,
        mauvaises: Vec<String>,
        duree: u32,
    },
    Reveler,
    Fin,
}

impl EvaMessage {
    pub fn label(&self) -> &'static str {
        match self {
            EvaMessage::Debut => "début",
            EvaMessage::Manche { .. } => "manche",
            EvaMessage::Reveler => "révélation",
            EvaMessage::Fin => "fin",
        }
    }
}

// [EVA-05]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaError {
    Refused(String),
    BadKey,
    Rejected(String),
    Unreachable(String),
}

impl std::fmt::Display for EvaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvaError::Refused(m) => write!(f, "message refusé : {m}"),
            EvaError::BadKey => write!(f, "clé refusée"),
            EvaError::Rejected(m) => write!(f, "{m}"),
            EvaError::Unreachable(m) => write!(f, "Eva ne répond pas ({m})"),
        }
    }
}

#[derive(Deserialize, Default)]
struct Answer {
    #[serde(default)]
    message: String,
    #[serde(default)]
    error: String,
}

// [EVA-06]
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false)
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

// [EVA-07]
pub fn send(
    agent: &ureq::Agent,
    url: &str,
    key: &str,
    msg: &EvaMessage,
) -> Result<String, EvaError> {
    let body = serde_json::to_string(msg).map_err(|e| EvaError::Refused(e.to_string()))?;
    if body.len() > MAX_BODY {
        return Err(EvaError::Refused("message trop long".into()));
    }
    let mut resp = agent
        .post(url)
        .header("Content-Type", "application/json; charset=utf-8")
        .header(
            "User-Agent",
            concat!("BLAST-Broadcaster/", env!("CARGO_PKG_VERSION")),
        )
        .header("X-Eva-Cle", key)
        .send(body.as_bytes())
        .map_err(|e| EvaError::Unreachable(e.to_string()))?;
    let status = resp.status().as_u16();
    let text = resp
        .body_mut()
        .with_config()
        .limit(16 * 1024)
        .read_to_string()
        .unwrap_or_default();
    interpret(status, &text)
}

// [EVA-08]
pub fn interpret(status: u16, body: &str) -> Result<String, EvaError> {
    let a: Answer = serde_json::from_str(body).unwrap_or_default();
    let why = |fallback: &str| {
        let m = if a.error.trim().is_empty() {
            fallback
        } else {
            a.error.trim()
        };
        m.chars().take(200).collect::<String>()
    };
    match status {
        200 => Ok(a.message.chars().take(200).collect()),
        400 => Err(EvaError::Refused(why("message mal formé"))),
        401 | 403 => Err(EvaError::BadKey),
        409 => Err(EvaError::Rejected(why("Eva refuse pour l'instant"))),
        503 => Err(EvaError::Unreachable(why("service indisponible"))),
        s => Err(EvaError::Unreachable(format!("HTTP {s}"))),
    }
}

// [EVA-09]
pub fn test_key(url: &str, key: &str) -> Result<String, String> {
    match send(&agent(), url, key, &EvaMessage::Fin) {
        Ok(_) | Err(EvaError::Rejected(_)) => Ok("Clé acceptée par Eva".into()),
        Err(e) => Err(e.to_string()),
    }
}

// [EVA-10]
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' => 'u',
            'ý' | 'ÿ' => 'y',
            'š' | 'ś' => 's',
            'ž' | 'ź' | 'ż' => 'z',
            'ł' => 'l',
            'ř' => 'r',
            'ß' => 's',
            'æ' => 'a',
            'œ' => 'o',
            '&' => ' ',
            c => c,
        };
        if c.is_alphanumeric() {
            out.push(c);
            space = false;
        } else if !space && !out.is_empty() {
            out.push(' ');
            space = true;
        }
    }
    out.trim_end().to_string()
}

// [EVA-11]
pub fn main_artist(artist: &str) -> String {
    let lower = artist.to_lowercase();
    let mut cut = artist.len();
    for sep in [
        " feat.",
        " feat ",
        " ft.",
        " ft ",
        " featuring ",
        " (feat",
        " [feat",
        " (ft",
        " with ",
    ] {
        if let Some(i) = lower.find(sep) {
            if artist.is_char_boundary(i) {
                cut = cut.min(i);
            }
        }
    }
    artist[..cut].trim().to_string()
}

// [EVA-12]
const NOISE_STEMS: [&str; 8] = [
    "remaster",
    "official",
    "video",
    "clip",
    "audio",
    "lyric",
    "visualizer",
    "explicit",
];
const NOISE_WORDS: [&str; 7] = ["hd", "hq", "4k", "feat", "ft", "featuring", "edit"];

fn is_noise(part: &str) -> bool {
    let f = part.to_lowercase();
    f.split(|c: char| !c.is_alphanumeric())
        .any(|w| NOISE_STEMS.iter().any(|n| w.starts_with(n)) || NOISE_WORDS.contains(&w))
}

// [EVA-13]
pub fn clean_title(title: &str) -> String {
    let mut out = String::new();
    let mut rest = title;
    while let Some(open) = rest.find(['(', '[']) {
        let close_ch = if rest[open..].starts_with('(') {
            ')'
        } else {
            ']'
        };
        let Some(len) = rest[open..].find(close_ch) else {
            break;
        };
        let inner = &rest[open + 1..open + len];
        out.push_str(&rest[..open]);
        if !is_noise(inner) {
            out.push_str(&rest[open..=open + len]);
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    let mut t = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(i) = t.rfind(" - ") {
        if is_noise(&t[i + 3..]) {
            t.truncate(i);
        }
    }
    let t = t.trim().trim_end_matches(['-', '–']).trim();
    if t.is_empty() {
        title.trim().to_string()
    } else {
        t.to_string()
    }
}

// [EVA-14]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Candidate {
    pub artist: String,
    pub title: String,
    pub genre: String,
    pub year: Option<i32>,
    artist_key: String,
    title_key: String,
    genre_key: String,
}

impl Candidate {
    pub fn new(artist: &str, title: &str, genre: &str, year: Option<i32>) -> Self {
        let artist = main_artist(artist);
        let title = clean_title(title);
        let genre = genre.trim().to_string();
        Self {
            artist_key: fold(&artist),
            title_key: fold(&title),
            genre_key: fold(&genre),
            artist,
            title,
            genre,
            year,
        }
    }

    pub fn answer(&self, deviner: Deviner) -> &str {
        match deviner {
            Deviner::Artiste => &self.artist,
            Deviner::Titre => &self.title,
        }
    }

    fn key(&self, deviner: Deviner) -> &str {
        match deviner {
            Deviner::Artiste => &self.artist_key,
            Deviner::Titre => &self.title_key,
        }
    }
}

fn shuffle<T>(list: &mut [T], seed: &mut u64) {
    for i in (1..list.len()).rev() {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        let j = (*seed % (i as u64 + 1)) as usize;
        list.swap(i, j);
    }
}

// [EVA-15]
pub fn count_wrong(
    deviner: Deviner,
    target: &Candidate,
    pool: &[Candidate],
    limit: usize,
) -> usize {
    let goal = target.key(deviner);
    if goal.is_empty() {
        return 0;
    }
    let mut seen: Vec<&str> = Vec::with_capacity(limit);
    for c in pool {
        let k = c.key(deviner);
        if !k.is_empty() && k != goal && !seen.contains(&k) {
            seen.push(k);
            if seen.len() >= limit {
                break;
            }
        }
    }
    seen.len()
}

// [EVA-16]
pub fn pick_wrong(
    deviner: Deviner,
    target: &Candidate,
    pool: &[Candidate],
    seed: u64,
) -> Vec<String> {
    let goal = target.key(deviner);
    if goal.is_empty() {
        return Vec::new();
    }
    let decade = target.year.map(|y| y.div_euclid(10));
    let tier = |c: &Candidate| -> u8 {
        if deviner == Deviner::Titre
            && !target.artist_key.is_empty()
            && c.artist_key == target.artist_key
        {
            0
        } else if !target.genre_key.is_empty() && c.genre_key == target.genre_key {
            1
        } else if decade.is_some() && c.year.map(|y| y.div_euclid(10)) == decade {
            2
        } else {
            3
        }
    };
    let mut best: HashMap<&str, (u8, &str)> = HashMap::new();
    for c in pool {
        let key = c.key(deviner);
        if key.is_empty() || key == goal {
            continue;
        }
        let t = tier(c);
        let e = best.entry(key).or_insert((t, c.answer(deviner)));
        if t < e.0 {
            *e = (t, c.answer(deviner));
        }
    }
    let mut tiers: [Vec<(&str, &str)>; 4] = Default::default();
    for (key, (t, text)) in best {
        tiers[t as usize].push((key, text));
    }
    let mut seed = seed | 1;
    let mut out = Vec::new();
    for list in &mut tiers {
        list.sort_unstable();
        shuffle(list, &mut seed);
        for (_, text) in list.iter() {
            if out.len() == 3 {
                return out;
            }
            out.push(text.trim().to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(artist: &str, title: &str, genre: &str, year: i32) -> Candidate {
        Candidate::new(artist, title, genre, Some(year))
    }

    #[test]
    fn messages_follow_the_eva_format() {
        let m = EvaMessage::Manche {
            deviner: Deviner::Artiste,
            artiste: "Depeche Mode".into(),
            titre: "Enjoy the Silence".into(),
            mauvaises: vec![
                "New Order".into(),
                "The Cure".into(),
                "Tears for Fears".into(),
            ],
            duree: 25,
        };
        assert_eq!(
            serde_json::to_string(&m).unwrap(),
            r#"{"type":"manche","deviner":"artiste","artiste":"Depeche Mode","titre":"Enjoy the Silence","mauvaises":["New Order","The Cure","Tears for Fears"],"duree":25}"#
        );
        assert_eq!(
            serde_json::to_string(&EvaMessage::Reveler).unwrap(),
            r#"{"type":"reveler"}"#
        );
        assert_eq!(
            serde_json::to_string(&EvaMessage::Debut).unwrap(),
            r#"{"type":"debut"}"#
        );
    }

    #[test]
    fn answers_are_read_by_status() {
        assert_eq!(
            interpret(200, r#"{"ok":true,"message":"Manche 2"}"#),
            Ok("Manche 2".into())
        );
        assert_eq!(interpret(401, ""), Err(EvaError::BadKey));
        assert_eq!(
            interpret(409, r#"{"error":"Jeu non activé"}"#),
            Err(EvaError::Rejected("Jeu non activé".into()))
        );
        assert!(matches!(
            interpret(503, "<html>"),
            Err(EvaError::Unreachable(_))
        ));
        assert!(matches!(interpret(400, "{}"), Err(EvaError::Refused(_))));
    }

    #[test]
    fn titles_and_artists_are_cleaned() {
        assert_eq!(
            clean_title("Enjoy the Silence (Remastered 2011)"),
            "Enjoy the Silence"
        );
        assert_eq!(clean_title("Sonne [Official Video]"), "Sonne");
        assert_eq!(clean_title("Nemo - 2004 Remaster"), "Nemo");
        assert_eq!(
            clean_title("(Don't Fear) The Reaper"),
            "(Don't Fear) The Reaper"
        );
        assert_eq!(clean_title("Lullaby (feat. X) [HD]"), "Lullaby");
        assert_eq!(
            clean_title("Video Killed the Radio Star"),
            "Video Killed the Radio Star"
        );
        assert_eq!(main_artist("Ghost feat. Patrick Wilson"), "Ghost");
        assert_eq!(main_artist("Simon & Garfunkel"), "Simon & Garfunkel");
        assert_eq!(fold("Beyoncé  "), fold("BEYONCE"));
    }

    #[test]
    fn wrong_answers_prefer_genre_then_era_and_skip_duplicates() {
        let target = c("Depeche Mode", "Enjoy the Silence", "Synthpop", 1990);
        let pool = vec![
            c("Depeche Mode", "Personal Jesus", "Synthpop", 1989),
            c("DEPECHE MODE feat. X", "Policy of Truth", "Synthpop", 1990),
            c("New Order", "Blue Monday", "Synthpop", 1983),
            c("new order", "Regret", "Synthpop", 1993),
            c("Tears for Fears", "Shout", "Synthpop", 1985),
            c("The Cure", "Lullaby", "Rock", 1989),
            c("Nirvana", "Lithium", "Grunge", 1992),
            c("Mozart", "Requiem", "Classique", 1791),
        ];
        for seed in [1, 7, 99, 12345] {
            let w = pick_wrong(Deviner::Artiste, &target, &pool, seed);
            assert_eq!(w.len(), 3, "{w:?}");
            assert!(w.contains(&"New Order".to_string()) || w.contains(&"new order".to_string()));
            assert!(w.contains(&"Tears for Fears".to_string()));
            assert!(w.iter().all(|a| fold(a) != "depeche mode"), "{w:?}");
            assert!(!w.contains(&"Mozart".to_string()), "{w:?}");
        }
        let t = pick_wrong(Deviner::Titre, &target, &pool, 3);
        assert_eq!(t.len(), 3);
        assert!(
            t.contains(&"Personal Jesus".to_string()) && t.contains(&"Policy of Truth".to_string()),
            "{t:?}"
        );
        assert!(pick_wrong(Deviner::Artiste, &target, &pool[..2], 1).is_empty());
        assert!(pick_wrong(Deviner::Artiste, &Candidate::default(), &pool, 1).is_empty());
        assert_eq!(count_wrong(Deviner::Artiste, &target, &pool, 3), 3);
        assert_eq!(count_wrong(Deviner::Artiste, &target, &pool[..3], 3), 1);
    }
}
