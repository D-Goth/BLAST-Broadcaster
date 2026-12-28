# Nomenclature de BLAST Broadcaster

Le code ne contient pas de commentaires explicatifs : chaque élément important porte un code de référence
(`// [MIX-12]` en Rust et en JavaScript, `/* [STY-03] */` en CSS, `<!-- [HTM-02] -->` en HTML).
Ce document associe chaque code à sa définition et à un extrait du code d'origine.

Fichier généré par `python3 scripts/nomenclature.py` à partir de `docs/nomenclature.toml` :
ne pas le modifier à la main.

## Règles

- Un code par unité : type, fonction, méthode métier, commande, module, section de style ou zone de page.
- Les accesseurs simples et les implémentations de traits standards (Display, Error, From, Default, Drop)
  relèvent du code de leur type.
- Un nouveau code prend le numéro suivant de son préfixe ; un code n'est jamais réattribué.
  Un élément supprimé garde sa définition dans `nomenclature.toml` avec `retire = true`.
- Les tests ne sont pas codés.
- `python3 scripts/nomenclature.py --check` vérifie que chaque code est défini, que chaque définition
  est utilisée, qu'aucun commentaire libre n'est présent et que ce document est à jour.

## Préfixes

| Préfixe | Périmètre | Codes |
|---|---|---|
| [`CORE`](#core) | Types communs du moteur audio (blast-core) | 3 |
| [`DEC`](#dec) | Décodage, tags et rééchantillonnage (blast-core) | 25 |
| [`DSP`](#dsp) | Traitement du signal : filtres, dynamique, chaîne antenne, effets de voix (blast-core) | 36 |
| [`MIX`](#mix) | Mixeur temps réel (blast-core) | 27 |
| [`ENG`](#eng) | Moteur audio et périphériques (blast-core) | 30 |
| [`CAST`](#cast) | Sorties de diffusion, encodage MP3 et fils d'envoi (blast-cast) | 20 |
| [`PROT`](#prot) | Protocoles Icecast / Shoutcast et statistiques (blast-cast) | 23 |
| [`SSH`](#ssh) | Administration d'un Icecast distant par le client OpenSSH du système | 15 |
| [`MID`](#mid) | Contrôleurs MIDI : entrée, voyants | 12 |
| [`STR`](#str) | Lecture en flux des titres longs, analyse et Opus (blast-core) | 19 |
| [`OGG`](#ogg) | Encodage Opus et Ogg Vorbis, titres dans le flux (blast-cast) | 9 |
| [`RDS`](#rds) | Codeur RDS : RadioText et nom de station par TCP ou port série, texte simple ou UECP (blast-cast) | 21 |
| [`AURA`](#aura) | Pilotage d'OBS par obs-websocket (blast-aura) | 24 |
| [`LIB`](#lib) | Bibliothèque SQLite, historique et règles de séparation (blast-library) | 92 |
| [`LIVE`](#live) | Chat en direct (blast-live, en préparation) | 30 |
| [`ICE`](#ice) | Serveur Icecast : configuration icecast.xml, statistiques, administration et processus (blast-ice) | 45 |
| [`CLI`](#cli) | Outil en ligne de commande « blast » (blast-cli) | 14 |
| [`APP`](#app) | Démarrage de l'application et commandes Tauri | 73 |
| [`CFG`](#cfg) | Réglages enregistrés (config.toml) | 50 |
| [`SEC`](#sec) | Mots de passe dans le trousseau du système | 11 |
| [`ICM`](#icm) | Gestion des serveurs Icecast côté application | 32 |
| [`JRN`](#jrn) | Journal de diagnostic (blast.log) | 8 |
| [`UPD`](#upd) | Vérification et installation des mises à jour | 11 |
| [`PL`](#pl) | Playlist côté application | 24 |
| [`HOT`](#hot) | Raccourcis clavier globaux (fonctionnent hors de la fenêtre de BLAST) | 7 |
| [`THM`](#thm) | Thèmes de couleurs | 3 |
| [`CTL`](#ctl) | Contrôleur : fil central qui relie interface, moteur, diffusion, OBS et bibliothèque | 203 |
| [`VTR`](#vtr) | Voice tracking et départ à l'heure pile (contrôleur) | 25 |
| [`AUA`](#aua) | Canal audio Aura : envoi du son antenne de BLAST vers LENS | 19 |
| [`BLT`](#blt) | Blind test : extraits masqués à l'antenne, puis réponse (contrôleur) | 29 |
| [`EVA`](#eva) | Envoi des manches du blind test à Eva (bot Discord) et choix des mauvaises réponses | 16 |
| [`VMC`](#vmc) | Entrée virtuelle « BLAST — antenne » sous Linux (PulseAudio / PipeWire) | 9 |
| [`DBS`](#dbs) | Base de données de l'application : ouverture, bascule MariaDB, type par titre (contrôleur) | 12 |
| [`SQL`](#sql) | Script SQL de création de la base MariaDB / MySQL | 3 |
| [`UI`](#ui) | Interface : modules JavaScript | 251 |
| [`STY`](#sty) | Interface : feuille de style | 39 |
| [`HTM`](#htm) | Interface : structure de la page | 82 |

## CORE

Types communs du moteur audio (blast-core)

### [CORE-01] Identifiant de platine

Désigne la platine A ou B ; donne son index, la platine opposée et le côté du crossfader qui la met à l'antenne.

`crates/blast-core/src/lib.rs` ligne 21

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeckId {
    A,
    B,
}
```

### [CORE-02] États d'une platine

Vide, chargée, en lecture, en pause ou terminée.

`crates/blast-core/src/lib.rs` ligne 70

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeckState {
    Empty,
    Loaded,
    Playing,
    Paused,
    Finished,
}
```

### [CORE-03] Fondu à puissance constante

Calcule les gains des platines A et B selon la position du crossfader (loi cosinus / sinus) pour garder un volume perçu stable pendant le fondu.

`crates/blast-core/src/lib.rs` ligne 80

```rust
pub fn crossfade_gains(position: f32) -> (f32, f32) {
    let p = position.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    (p.cos(), p.sin())
}
```


## DEC

Décodage, tags et rééchantillonnage (blast-core)

### [DEC-01] Titre décodé

Titre prêt à jouer : échantillons stéréo f32 en mémoire, ou lecture en flux pour un titre long, à la fréquence du moteur, avec titre, artiste, format, pochette et fin audible.

`crates/blast-core/src/decode.rs` ligne 16

```rust
#[derive(Debug, Clone)]
pub struct Track {
    pub source: PathBuf,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub source_rate: u32,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub format: Option<AudioFormat>,
    pub cover: Option<Arc<Cover>>,
    pub cue_out: Option<usize>,
    pub stream: Option<Arc<crate::stream::StreamOwner>>,
…
```

### [DEC-02] Erreurs de décodage

Fichier illisible, format non pris en charge, absence de piste audio ou erreur du décodeur.

`crates/blast-core/src/decode.rs` ligne 136

```rust
#[derive(Debug)]
pub enum DecodeError {
    Io(std::io::Error),
    Format(String),
    NoAudioTrack,
    UnknownSampleRate,
    Resample(String),
}
```

### [DEC-03] Année des tags

Extrait une année sur quatre chiffres d'un champ de date libre.

`crates/blast-core/src/decode.rs` ligne 187

```rust
fn parse_year(v: &str) -> Option<i32> {
    let digits: String = v.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
    if digits.len() == 4 {
        digits.parse().ok()
    } else {
        None
    }
}
```

### [DEC-04] Lecture des tags

Récupère titre, artiste, album, genre et année dans les métadonnées lues par Symphonia.

`crates/blast-core/src/decode.rs` ligne 208

```rust
fn read_tags(rev: &MetadataRevision, t: &mut Tags) {
    for tag in rev.tags() {
        let v = tag.value.to_string();
        let v = v.trim();
        if v.is_empty() {
            continue;
        }
        match tag.std_key {
            Some(StandardTagKey::TrackTitle) if t.title.is_none() => t.title = Some(v.to_string()),
            Some(StandardTagKey::Artist) if t.artist.is_none() => t.artist = Some(v.to_string()),
            Some(StandardTagKey::AlbumArtist) if t.artist.is_none() => {
                t.artist = Some(v.to_string())
…
```

### [DEC-05] Extensions audio reconnues

Extensions acceptées dans la playlist, sur les platines et sur les pads (Opus compris).

`crates/blast-core/src/decode.rs` ligne 313

```rust
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "mp2", "m4a", "mp4", "aac", "alac", "flac", "ogg", "oga", "opus", "wav", "aif", "aiff",
    "aifc", "caf", "mka", "mkv", "webm",
];
```

### [DEC-06] Filtre des fichiers audio

Indique si un chemin porte une extension audio reconnue.

`crates/blast-core/src/decode.rs` ligne 319

```rust
pub fn is_audio_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}
```

### [DEC-07] Fiche d'un titre

Métadonnées et durée lues sans décoder l'audio, pour la playlist et la bibliothèque.

`crates/blast-core/src/decode.rs` ligne 327

```rust
#[derive(Debug, Clone)]
pub struct TrackInfo {
    pub path: PathBuf,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i32>,
    pub bpm: Option<f32>,
    pub duration_secs: Option<f64>,
    pub sample_rate: Option<u32>,
}
```

### [DEC-08] Ouverture d'un fichier audio

Sonde le conteneur et retient la première piste audio décodable.

`crates/blast-core/src/decode.rs` ligne 352

```rust
fn open(path: &Path) -> Result<symphonia::core::probe::ProbeResult, DecodeError> {
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    Ok(symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
…
```

### [DEC-09] Rassemblement des tags

Fusionne les tags du conteneur et ceux du flux, ces derniers étant prioritaires.

`crates/blast-core/src/decode.rs` ligne 368

```rust
fn collect_tags(probed: &mut symphonia::core::probe::ProbeResult) -> Tags {
    let mut t = Tags::default();
    if let Some(meta) = probed.metadata.get() {
        if let Some(rev) = meta.current() {
            read_tags(rev, &mut t);
        }
    }
    if let Some(rev) = probed.format.metadata().current() {
        read_tags(rev, &mut t);
    }
    t
}
```

### [DEC-10] Sonde rapide

Lit les tags et la durée d'un fichier sans le décoder entièrement (Opus compris).

`crates/blast-core/src/decode.rs` ligne 382

```rust
pub fn probe_file(path: &Path) -> Result<TrackInfo, DecodeError> {
    let mut probed = open(path)?;
    let tags = collect_tags(&mut probed);
    let track = probed
        .format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or(DecodeError::NoAudioTrack)?;
    let params = &track.codec_params;
    if params.codec != symphonia::core::codecs::CODEC_TYPE_OPUS {
        symphonia::default::get_codecs().make(params, &DecoderOptions::default())?;
…
```

### [DEC-11] Décodage complet

Décode un fichier entier en stéréo f32 (Opus par libopus) puis le rééchantillonne à la fréquence du moteur.

`crates/blast-core/src/decode.rs` ligne 413

```rust
pub fn decode_file(path: &Path, target_rate: u32) -> Result<Track, DecodeError> {
    let mut probed = open(path)?;
    let Tags {
        title,
        artist,
        cover,
        ..
    } = collect_tags(&mut probed);
    let mut format = probed.format;

    let track = format
        .tracks()
…
```

### [DEC-12] Rééchantillonnage

Convertit un signal stéréo entrelacé vers une autre fréquence avec un filtre sinc (rubato), par blocs.

`crates/blast-core/src/resample.rs` ligne 7

```rust
pub fn resample_stereo(interleaved: &[f32], from: u32, to: u32) -> Result<Vec<f32>, String> {
    if from == to || interleaved.is_empty() {
        return Ok(interleaved.to_vec());
    }
    let frames = interleaved.len() / 2;
    let ratio = to as f64 / from as f64;
    let expected = (frames as f64 * ratio).round() as usize;

    let mut left = Vec::with_capacity(frames);
    let mut right = Vec::with_capacity(frames);
    for f in 0..frames {
        left.push(interleaved[2 * f]);
…
```

### [DEC-13] BPM des tags

Lit un tempo entre 20 et 400 BPM dans le champ BPM des tags.

`crates/blast-core/src/decode.rs` ligne 197

```rust
fn parse_bpm(v: &str) -> Option<f32> {
    let n: f32 = v
        .split_whitespace()
        .next()?
        .replace(',', ".")
        .parse()
        .ok()?;
    (20.0..=400.0).contains(&n).then_some(n)
}
```

### [DEC-14] Format audio d'un titre

Codec, fréquence d'origine, nombre de canaux, résolution (formats sans perte) et débit moyen calculé depuis la taille du fichier, pochette intégrée déduite.

`crates/blast-core/src/decode.rs` ligne 52

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct AudioFormat {
    pub codec: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits: Option<u32>,
    pub kbps: Option<u32>,
}
```

### [DEC-15] Pochette

Image (type MIME + octets) intégrée au fichier ou trouvée dans son dossier.

`crates/blast-core/src/decode.rs` ligne 62

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Cover {
    pub mime: String,
    pub data: Vec<u8>,
}
```

### [DEC-16] Limites de pochette

Taille maximale acceptée (8 Mo) et noms de fichiers reconnus comme pochette de dossier, par ordre de préférence.

`crates/blast-core/src/decode.rs` ligne 247

```rust
const COVER_MAX_BYTES: usize = 8 * 1024 * 1024;
```

### [DEC-17] Pochette de dossier

Cherche cover/folder/front/album/albumart en .jpg, .jpeg, .png ou .webp à côté du titre, sans tenir compte de la casse.

`crates/blast-core/src/decode.rs` ligne 251

```rust
pub fn folder_cover(path: &Path) -> Option<Cover> {
    let dir = path.parent()?;
    let mut best: Option<(usize, PathBuf)> = None;
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        let (Some(stem), Some(ext)) = (
            p.file_stem().and_then(|s| s.to_str()),
            p.extension().and_then(|e| e.to_str()),
        ) else {
            continue;
        };
        if !matches!(
…
```

### [DEC-18] Nom du codec

Nom court lisible du codec (MP3, FLAC, AAC, Vorbis, Opus ; PCM pour tous les WAV/AIFF non compressés).

`crates/blast-core/src/decode.rs` ligne 293

```rust
fn codec_label(params: &symphonia::core::codecs::CodecParameters) -> String {
    if params.codec == symphonia::core::codecs::CODEC_TYPE_OPUS {
        return "Opus".into();
    }
    let name = symphonia::default::get_codecs()
        .get_codec(params.codec)
        .map(|d| d.short_name)
        .unwrap_or("?");
    if name.starts_with("pcm") {
        "PCM".into()
    } else {
        match name {
…
```

### [DEC-19] Image d'un titre

Image stéréo à une position, lue en mémoire ou dans le flux ; silence si elle n'est pas encore décodée.

`crates/blast-core/src/decode.rs` ligne 77

```rust
#[inline]
pub fn frame(&self, pos: usize) -> (f32, f32) {
    match &self.stream {
        Some(s) => s.pcm.frame(pos).unwrap_or((0.0, 0.0)),
        None => match self.samples.get(2 * pos..2 * pos + 2) {
            Some(f) => (f[0], f[1]),
            None => (0.0, 0.0),
        },
    }
}
```

### [DEC-20] Fin audible

Dernière image au-dessus de −50 dBFS, ou la fin du fichier tant qu'elle n'est pas connue.

`crates/blast-core/src/decode.rs` ligne 89

```rust
pub fn audible_end(&self) -> usize {
    let end = match &self.stream {
        Some(s) => s.pcm.audible_end(),
        None => self.cue_out,
    };
    end.filter(|&e| e > 0)
        .unwrap_or_else(|| self.frames())
        .min(self.frames())
}
```

### [DEC-21] Finition d'un titre décodé

Rééchantillonne, cherche la pochette du dossier si besoin et mesure la fin audible.

`crates/blast-core/src/decode.rs` ligne 555

```rust
#[allow(clippy::too_many_arguments)]
fn finish_track(
    path: &Path,
    samples: Vec<f32>,
    source_rate: u32,
    target_rate: u32,
    format_info: AudioFormat,
    title: Option<String>,
    artist: Option<String>,
    cover: Option<Cover>,
) -> Result<Track, DecodeError> {
    let cover = cover.or_else(|| folder_cover(path)).map(Arc::new);
…
```

### [DEC-22] Chargement d'un titre

Titre de 10 minutes ou plus : lecture en flux (tags, format, pochette lus tout de suite) ; sinon décodage complet en mémoire, égalisé au niveau visé.

`crates/blast-core/src/decode.rs` ligne 591

```rust
pub fn load_track(
    path: &Path,
    target_rate: u32,
    normalize: Option<f32>,
) -> Result<Track, DecodeError> {
    let long =
        crate::stream::estimate_secs(path).is_some_and(|s| s >= crate::stream::STREAM_MIN_SECS);
    if !long {
        let mut t = decode_file(path, target_rate)?;
        if let Some(target) = normalize {
            crate::dsp::normalize_track(&mut t.samples, target_rate as f32, target);
        }
…
```

### [DEC-23] Résolution de l'onde

Nombre de colonnes de crêtes calculées pour l'onde affichée sur les platines (800).

`crates/blast-core/src/decode.rs` ligne 32

```rust
pub const WAVE_BINS: usize = 800;
```

### [DEC-24] Crêtes de l'onde

Découpe le PCM stéréo en colonnes et garde la crête de chaque colonne sur 0..255 ; utilisé pour les titres décodés entièrement.

`crates/blast-core/src/decode.rs` ligne 35

```rust
pub fn peaks(samples: &[f32], bins: usize) -> Vec<u8> {
    let frames = samples.len() / 2;
    if frames == 0 || bins == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; bins];
    for (i, f) in samples.chunks_exact(2).enumerate() {
        let b = i * bins / frames;
        let v = (f[0].abs().max(f[1].abs()).min(1.0) * 255.0) as u8;
        if v > out[b] {
            out[b] = v;
        }
…
```

### [DEC-25] Onde d'un titre

Rend les crêtes du titre : calculées au décodage, ou par le fil d'analyse pour un titre lu en flux (vide tant que l'analyse n'est pas finie).

`crates/blast-core/src/decode.rs` ligne 111

```rust
pub fn waveform(&self) -> Option<Vec<u8>> {
    match &self.stream {
        Some(s) => s.pcm.peaks(),
        None => (!self.peaks.is_empty()).then(|| self.peaks.clone()),
    }
}
```


## DSP

Traitement du signal : filtres, dynamique, chaîne antenne, effets de voix (blast-core)

### [DSP-01] Filtre biquad

Cellule IIR du second ordre (forme directe transposée II) utilisée par tous les égaliseurs et filtres.

`crates/blast-core/src/dsp.rs` ligne 3

```rust
#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}
```

### [DSP-02] Formules des filtres

Coefficients RBJ : passe-haut, passe-bas, cloche, plateaux grave et aigu ; réaccord sans perte d'état et traitement échantillon par échantillon.

`crates/blast-core/src/dsp.rs` ligne 21

```rust
impl Biquad {
    pub fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }
…
```

### [DSP-03] Conversion dB vers gain

Convertit des décibels en facteur linéaire.

`crates/blast-core/src/dsp.rs` ligne 148

```rust
pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}
```

### [DSP-04] Conversion gain vers dB

Convertit un facteur linéaire en décibels, avec un plancher à -120 dB.

`crates/blast-core/src/dsp.rs` ligne 153

```rust
pub fn gain_to_db(g: f32) -> f32 {
    20.0 * g.max(1e-9).log10()
}
```

### [DSP-05] Coefficient de lissage

Coefficient d'un filtre à un pôle pour un temps d'attaque ou de relâchement donné en millisecondes.

`crates/blast-core/src/dsp.rs` ligne 158

```rust
fn coef(ms: f32, rate: f32) -> f32 {
    if ms <= 0.0 {
        0.0
    } else {
        (-1.0 / (ms * 0.001 * rate)).exp()
    }
}
```

### [DSP-06] Réglages du compresseur

Seuil, taux, largeur du genou, attaque, relâchement et gain de compensation.

`crates/blast-core/src/dsp.rs` ligne 167

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompParams {
    pub threshold_db: f32,
    pub ratio: f32,
    pub knee_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
}
```

### [DSP-07] Compresseur

Compresseur à genou doux sur crête lissée ; renvoie le gain à appliquer et la réduction en cours.

`crates/blast-core/src/dsp.rs` ligne 178

```rust
#[derive(Debug, Clone, Copy)]
pub struct Compressor {
    p: CompParams,
    att: f32,
    rel: f32,
    gr_db: f32,
}
```

### [DSP-08] Réglages de l'AGC

Niveau cible, gain maximal, vitesses de montée et de descente, seuil de silence.

`crates/blast-core/src/dsp.rs` ligne 233

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgcParams {
    pub target_db: f32,
    pub max_gain_db: f32,
    pub min_gain_db: f32,
    pub gate_db: f32,
}
```

### [DSP-09] Contrôle automatique de gain

Rapproche lentement le niveau moyen de la cible ; le gain est figé sous le seuil de silence.

`crates/blast-core/src/dsp.rs` ligne 242

```rust
#[derive(Debug, Clone, Copy)]
pub struct Agc {
    p: AgcParams,
    ms_coef: f32,
    ms: f32,
    gain_db: f32,
    up: f32,
    down: f32,
}
```

### [DSP-10] Anticipation du limiteur

Le limiteur voit le signal 3 ms à l'avance.

`crates/blast-core/src/dsp.rs` ligne 284

```rust
pub const LIMITER_LOOKAHEAD_MS: f32 = 3.0;
```

### [DSP-11] Limiteur à anticipation

Retarde le signal de 3 ms pour baisser le gain avant la crête : aucun échantillon ne dépasse le plafond.

`crates/blast-core/src/dsp.rs` ligne 287

```rust
pub struct Limiter {
    ceiling: f32,
    len: usize,
    air: Vec<[f32; 2]>,
    local: Vec<[f32; 2]>,
    targets: Vec<f32>,
    pos: usize,
    g: f32,
    att: f32,
    rel: f32,
}
```

### [DSP-12] Réglages du traitement antenne

AGC, compresseur large bande, compresseur trois bandes facultatif, plafond et relâchement du limiteur.

`crates/blast-core/src/dsp.rs` ligne 365

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasterParams {
    pub agc: Option<AgcParams>,
    pub comp: Option<CompParams>,
    pub multiband: Option<[CompParams; 3]>,
    pub ceiling_db: f32,
    pub release_ms: f32,
}
```

### [DSP-13] Liste des préréglages antenne

Identifiants et libellés : aucun, doux, radio FM, puissant, radio FM multibande, puissant multibande.

`crates/blast-core/src/dsp.rs` ligne 375

```rust
pub const MASTER_PRESETS: &[(&str, &str)] = &[
    ("aucun", "Aucun traitement"),
    ("doux", "Doux"),
    ("radio_fm", "Radio FM"),
    ("puissant", "Puissant"),
    ("fm_multibande", "Radio FM multibande"),
    ("puissant_multibande", "Puissant multibande"),
];
```

### [DSP-14] Préréglages antenne

Construit les réglages de la chaîne antenne à partir d'un identifiant.

`crates/blast-core/src/dsp.rs` ligne 403

```rust
pub fn master_preset(id: &str) -> MasterParams {
    match id {
        "fm_multibande" => MasterParams {
            agc: Some(AgcParams {
                target_db: -17.0,
                max_gain_db: 9.0,
                min_gain_db: -9.0,
                gate_db: -50.0,
            }),
            comp: None,
            multiband: Some([
                band(-24.0, 3.0, 30.0, 300.0, 3.0),
…
```

### [DSP-15] Chaîne de traitement antenne

AGC, compresseur large bande ou trois bandes, puis limiteur sur le mélange stéréo, avec la réduction mesurée pour le vumètre RÉD.

`crates/blast-core/src/dsp.rs` ligne 702

```rust
pub struct MasterChain {
    rate: f32,
    params: MasterParams,
    agc: Agc,
    comp: Compressor,
    multiband: Multiband,
    limiter: Limiter,
    max_reduction: f32,
}
```

### [DSP-16] Réglages des effets de voix

Porte de bruit, filtres, saturation, compresseur, de-esser, souffle, craquements et réverbération.

`crates/blast-core/src/dsp.rs` ligne 791

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceParams {
    pub gate_db: Option<f32>,
    pub hp_hz: f32,
    pub lp_hz: f32,
    pub low: (f32, f32),
    pub presence: (f32, f32, f32),
    pub high: (f32, f32),
    pub drive: f32,
    pub tube: bool,
    pub comp: Option<CompParams>,
    pub deess_db: Option<f32>,
…
```

### [DSP-17] Liste des préréglages voix

Identifiants et libellés des effets de voix proposés dans Voice FX.

`crates/blast-core/src/dsp.rs` ligne 842

```rust
pub const VOICE_PRESETS: &[(&str, &str)] = &[
    ("aucun", "Aucun effet"),
    ("naturel", "Naturel"),
    ("podcast", "Podcast chaleureux"),
    ("radio_fm", "Voix radio FM"),
    ("asmr", "ASMR"),
    ("tsf_1930", "Radio TSF 1930"),
    ("telephone", "Téléphone"),
    ("megaphone", "Mégaphone"),
    ("cathedrale", "Cathédrale"),
];
```

### [DSP-18] Raccourci de compresseur

Construit des réglages de compresseur pour les préréglages de voix.

`crates/blast-core/src/dsp.rs` ligne 855

```rust
fn comp(
    threshold_db: f32,
    ratio: f32,
    attack_ms: f32,
    release_ms: f32,
    makeup_db: f32,
) -> Option<CompParams> {
    Some(CompParams {
        threshold_db,
        ratio,
        knee_db: 6.0,
        attack_ms,
…
```

### [DSP-19] Préréglages voix

Naturel, podcast, radio FM, ASMR, TSF 1930, téléphone, mégaphone et cathédrale.

`crates/blast-core/src/dsp.rs` ligne 873

```rust
pub fn voice_preset(id: &str) -> VoiceParams {
    let d = VoiceParams::default();
    match id {
        "naturel" => VoiceParams {
            gate_db: Some(-55.0),
            comp: comp(-22.0, 2.0, 8.0, 150.0, 2.0),
            deess_db: Some(-30.0),
            ..d
        },
        "podcast" => VoiceParams {
            gate_db: Some(-52.0),
            hp_hz: 80.0,
…
```

### [DSP-20] Boîte d'effets de voix

Traite le micro : porte, filtres, saturation tanh ou lampe, compression, de-esser large bande, souffle et craquements simulés, réverbération.

`crates/blast-core/src/dsp.rs` ligne 1104

```rust
pub struct VoiceFx {
    rate: f32,
    p: VoiceParams,
    hp1: Biquad,
    hp2: Biquad,
    lp1: Biquad,
    lp2: Biquad,
    low: Biquad,
    presence: Biquad,
    high: Biquad,
    deess_band: Biquad,
    deess_env: f32,
…
```

### [DSP-21] Porte coupée

Seuil sous lequel la porte de la voix est considérée comme désactivée (−79,5 dB).

`crates/blast-core/src/dsp.rs` ligne 964

```rust
pub const GATE_OFF_DB: f32 = -79.5;
```

### [DSP-22] Dynamique de voix réglée à la main

Remplace la porte et le compresseur d'un preset de voix par un seuil de porte et une dose de compression de 0 à 100 %.

`crates/blast-core/src/dsp.rs` ligne 967

```rust
pub fn voice_dynamics(p: &mut VoiceParams, gate_db: f32, comp_amount: f32) {
    p.gate_db = (gate_db > GATE_OFF_DB).then_some(gate_db.clamp(-80.0, -10.0));
    let a = comp_amount.clamp(0.0, 100.0) / 100.0;
    p.comp = if a > 0.0 {
        comp(-12.0 - 24.0 * a, 1.5 + 4.5 * a, 5.0, 120.0, 8.0 * a)
    } else {
        None
    };
}
```

### [DSP-23] Réglage d'une bande

Construit les réglages de compresseur d'une bande du traitement multibande.

`crates/blast-core/src/dsp.rs` ligne 385

```rust
fn band(
    threshold_db: f32,
    ratio: f32,
    attack_ms: f32,
    release_ms: f32,
    makeup_db: f32,
) -> CompParams {
    CompParams {
        threshold_db,
        ratio,
        knee_db: 6.0,
        attack_ms,
…
```

### [DSP-24] Fréquences de coupure

Séparation des trois bandes du traitement multibande : 200 Hz et 3 kHz.

`crates/blast-core/src/dsp.rs` ligne 500

```rust
pub const CROSSOVER_HZ: (f32, f32) = (200.0, 3000.0);
```

### [DSP-25] Filtre Linkwitz-Riley 4

Deux biquads Butterworth en série, pente de 24 dB par octave.

`crates/blast-core/src/dsp.rs` ligne 503

```rust
#[derive(Clone, Copy)]
struct Lr4 {
    a: Biquad,
    b: Biquad,
}
```

### [DSP-26] Séparateur trois bandes

Découpe un signal en graves, médiums et aigus ; les graves passent par un passe-tout pour rester en phase, la somme des bandes reste plate.

`crates/blast-core/src/dsp.rs` ligne 521

```rust
#[derive(Clone, Copy)]
struct Split3 {
    lp1: Lr4,
    hp1: Lr4,
    lp2: Lr4,
    hp2: Lr4,
    ap_lp: Lr4,
    ap_hp: Lr4,
}
```

### [DSP-27] Compresseur trois bandes

Un compresseur par bande, piloté par l'antenne et appliqué pareil à l'antenne et à la sortie locale, avec la plus forte réduction mesurée.

`crates/blast-core/src/dsp.rs` ligne 555

```rust
pub struct Multiband {
    split: [Split3; 4],
    comps: [Compressor; 3],
    max_reduction: f32,
}
```

### [DSP-28] Volume perçu intégré

Mesure EBU R128 / BS.1770 d'un titre stéréo : pondération K, blocs de 400 ms recouvrants, portes absolue (−70 LUFS) et relative (−10 LU).

`crates/blast-core/src/dsp.rs` ligne 671

```rust
pub fn integrated_lufs(samples: &[f32], rate: f32) -> Option<f32> {
    let mut m = LoudnessMeter::new(rate);
    m.push(samples);
    m.lufs()
}
```

### [DSP-29] Correction maximale

Correction de volume plafonnée à ±12 dB.

`crates/blast-core/src/dsp.rs` ligne 686

```rust
pub const NORMALIZE_MAX_DB: f32 = 12.0;
```

### [DSP-30] Égalisation d'un titre

Applique au titre décodé le gain qui l'amène au niveau visé, sans dépasser ±12 dB ni faire passer la crête au-dessus de 0 dBFS.

`crates/blast-core/src/dsp.rs` ligne 689

```rust
pub fn normalize_track(samples: &mut [f32], rate: f32, target_lufs: f32) -> Option<f32> {
    let measured = integrated_lufs(samples, rate)?;
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let db = normalization_db(measured, peak, target_lufs);
    if db.abs() < 0.1 {
        return Some(0.0);
    }
    let g = db_to_gain(db);
    samples.iter_mut().for_each(|s| *s *= g);
    Some(db)
}
```

### [DSP-31] Réglages de réverbération

Durée (réinjection), amortissement des aigus, part d'effet et de son direct, pré-délai, coupe-bas de l'effet.

`crates/blast-core/src/dsp.rs` ligne 810

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReverbParams {
    pub decay: f32,
    pub damp: f32,
    pub wet: f32,
    pub dry: f32,
    pub predelay_ms: f32,
    pub tone_hz: f32,
}
```

### [DSP-32] Accord de la réverbération

Longueurs des 8 filtres en peigne et des 4 passe-tout (accord Freeverb à 44,1 kHz, mis à l'échelle), pré-délai de 120 ms au plus.

`crates/blast-core/src/dsp.rs` ligne 978

```rust
const COMB_TUNING: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
```

### [DSP-33] Ligne à retard

Tampon circulaire alloué une fois à la création, jamais dans le fil audio.

`crates/blast-core/src/dsp.rs` ligne 983

```rust
struct Line {
    buf: Vec<f32>,
    pos: usize,
}
```

### [DSP-34] Réverbération

Réverbération de Schroeder (Freeverb) en mono : pré-délai, coupe-bas, 8 peignes amortis en parallèle puis 4 passe-tout en série ; repart d'un tampon vide quand on la rallume.

`crates/blast-core/src/dsp.rs` ligne 1013

```rust
pub struct Reverb {
    combs: Vec<(Line, f32)>,
    allpasses: Vec<Line>,
    predelay: Line,
    predelay_len: usize,
    tone: Biquad,
    p: ReverbParams,
    rate: f32,
}
```

### [DSP-35] Mesure du volume perçu

Mesure EBU R128 alimentée par blocs successifs, sans garder le titre en mémoire, avec la crête.

`crates/blast-core/src/dsp.rs` ligne 602

```rust
pub struct LoudnessMeter {
    k: [[Biquad; 2]; 2],
    block: usize,
    hop: usize,
    n: usize,
    acc: f64,
    energy: Vec<f64>,
    peak: f32,
}
```

### [DSP-36] Correction d'égalisation

Écart au niveau visé, borné à ±12 dB et limité par la marge de crête.

`crates/blast-core/src/dsp.rs` ligne 678

```rust
pub fn normalization_db(measured: f32, peak: f32, target_lufs: f32) -> f32 {
    let headroom = if peak > 0.0 { -gain_to_db(peak) } else { 0.0 };
    (target_lufs - measured)
        .clamp(-NORMALIZE_MAX_DB, NORMALIZE_MAX_DB)
        .min(headroom.max(0.0))
}
```


## MIX

Mixeur temps réel (blast-core)

### [MIX-01] Polyphonie Sound FX

Nombre maximal de sons de pads joués en même temps (16).

`crates/blast-core/src/mixer.rs` ligne 6

```rust
pub const MAX_VOICES: usize = 16;
```

### [MIX-02] Retard micro maximal

Au-delà de 80 ms de son micro en attente, le surplus est jeté pour garder une latence faible.

`crates/blast-core/src/mixer.rs` ligne 12

```rust
const MIC_MAX_BACKLOG_MS: usize = 80;
```

### [MIX-03] Réglages du micro

Gain, égaliseur trois bandes et passe-haut.

`crates/blast-core/src/mixer.rs` ligne 15

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicParams {
    pub gain_db: f32,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
    pub highpass: bool,
}
```

### [MIX-04] Commandes du mixeur

Messages envoyés au fil audio : platines, crossfader, auto-mix, pads, micro, ducking et traitements.

`crates/blast-core/src/mixer.rs` ligne 37

```rust
#[derive(Debug, Clone)]
pub enum Command {
    Load(DeckId, Arc<Track>),
    Eject(DeckId),
    Play(DeckId),
    Pause(DeckId),
    Stop(DeckId),
    Seek(DeckId, usize),
    SetDeckGain(DeckId, f32),
    SetDeckRate(DeckId, f64),
    SetCue(DeckId, bool),
    SetCrossfader(f32),
…
```

### [MIX-05] État publié d'une platine

État, position et durée en trames, renvoyés à chaque tick.

`crates/blast-core/src/mixer.rs` ligne 85

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeckStatus {
    pub state: DeckState,
    pub position: usize,
    pub frames: usize,
}
```

### [MIX-06] Événements du mixeur

Fin de titre, transition automatique, fin de fondu, fin d'un son de pad et tick de mesure (niveaux de sortie et de chaque platine après son volume, micro, ducking, réduction).

`crates/blast-core/src/mixer.rs` ligne 93

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Ended(DeckId),
    AutoTransition {
        from: DeckId,
        to: DeckId,
    },
    CrossfadeDone {
        to: f32,
    },
    SfxEnded(u16),
    Tick {
…
```

### [MIX-07] Voix Sound FX

Son de pad en cours de lecture, sa position et s'il boucle.

`crates/blast-core/src/mixer.rs` ligne 118

```rust
struct Voice {
    pad: u16,
    track: Arc<Track>,
    pos: usize,
    looped: bool,
}
```

### [MIX-08] Chaîne micro

File d'entrée, filtres, gain et effets du micro avant le mélange.

`crates/blast-core/src/mixer.rs` ligne 126

```rust
struct MicChain {
    hp: Biquad,
    low: Biquad,
    mid: Biquad,
    high: Biquad,
}
```

### [MIX-09] Emplacement de platine

Titre chargé, position, état et gain d'une platine dans le fil audio.

`crates/blast-core/src/mixer.rs` ligne 134

```rust
#[derive(Debug, Default)]
struct Slot {
    track: Option<Arc<Track>>,
    pos: usize,
    playing: bool,
    gain: f32,
    rate: f64,
    frac: f64,
    cue: bool,
}
```

### [MIX-10] Fondu en cours

Positions de départ et d'arrivée du crossfader et durée du fondu.

`crates/blast-core/src/mixer.rs` ligne 185

```rust
#[derive(Debug, Clone, Copy)]
struct Fade {
    from: f32,
    to: f32,
    total: usize,
    done: usize,
    outgoing: Option<usize>,
}
```

### [MIX-11] Mixeur temps réel

Mélange les deux platines, les sons de pads et le micro, sans aucune allocation dans le fil audio.

`crates/blast-core/src/mixer.rs` ligne 195

```rust
pub struct Mixer {
    sample_rate: u32,
    decks: [Slot; 2],
    crossfader: f32,
    fade: Option<Fade>,
    master: f32,
    automix: bool,
    automix_frames: usize,
    tick_every: usize,
    tick_count: usize,
    peak: [f32; 2],
    deck_peak: [[f32; 2]; 2],
…
```

### [MIX-12] Application des commandes

Exécute une commande de l'interface ; les titres remplacés partent dans une corbeille vidée hors du fil audio.

`crates/blast-core/src/mixer.rs` ligne 349

```rust
pub fn apply(&mut self, cmd: Command) -> Option<Arc<Track>> {
    match cmd {
        Command::Load(id, track) => {
            let slot = &mut self.decks[id.index()];
            slot.pos = 0;
            slot.frac = 0.0;
            slot.playing = false;
            return slot.track.replace(track);
        }
        Command::Eject(id) => {
            let slot = &mut self.decks[id.index()];
            slot.pos = 0;
…
```

### [MIX-13] Rendu simple

Produit un bloc de mélange sans séparer antenne et écoute locale.

`crates/blast-core/src/mixer.rs` ligne 641

```rust
pub fn render<F: FnMut(Event)>(&mut self, out: &mut [f32], emit: F) {
    self.render_split(None, out, emit);
}
```

### [MIX-14] Rendu antenne et écoute locale

Produit le mélange antenne (avec micro) et le mélange local (micro seulement si le retour est activé), applique ducking, auto-mix et traitement antenne.

`crates/blast-core/src/mixer.rs` ligne 646

```rust
pub fn render_split<F: FnMut(Event)>(
    &mut self,
    mut local: Option<&mut [f32]>,
    out: &mut [f32],
    mut emit: F,
) {
    let frames = out.len() / 2;
    if let Some(mic) = self.mic.as_mut() {
        let max = self.sample_rate as usize * MIC_MAX_BACKLOG_MS / 1000 + frames;
        let backlog = mic.slots();
        if backlog > max {
            if let Ok(chunk) = mic.read_chunk(backlog - max / 2) {
…
```

### [MIX-15] Traitement du micro

Lit le micro dans sa file, limite le retard, filtre et applique les effets de voix.

`crates/blast-core/src/mixer.rs` ligne 782

```rust
impl MicChain {
    fn build(p: &MicParams, rate: f32) -> Self {
        Self {
            hp: Biquad::highpass(90.0, 0.707, rate),
            low: Biquad::low_shelf(150.0, p.low_db, rate),
            mid: Biquad::peaking(1500.0, 0.8, p.mid_db, rate),
            high: Biquad::high_shelf(6000.0, p.high_db, rate),
        }
    }
}
```

### [MIX-16] Voix des jingles

Les voix numérotées à partir de 1000 sont des jingles : volume propre, arrêt séparé des pads.

`crates/blast-core/src/mixer.rs` ligne 8

```rust
pub const CART_BASE: u16 = 1000;
```

### [MIX-17] Pas du ducking

Variation de gain par échantillon pour que la musique parcoure toute la profondeur du ducking dans le temps réglé (descente ou remontée).

`crates/blast-core/src/mixer.rs` ligne 794

```rust
fn duck_step(depth: f32, secs: f32, sample_rate: u32) -> f32 {
    depth / (sample_rate as f32 * secs.max(0.005))
}
```

### [MIX-18] Plage de vitesse d'une platine

Vitesse de lecture acceptée par le mixeur, de ×0,5 à ×2 ; une valeur invalide revient à ×1.

`crates/blast-core/src/mixer.rs` ligne 146

```rust
pub const DECK_RATE_RANGE: (f64, f64) = (0.5, 2.0);
```

### [MIX-19] Temps restant à la vitesse courante

Frames de sortie restantes, vitesse comprise ; sert au déclenchement de l'auto-mix.

`crates/blast-core/src/mixer.rs` ligne 158

```rust
fn remaining_out(&self) -> usize {
    (self.remaining() as f64 / self.rate) as usize
}
```

### [MIX-20] Lecture à vitesse variable

Interpolation linéaire entre deux images lues sur le titre (en mémoire ou en flux) et avance fractionnaire de la tête de lecture.

`crates/blast-core/src/mixer.rs` ligne 571

```rust
let n = (slot.pos + 1).min(frames - 1);
```

### [MIX-21] Sortie de pré-écoute dédiée

Branche la file vers la 2e sortie audio : la pré-écoute n'est plus mélangée à la sortie locale.

`crates/blast-core/src/mixer.rs` ligne 293

```rust
pub fn attach_cue(&mut self, producer: rtrb::Producer<f32>) {
    self.cue_out = Some(producer);
}
```

### [MIX-22] Pré-écoute (CUE)

Somme des platines en CUE, après leur volume et avant le crossfader. Avec une sortie dédiée : CUE, ou le programme si aucun CUE. Sans : sortie locale en antenne à gauche et CUE à droite. Le flux diffusé n'est jamais touché.

`crates/blast-core/src/mixer.rs` ligne 727

```rust
let cue = self
    .decks
    .iter()
    .zip([(la, ra), (lb, rb)])
    .filter(|(d, _)| d.cue && d.track.is_some())
    .fold(None, |acc: Option<[f32; 2]>, (_, (l, r))| {
        let [al, ar] = acc.unwrap_or_default();
        Some([al + l, ar + r])
    })
```

### [MIX-30] Sorties du son antenne

Reçoivent une copie du son antenne traité (après le limiteur, micro compris, sans pré-écoute ni retour) : émetteur, OBS / LENS ; file pleine : le surplus est jeté sans bloquer le fil audio.

`crates/blast-core/src/mixer.rs` ligne 298

```rust
pub fn attach_air_tap(&mut self, producer: rtrb::Producer<f32>) {
    self.air_taps.push(producer);
}
```

### [MIX-31] Reste audible

Images restantes jusqu'à la fin audible, à la vitesse de la platine : l'auto-mix y cale son fondu pour ne pas enchaîner sur un blanc.

`crates/blast-core/src/mixer.rs` ligne 163

```rust
fn audible_remaining_out(&self) -> usize {
    let end = self.track.as_ref().map_or(0, |t| t.audible_end());
    (end.saturating_sub(self.pos) as f64 / self.rate) as usize
}
```

### [MIX-32] Pads de voix

Numéros de voix réservés aux voix enregistrées et au jingle de l'heure pile : joués à gain unité, ils baissent la musique tant qu'ils jouent.

`crates/blast-core/src/mixer.rs` ligne 10

```rust
pub const VOICE_BASE: u16 = 2000;
```

### [MIX-33] Branchement de l'enregistrement micro

Reçoit le côté producteur de l'anneau dans lequel le mixeur copie le micro traité pendant un enregistrement de voix.

`crates/blast-core/src/mixer.rs` ligne 284

```rust
pub fn attach_mic_rec(&mut self, producer: rtrb::Producer<f32>) {
    self.mic_rec = Some(producer);
}
```

### [MIX-34] Copie du micro enregistré

Pendant un enregistrement, pousse chaque échantillon du micro traité (avant ouverture à l'antenne) dans l'anneau d'enregistrement.

`crates/blast-core/src/mixer.rs` ligne 697

```rust
if self.mic_recording {
    if let Some(rec) = self.mic_rec.as_mut() {
        let _ = rec.push(m);
    }
}
```


## ENG

Moteur audio et périphériques (blast-core)

### [ENG-01] Tampon de travail

Nombre de trames préallouées pour un rappel audio.

`crates/blast-core/src/engine.rs` ligne 10

```rust
const SCRATCH_FRAMES: usize = 4096;
```

### [ENG-02] Capacité de la prise antenne

Secondes de son gardées dans la file vers les encodeurs.

`crates/blast-core/src/engine.rs` ligne 12

```rust
const TAP_SECONDS: usize = 2;
```

### [ENG-03] Erreurs du moteur

Aucune sortie, périphérique introuvable, format non pris en charge ou erreur du pilote audio.

`crates/blast-core/src/engine.rs` ligne 21

```rust
#[derive(Debug)]
pub enum EngineError {
    NoDevice,
    DeviceNotFound(String),
    UnsupportedFormat(String),
    Backend(String),
}
```

### [ENG-04] Conversion d'erreur du pilote

Transforme une erreur cpal en erreur du moteur.

`crates/blast-core/src/engine.rs` ligne 45

```rust
fn backend<E: std::fmt::Display>(e: E) -> EngineError {
    EngineError::Backend(e.to_string())
}
```

### [ENG-05] Sorties audio

Liste les périphériques de sortie du système.

`crates/blast-core/src/engine.rs` ligne 50

```rust
pub fn list_output_devices() -> Result<Vec<String>, EngineError> {
    let host = cpal::default_host();
    let mut names = Vec::new();
    for d in host.output_devices().map_err(backend)? {
        if let Ok(n) = d.name() {
            names.push(n);
        }
    }
    Ok(names)
}
```

### [ENG-06] Sortie par défaut

Nom de la sortie audio par défaut du système.

`crates/blast-core/src/engine.rs` ligne 62

```rust
pub fn default_output_device() -> Option<String> {
    cpal::default_host()
        .default_output_device()
        .and_then(|d| d.name().ok())
}
```

### [ENG-07] Choix du micro

Pas de micro, micro par défaut ou micro désigné par son nom.

`crates/blast-core/src/engine.rs` ligne 69

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicInput {
    Off,
    Default,
    Named(String),
}
```

### [ENG-08] Entrées audio

Liste les micros du système.

`crates/blast-core/src/engine.rs` ligne 77

```rust
pub fn list_input_devices() -> Result<Vec<String>, EngineError> {
    let host = cpal::default_host();
    let mut names = Vec::new();
    for d in host.input_devices().map_err(backend)? {
        if let Ok(n) = d.name() {
            names.push(n);
        }
    }
    Ok(names)
}
```

### [ENG-09] Micro par défaut

Nom du micro par défaut du système.

`crates/blast-core/src/engine.rs` ligne 89

```rust
pub fn default_input_device() -> Option<String> {
    cpal::default_host()
        .default_input_device()
        .and_then(|d| d.name().ok())
}
```

### [ENG-10] Moteur audio

Ouvre la sortie et le micro, fait tourner le mixeur dans le rappel audio et expose commandes, événements et prise antenne.

`crates/blast-core/src/engine.rs` ligne 96

```rust
pub struct Engine {
    _stream: cpal::Stream,
    _input: Option<cpal::Stream>,
    input_name: Option<String>,
    input_error: Option<String>,
    _cue: Option<cpal::Stream>,
    cue_name: Option<String>,
    cue_error: Option<String>,
    air_outputs: Vec<AirOutput>,
    commands: Sender<Command>,
    events: Receiver<Event>,
    ticks: Receiver<Event>,
…
```

### [ENG-11] Démarrage du moteur

Ouvre la sortie demandée ou celle par défaut, le micro choisi, la sortie casque et les sorties du son antenne (émetteur, OBS / LENS) ; une sortie secondaire absente n'empêche pas le démarrage.

`crates/blast-core/src/engine.rs` ligne 122

```rust
pub fn start_with(
    device: Option<&str>,
    mic: MicInput,
    cue: Option<&str>,
    air: &[(&'static str, &str)],
) -> Result<Self, EngineError> {
    let host = cpal::default_host();
    let device = match device {
        Some(name) => host
            .output_devices()
            .map_err(backend)?
            .find(|d| d.name().map(|n| n == name).unwrap_or(false))
…
```

### [ENG-12] Lecture des événements

Renvoie les événements du mixeur ; le tick passe par un canal séparé qui ne garde que le plus récent.

`crates/blast-core/src/engine.rs` ligne 322

```rust
pub fn try_event(&self) -> Option<Event> {
    if let Ok(e) = self.events.try_recv() {
        return Some(e);
    }
    self.ticks.try_recv().ok().map(|t| self.latest_tick(t))
}
```

### [ENG-13] Prise antenne

Vide la file du mélange antenne dans un tampon pour les encodeurs.

`crates/blast-core/src/engine.rs` ligne 341

```rust
pub fn read_master(&mut self, out: &mut Vec<f32>) -> usize {
    let n = self.tap.slots() & !1;
    if n == 0 {
        return 0;
    }
    if let Ok(chunk) = self.tap.read_chunk(n) {
        let (a, b) = chunk.as_slices();
        out.extend_from_slice(a);
        out.extend_from_slice(b);
        chunk.commit_all();
    }
    n
…
```

### [ENG-14] Libération différée

Libère hors du fil audio les titres retirés par le mixeur.

`crates/blast-core/src/engine.rs` ligne 356

```rust
pub fn collect_garbage(&self) {
    while self.trash.try_recv().is_ok() {}
}
```

### [ENG-15] Éléments du rappel audio

Mixeur, files et tampons déplacés dans le rappel de sortie.

`crates/blast-core/src/engine.rs` ligne 362

```rust
struct Parts {
    tap: rtrb::Producer<f32>,
    mixer: Mixer,
    commands: Receiver<Command>,
    events: Sender<Event>,
    ticks: Sender<Event>,
    trash: Sender<Arc<Track>>,
}
```

### [ENG-16] Rappel de sortie

Construit le flux de sortie pour un format d'échantillon et y fait tourner le mixeur.

`crates/blast-core/src/engine.rs` ligne 372

```rust
fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    parts: Parts,
) -> Result<cpal::Stream, EngineError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let Parts {
        mut tap,
        mut mixer,
…
```

### [ENG-17] Flux micro

Flux d'entrée et extrémité de lecture de sa file.

`crates/blast-core/src/engine.rs` ligne 449

```rust
type MicStream = (cpal::Stream, String, rtrb::Consumer<f32>);
```

### [ENG-18] Ouverture du micro

Ouvre le micro choisi et relie sa file au mixeur.

`crates/blast-core/src/engine.rs` ligne 452

```rust
fn open_mic(
    host: &cpal::Host,
    mic: &MicInput,
    out_rate: u32,
) -> Result<Option<MicStream>, EngineError> {
    let device = match mic {
        MicInput::Off => return Ok(None),
        MicInput::Default => match host.default_input_device() {
            Some(d) => d,
            None => return Ok(None),
        },
        MicInput::Named(name) => host
…
```

### [ENG-19] Rappel d'entrée

Convertit le micro en stéréo f32 et le pousse dans la file sans jamais bloquer.

`crates/blast-core/src/engine.rs` ligne 485

```rust
fn build_input<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut tx: rtrb::Producer<f32>,
    out_rate: u32,
) -> Result<cpal::Stream, EngineError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = (config.channels as usize).max(1);
    let step = config.sample_rate.0 as f64 / out_rate as f64;
…
```

### [ENG-20] Latence de la pré-écoute

Au-delà de 150 ms d'avance, la sortie casque saute pour revenir à 40 ms.

`crates/blast-core/src/engine.rs` ligne 527

```rust
const CUE_MAX_LAG_MS: usize = 150;
```

### [ENG-21] Flux secondaire

Flux audio d'une sortie secondaire (casque ou émetteur), nom de la sortie et file d'envoi.

`crates/blast-core/src/engine.rs` ligne 540

```rust
type CueStream = (cpal::Stream, String, rtrb::Producer<f32>);
```

### [ENG-22] Ouverture d'une sortie secondaire

Ouvre une sortie secondaire (casque ou émetteur) par son nom et prépare son format.

`crates/blast-core/src/engine.rs` ligne 543

```rust
fn open_secondary(
    host: &cpal::Host,
    name: &str,
    main_rate: u32,
    label: &'static str,
) -> Result<CueStream, EngineError> {
    let device = host
        .output_devices()
        .map_err(backend)?
        .find(|d| d.name().map(|n| n == name).unwrap_or(false))
        .ok_or_else(|| EngineError::DeviceNotFound(name.to_string()))?;
    let name = device.name().unwrap_or_default();
…
```

### [ENG-23] Lecture d'une sortie secondaire

Rééchantillonne la file à la fréquence de la sortie (interpolation linéaire), rattrape un retard de plus de 150 ms ; silence progressif si la file est vide.

`crates/blast-core/src/engine.rs` ligne 570

```rust
fn build_cue<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut rx: rtrb::Consumer<f32>,
    main_rate: u32,
    label: &'static str,
) -> Result<cpal::Stream, EngineError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = (config.channels as usize).max(1);
    let step = main_rate as f64 / config.sample_rate.0 as f64;
…
```

### [ENG-24] État d'une sortie antenne

Nom de la sortie antenne ouverte (émetteur, OBS / LENS), ou l'erreur rencontrée.

`crates/blast-core/src/engine.rs` ligne 294

```rust
pub fn air_output(&self, label: &str) -> (Option<&str>, Option<&str>) {
    self.air_outputs
        .iter()
        .find(|o| o.label == label)
        .map_or((None, None), |o| (o.name.as_deref(), o.error.as_deref()))
}
```

### [ENG-25] Sortie antenne ouverte

Nom, flux et erreur éventuelle d'une sortie du son antenne.

`crates/blast-core/src/engine.rs` ligne 531

```rust
struct AirOutput {
    label: &'static str,
    name: Option<String>,
    error: Option<String>,
    _stream: Option<cpal::Stream>,
    pipe: Option<rtrb::Consumer<f32>>,
}
```

### [ENG-26] Accès à l'enregistreur micro

Rend l'anneau d'enregistrement du micro, partagé sous verrou avec le fil qui écrit le fichier ; absent sans micro.

`crates/blast-core/src/engine.rs` ligne 273

```rust
pub fn mic_recorder(&self) -> Option<Arc<Mutex<rtrb::Consumer<f32>>>> {
    self.mic_rec.clone()
}
```

### [ENG-27] Capacité de l'enregistreur micro

Dix secondes d'avance possibles entre le mixeur et le fil d'écriture du fichier de voix.

`crates/blast-core/src/engine.rs` ligne 14

```rust
const MIC_REC_SECONDS: usize = 10;
```

### [ENG-28] Sortie en tube

Nom de périphérique spécial : au lieu d'ouvrir une carte son, le moteur garde l'anneau du son antenne pour que l'application l'envoie elle-même.

`crates/blast-core/src/engine.rs` ligne 16

```rust
pub const PIPE_OUTPUT: &str = "@pipe";
```

### [ENG-29] Capacité du tube

Deux secondes de son antenne d'avance possibles dans l'anneau d'une sortie en tube.

`crates/blast-core/src/engine.rs` ligne 18

```rust
const PIPE_SECONDS: usize = 2;
```

### [ENG-30] Remise du tube

Donne une seule fois à l'application l'anneau d'une sortie en tube.

`crates/blast-core/src/engine.rs` ligne 302

```rust
pub fn take_air_pipe(&mut self, label: &str) -> Option<rtrb::Consumer<f32>> {
    self.air_outputs
        .iter_mut()
        .find(|o| o.label == label)
        .and_then(|o| o.pipe.take())
}
```


## CAST

Sorties de diffusion, encodage MP3 et fils d'envoi (blast-cast)

### [CAST-01] Débits proposés

Débits proposés pour chaque format : MP3 de 32 à 320 kb/s, Opus de 16 à 256, Vorbis de 48 à 320.

`crates/blast-cast/src/lib.rs` ligne 16

```rust
pub const BITRATES: &[u32] = &[32, 40, 48, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
```

### [CAST-02] Codec de diffusion

Format envoyé au serveur (MP3, Opus, Ogg Vorbis), son type MIME, son nom et ses débits.

`crates/blast-cast/src/lib.rs` ligne 21

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    #[default]
    Mp3,
    Opus,
    Vorbis,
}
```

### [CAST-03] Type de serveur

Icecast 2, Shoutcast v1 ou Shoutcast v2.

`crates/blast-cast/src/lib.rs` ligne 56

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ServerKind {
    #[default]
    Icecast,
    ShoutcastV1,
    ShoutcastV2,
}
```

### [CAST-04] Sortie de diffusion

Serveur, point de montage ou SID, identifiant, format, débit, canaux et informations de la station, sans mot de passe.

`crates/blast-cast/src/lib.rs` ligne 76

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputConfig {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub kind: ServerKind,
    pub host: String,
    pub port: u16,
    pub mount: String,
    pub sid: u32,
    pub user: String,
…
```

### [CAST-05] Règles d'une sortie

Point de montage normalisé, nombre de canaux et validation des champs avant enregistrement (Opus et Vorbis seulement vers Icecast, débit permis pour le format).

`crates/blast-cast/src/lib.rs` ligne 123

```rust
impl OutputConfig {
    pub fn mount_path(&self) -> String {
        let m = self.mount.trim();
        if m.starts_with('/') {
            m.to_string()
        } else {
            format!("/{m}")
        }
    }

    pub fn channels(&self) -> u8 {
        if self.mono {
…
```

### [CAST-06] Encodeur MP3

Encodeur LAME à débit constant, en stéréo ou en mono.

`crates/blast-cast/src/encoder.rs` ligne 50

```rust
pub struct Mp3Encoder {
    inner: mp3lame_encoder::Encoder,
    mono: bool,
    scratch: Vec<f32>,
    out: Vec<u8>,
}
```

### [CAST-07] Débit LAME

Associe un débit en kb/s à la constante LAME correspondante.

`crates/blast-cast/src/encoder.rs` ligne 58

```rust
fn bitrate(kbps: u32) -> Bitrate {
    match kbps {
        0..=32 => Bitrate::Kbps32,
        33..=40 => Bitrate::Kbps40,
        41..=48 => Bitrate::Kbps48,
        49..=64 => Bitrate::Kbps64,
        65..=80 => Bitrate::Kbps80,
        81..=96 => Bitrate::Kbps96,
        97..=112 => Bitrate::Kbps112,
        113..=128 => Bitrate::Kbps128,
        129..=160 => Bitrate::Kbps160,
        161..=192 => Bitrate::Kbps192,
…
```

### [CAST-08] Encodage

Convertit un bloc stéréo f32 en trames MP3.

`crates/blast-cast/src/encoder.rs` ligne 99

```rust
pub fn encode(&mut self, interleaved: &[f32]) -> Result<&[u8], String> {
    let frames = interleaved.len() / 2;
    self.out.clear();
    self.out
        .reserve(mp3lame_encoder::max_required_buffer_size(frames.max(1)));
    let result = if self.mono {
        self.scratch.clear();
        self.scratch.extend(
            interleaved
                .as_chunks::<2>()
                .0
                .iter()
…
```

### [CAST-09] Délai de reconnexion

Attente de 5 secondes entre deux tentatives de connexion.

`crates/blast-cast/src/caster.rs` ligne 14

```rust
const RETRY_DELAY: Duration = Duration::from_secs(5);
```

### [CAST-10] File de son par sortie

Nombre de blocs gardés en attente par sortie avant d'en jeter.

`crates/blast-cast/src/caster.rs` ligne 16

```rust
const PCM_QUEUE: usize = 128;
```

### [CAST-11] État d'une sortie

Arrêtée, connexion, en direct, reconnexion (avec la raison) ou erreur.

`crates/blast-cast/src/caster.rs` ligne 19

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", content = "detail", rename_all = "snake_case")]
pub enum OutputStatus {
    Off,
    Connecting,
    Live,
    Retrying(String),
    Error(String),
}
```

### [CAST-12] Changement d'état

Identifiant de la sortie et son nouvel état, remontés à l'interface.

`crates/blast-cast/src/caster.rs` ligne 30

```rust
#[derive(Debug, Clone)]
pub struct StatusEvent {
    pub id: String,
    pub status: OutputStatus,
}
```

### [CAST-13] Poignée de sortie

Canaux de son, de titre et d'arrêt d'un fil d'envoi.

`crates/blast-cast/src/caster.rs` ligne 37

```rust
struct Handle {
    id: String,
    pcm: Sender<Arc<[f32]>>,
    meta: Sender<String>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
```

### [CAST-14] Gestionnaire de diffusion

Un fil par sortie ; répartit le son et le titre en cours, collecte les états.

`crates/blast-cast/src/caster.rs` ligne 46

```rust
pub struct Caster {
    sample_rate: u32,
    outputs: Vec<Handle>,
    status_tx: Sender<StatusEvent>,
    status_rx: Receiver<StatusEvent>,
    metadata: String,
}
```

### [CAST-15] Pilotage des sorties

Démarrer, arrêter sans bloquer, pousser le son et le titre, relever les états.

`crates/blast-cast/src/caster.rs` ligne 55

```rust
impl Caster {
    pub fn new(sample_rate: u32) -> Self {
        let (status_tx, status_rx) = unbounded();
        Self {
            sample_rate,
            outputs: Vec::new(),
            status_tx,
            status_rx,
            metadata: String::new(),
        }
    }
```

### [CAST-16] Fil d'envoi

Encode et envoie le son d'une sortie, se reconnecte en cas de coupure.

`crates/blast-cast/src/caster.rs` ligne 144

```rust
struct Worker {
    cfg: OutputConfig,
    password: String,
    sample_rate: u32,
    pcm: Receiver<Arc<[f32]>>,
    meta: Receiver<String>,
    stop: Arc<AtomicBool>,
    status: Sender<StatusEvent>,
    song: String,
}
```

### [CAST-17] Fin de session d'envoi

Arrêt demandé, coupure à retenter ou erreur définitive (mot de passe refusé).

`crates/blast-cast/src/caster.rs` ligne 156

```rust
enum Outcome {
    Stopped,
    Lost(String),
    Fatal(String),
}
```

### [CAST-18] Boucle d'envoi

Connexion, envoi, mise à jour du titre, reconnexion toutes les 5 secondes, arrêt définitif sur mot de passe refusé.

`crates/blast-cast/src/caster.rs` ligne 163

```rust
impl Worker {
    fn report(&self, status: OutputStatus) {
        let _ = self.status.send(StatusEvent {
            id: self.cfg.id.clone(),
            status,
        });
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
```

### [CAST-19] Encodeur de diffusion

Interface commune aux encodeurs : encoder un bloc, changer de titre, et dire si le titre voyage dans le flux (Ogg) ou par la requête de métadonnées du serveur (MP3).

`crates/blast-cast/src/encoder.rs` ligne 3

```rust
pub trait StreamEncoder {
    fn encode(&mut self, interleaved: &[f32]) -> Result<&[u8], String>;
    fn set_song(&mut self, song: &str) -> Result<&[u8], String>;
    fn in_band_metadata(&self) -> bool;
}
```

### [CAST-20] Choix de l'encodeur

Crée l'encodeur MP3, Opus ou Vorbis d'une sortie, avec le titre en cours pour les formats Ogg.

`crates/blast-cast/src/encoder.rs` ligne 10

```rust
pub fn new_encoder(
    codec: crate::Codec,
    sample_rate: u32,
    kbps: u32,
    mono: bool,
    song: &str,
) -> Result<Box<dyn StreamEncoder>, String> {
    Ok(match codec {
        crate::Codec::Mp3 => Box::new(Mp3Encoder::new(sample_rate, kbps, mono)?),
        crate::Codec::Opus => Box::new(crate::ogg_enc::OpusStream::new(
            sample_rate,
            kbps,
…
```


## PROT

Protocoles Icecast / Shoutcast et statistiques (blast-cast)

### [PROT-01] Délai de connexion

Temps maximal pour joindre le serveur.

`crates/blast-cast/src/protocol.rs` ligne 9

```rust
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
```

### [PROT-02] Délai d'échange

Temps maximal d'attente d'une réponse ou d'un envoi.

`crates/blast-cast/src/protocol.rs` ligne 11

```rust
const IO_TIMEOUT: Duration = Duration::from_secs(10);
```

### [PROT-03] Agent annoncé

Nom et version de BLAST annoncés aux serveurs.

`crates/blast-cast/src/protocol.rs` ligne 13

```rust
const USER_AGENT: &str = concat!("BLAST-Broadcaster/", env!("CARGO_PKG_VERSION"));
```

### [PROT-04] Erreurs de diffusion

Réseau, authentification refusée, point de montage occupé ou réponse inattendue ; indique si l'erreur est définitive.

`crates/blast-cast/src/protocol.rs` ligne 16

```rust
#[derive(Debug)]
pub enum CastError {
    Connect(String),
    Io(std::io::Error),
    Auth,
    MountInUse,
    Rejected(String),
}
```

### [PROT-05] Nettoyage d'en-tête

Retire retours à la ligne et caractères de contrôle d'une valeur d'en-tête.

`crates/blast-cast/src/protocol.rs` ligne 54

```rust
fn clean(s: &str) -> String {
    s.chars().filter(|c| *c != '\r' && *c != '\n').collect()
}
```

### [PROT-06] Encodage d'URL

Encode un texte pour une requête de mise à jour du titre.

`crates/blast-cast/src/protocol.rs` ligne 59

```rust
pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
```

### [PROT-07] Connexion TCP

Résout l'adresse et se connecte avec délais.

`crates/blast-cast/src/protocol.rs` ligne 72

```rust
fn connect(host: &str, port: u16) -> Result<TcpStream, CastError> {
    let addrs: Vec<_> = (host.trim(), port)
        .to_socket_addrs()
        .map_err(|e| CastError::Connect(format!("adresse {host}:{port} inconnue : {e}")))?
        .collect();
    let mut last = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(s) => {
                s.set_read_timeout(Some(IO_TIMEOUT))?;
                s.set_write_timeout(Some(IO_TIMEOUT))?;
                s.set_nodelay(true)?;
…
```

### [PROT-08] Lecture d'en-têtes

Lit la réponse jusqu'à la fin des en-têtes.

`crates/blast-cast/src/protocol.rs` ligne 96

```rust
fn read_until(stream: &mut TcpStream, end: &[u8], limit: usize) -> Result<Vec<u8>, CastError> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while buf.len() < limit {
        match stream.read(&mut byte) {
            Ok(0) => break,
            Ok(_) => {
                buf.push(byte[0]);
                if buf.ends_with(end) {
                    break;
                }
            }
…
```

### [PROT-09] Statut HTTP

Extrait le code de la ligne de statut.

`crates/blast-cast/src/protocol.rs` ligne 115

```rust
fn http_status(head: &[u8]) -> (u16, String) {
    let text = String::from_utf8_lossy(head);
    let line = text.lines().next().unwrap_or("").trim().to_string();
    let code = line
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    (code, line)
}
```

### [PROT-10] Authentification Basic

Construit l'en-tête Authorization.

`crates/blast-cast/src/protocol.rs` ligne 127

```rust
fn basic_auth(user: &str, password: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
}
```

### [PROT-11] Informations audio

Débit, canaux et fréquence annoncés au serveur.

`crates/blast-cast/src/protocol.rs` ligne 132

```rust
fn audio_info(cfg: &OutputConfig, sample_rate: u32) -> String {
    format!(
        "ice-samplerate={sample_rate};ice-bitrate={};ice-channels={}",
        cfg.bitrate,
        cfg.channels()
    )
}
```

### [PROT-12] Ouverture de la source

Ouvre la connexion source selon le type de serveur.

`crates/blast-cast/src/protocol.rs` ligne 141

```rust
pub fn open_source(
    cfg: &OutputConfig,
    password: &str,
    sample_rate: u32,
) -> Result<TcpStream, CastError> {
    match cfg.kind {
        ServerKind::Icecast => open_icecast(cfg, password, sample_rate),
        ServerKind::ShoutcastV1 | ServerKind::ShoutcastV2 => open_shoutcast(cfg, password),
    }
}
```

### [PROT-13] Source Icecast

Requête PUT avec Expect: 100-continue, authentification Basic et type MIME du format choisi.

`crates/blast-cast/src/protocol.rs` ligne 153

```rust
fn open_icecast(
    cfg: &OutputConfig,
    password: &str,
    sample_rate: u32,
) -> Result<TcpStream, CastError> {
    let mut s = connect(&cfg.host, cfg.port)?;
    let user = if cfg.user.trim().is_empty() {
        "source"
    } else {
        cfg.user.trim()
    };
    let head = format!(
…
```

### [PROT-14] Source Shoutcast

Mot de passe sur le port + 1 (v1) ou « motdepasse:#sid » (v2), puis attente de OK2.

`crates/blast-cast/src/protocol.rs` ligne 211

```rust
fn open_shoutcast(cfg: &OutputConfig, password: &str) -> Result<TcpStream, CastError> {
    let mut s = connect(&cfg.host, cfg.port.saturating_add(1))?;
    let pass = match cfg.kind {
        ServerKind::ShoutcastV2 => format!("{}:#{}", clean(password), cfg.sid),
        _ => clean(password),
    };
    s.write_all(format!("{pass}\r\n").as_bytes())?;
    let resp = read_until(&mut s, b"\r\n", 1024)?;
    let line = String::from_utf8_lossy(&resp).trim().to_string();
    if !line.starts_with("OK") {
        return if line.to_lowercase().contains("password") || line.is_empty() {
            Err(CastError::Auth)
…
```

### [PROT-15] Titre en cours

Envoie « Artiste - Titre » par /admin/metadata (Icecast) ou /admin.cgi (Shoutcast).

`crates/blast-cast/src/protocol.rs` ligne 240

```rust
pub fn update_metadata(cfg: &OutputConfig, password: &str, song: &str) -> Result<(), CastError> {
    let song = percent_encode(song);
    let (path, auth) = match cfg.kind {
        ServerKind::Icecast => {
            let user = if cfg.user.trim().is_empty() {
                "source"
            } else {
                cfg.user.trim()
            };
            (
                format!(
                    "/admin/metadata?mount={}&mode=updinfo&song={song}",
…
```

### [PROT-16] Auditeurs

Nombre d'auditeurs en cours et pic.

`crates/blast-cast/src/protocol.rs` ligne 294

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listeners {
    pub current: u32,
    pub peak: u32,
}
```

### [PROT-17] Requête de statistiques

Requête GET avec authentification vers la page de statistiques.

`crates/blast-cast/src/protocol.rs` ligne 301

```rust
fn http_get(cfg: &OutputConfig, path: &str, auth: Option<String>) -> Result<String, CastError> {
    let mut s = connect(&cfg.host, cfg.port)?;
    let mut req = format!(
        "GET {path} HTTP/1.0\r\nHost: {}:{}\r\nUser-Agent: Mozilla/5.0 ({USER_AGENT})\r\n",
        clean(&cfg.host),
        cfg.port
    );
    if let Some(a) = auth {
        req.push_str(&format!("Authorization: Basic {a}\r\n"));
    }
    req.push_str("Connection: close\r\n\r\n");
    s.write_all(req.as_bytes())?;
…
```

### [PROT-18] Lecture JSON minimale

Extrait la valeur numérique d'une clé dans une réponse JSON.

`crates/blast-cast/src/protocol.rs` ligne 334

```rust
fn json_number(text: &str, key: &str) -> Option<u32> {
    let pat = format!("\"{key}\"");
    let at = text.find(&pat)? + pat.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}
```

### [PROT-19] Statistiques Icecast

Lit status-json.xsl et retient le point de montage de la sortie.

`crates/blast-cast/src/protocol.rs` ligne 343

```rust
pub fn parse_icecast_status(body: &str, mount: &str) -> Option<Listeners> {
    for chunk in body.split("\"listenurl\"").skip(1) {
        let url_end = chunk.find(',').unwrap_or(chunk.len());
        let url = &chunk[..url_end];
        let matches = url
            .trim()
            .trim_start_matches(':')
            .trim()
            .trim_matches('"')
            .ends_with(mount);
        if !matches {
            continue;
…
```

### [PROT-20] Statistiques Shoutcast v1

Lit la page 7.html.

`crates/blast-cast/src/protocol.rs` ligne 372

```rust
pub fn parse_shoutcast_v1(body: &str) -> Option<Listeners> {
    let inner = body.split("<body>").nth(1)?.split("</body>").next()?;
    let parts: Vec<&str> = inner.split(',').collect();
    Some(Listeners {
        current: parts.first()?.trim().parse().ok()?,
        peak: parts.get(2)?.trim().parse().unwrap_or(0),
    })
}
```

### [PROT-21] Statistiques Shoutcast v2

Lit stats?sid=&json=1.

`crates/blast-cast/src/protocol.rs` ligne 382

```rust
pub fn parse_shoutcast_v2(body: &str) -> Option<Listeners> {
    Some(Listeners {
        current: json_number(body, "currentlisteners")?,
        peak: json_number(body, "peaklisteners").unwrap_or(0),
    })
}
```

### [PROT-22] Relevé des auditeurs

Interroge le serveur selon son type et renvoie les auditeurs.

`crates/blast-cast/src/protocol.rs` ligne 390

```rust
pub fn fetch_listeners(cfg: &OutputConfig) -> Result<Listeners, CastError> {
    let parsed = match cfg.kind {
        ServerKind::Icecast => {
            let body = http_get(cfg, "/status-json.xsl", None)?;
            parse_icecast_status(&body, &cfg.mount_path())
        }
        ServerKind::ShoutcastV1 => parse_shoutcast_v1(&http_get(cfg, "/7.html", None)?),
        ServerKind::ShoutcastV2 => parse_shoutcast_v2(&http_get(
            cfg,
            &format!("/stats?sid={}&json=1", cfg.sid),
            None,
        )?),
…
```

### [PROT-23] Test de connexion

Ouvre une source, envoie un court silence puis referme.

`crates/blast-cast/src/protocol.rs` ligne 407

```rust
pub fn test_output(
    cfg: &OutputConfig,
    password: &str,
    sample_rate: u32,
) -> Result<String, CastError> {
    let s = open_source(cfg, password, sample_rate)?;
    let _ = s.shutdown(std::net::Shutdown::Both);
    Ok(match cfg.kind {
        ServerKind::Icecast => format!(
            "Connexion acceptée par Icecast sur {}:{}{}",
            cfg.host,
            cfg.port,
…
```


## SSH

Administration d'un Icecast distant par le client OpenSSH du système

### [SSH-01] Réglages SSH

Adresse, port, utilisateur, clé privée facultative, chemin de icecast.xml, service systemd, dossier des journaux, passage par sudo.

`app/src-tauri/src/ssh.rs` ligne 9

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SshSettings {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key: Option<PathBuf>,
    pub config_path: String,
    pub service: String,
    pub log_dir: String,
    pub sudo: bool,
}
```

### [SSH-02] Limites SSH

10 sauvegardes gardées sur le serveur, 25 s au plus par commande.

`app/src-tauri/src/ssh.rs` ligne 38

```rust
const BACKUPS_KEPT: usize = 10;
```

### [SSH-03] Guillemets

Entoure une valeur de guillemets simples pour le shell distant, apostrophes comprises : aucune valeur ne peut sortir de son argument.

`app/src-tauri/src/ssh.rs` ligne 42

```rust
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
```

### [SSH-04] Valeurs permises

Adresse, utilisateur et service limités à des caractères sûrs et ne commençant pas par un tiret (pas d'option injectée dans ssh) ; chemins absolus sans retour en arrière.

`app/src-tauri/src/ssh.rs` ligne 47

```rust
fn valid_host(h: &str) -> bool {
    !h.is_empty()
        && h.len() <= 253
        && !h.starts_with('-')
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']' | '_'))
}
```

### [SSH-05] SSH configuré

Vrai si une adresse SSH est renseignée.

`app/src-tauri/src/ssh.rs` ligne 77

```rust
pub fn enabled(&self) -> bool {
    !self.host.trim().is_empty()
}
```

### [SSH-06] Contrôle des réglages SSH

Nettoie et vérifie les réglages, port 22 par défaut, clé privée existante.

`app/src-tauri/src/ssh.rs` ligne 82

```rust
pub fn normalize(&mut self) -> Result<(), String> {
    self.host = self.host.trim().to_string();
    self.user = self.user.trim().to_string();
    self.config_path = self.config_path.trim().to_string();
    self.service = self.service.trim().to_string();
    self.log_dir = self.log_dir.trim().trim_end_matches('/').to_string();
    self.key = self.key.take().filter(|k| !k.as_os_str().is_empty());
    if !self.enabled() {
        return Ok(());
    }
    if !valid_host(&self.host) {
        return Err("Adresse SSH invalide.".into());
…
```

### [SSH-07] Arguments de ssh

Mode non interactif, empreinte retenue à la première connexion puis exigée, délai de connexion, clé imposée si choisie, « -- » avant la cible.

`app/src-tauri/src/ssh.rs` ligne 130

```rust
fn args(&self, remote: &str) -> Vec<String> {
    let mut a: Vec<String> = [
        "-p",
        &self.port.to_string(),
        "-o",
        "BatchMode=yes",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "ConnectTimeout=8",
        "-o",
        "ServerAliveInterval=5",
…
```

### [SSH-08] Commande distante

Lance ssh sans fenêtre sous Windows, envoie l'entrée, lit les sorties (taille bornée), coupe au-delà du délai, traduit l'erreur.

`app/src-tauri/src/ssh.rs` ligne 159

```rust
pub fn run(&self, remote: &str, input: Option<Vec<u8>>) -> Result<String, String> {
    if !self.enabled() {
        return Err("Connexion SSH non configurée : onglet CONNEXION du serveur.".into());
    }
    let mut cmd = Command::new("ssh");
    cmd.args(self.args(remote))
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
…
```

### [SSH-09] Test SSH

Vérifie la connexion, l'état du service et que sudo ne demande pas de mot de passe.

`app/src-tauri/src/ssh.rs` ligne 228

```rust
pub fn test(&self) -> Result<String, String> {
    let out = self.run(
        &format!(
            "printf 'BLAST-OK\\n'; systemctl is-active {} 2>/dev/null; true",
            quote(&self.service)
        ),
        None,
    )?;
    let mut lines = out.lines();
    if lines.next() != Some("BLAST-OK") {
        return Err("Réponse inattendue du serveur.".into());
    }
…
```

### [SSH-10] Lire icecast.xml

Contenu du fichier de configuration distant.

`app/src-tauri/src/ssh.rs` ligne 260

```rust
pub fn read_config(&self) -> Result<String, String> {
    self.run(
        &format!("{}cat {}", self.sudo(), quote(&self.config_path)),
        None,
    )
}
```

### [SSH-11] Envoyer icecast.xml

Sauvegarde horodatée de l'ancien fichier, écriture par tee, ménage des sauvegardes au-delà de 10.

`app/src-tauri/src/ssh.rs` ligne 268

```rust
pub fn write_config(&self, xml: &str) -> Result<(), String> {
    let path = quote(&self.config_path);
    let sudo = self.sudo();
    let script = format!(
        "set -e; f={path}; b=\"$f.blast-$(date +%Y%m%d-%H%M%S)\"; \
         {sudo}cp -p \"$f\" \"$b\"; {sudo}tee \"$f\" >/dev/null; \
         ls -1t \"$f\".blast-* 2>/dev/null | tail -n +{} | while IFS= read -r o; do {sudo}rm -f -- \"$o\"; done",
        BACKUPS_KEPT + 1
    );
    self.run(&script, Some(xml.as_bytes().to_vec())).map(|_| ())
}
```

### [SSH-12] Service Icecast

systemctl start, stop ou restart ; toute autre action est refusée.

`app/src-tauri/src/ssh.rs` ligne 281

```rust
pub fn power(&self, action: &str) -> Result<String, String> {
    let verb = match action {
        "start" => "start",
        "stop" => "stop",
        "restart" => "restart",
        _ => return Err("Action inconnue.".into()),
    };
    self.run(
        &format!("{}systemctl {verb} {}", self.sudo(), quote(&self.service)),
        None,
    )?;
    Ok(match verb {
…
```

### [SSH-13] Journaux distants

Fin de error.log ou access.log, ou journal systemd du service (console).

`app/src-tauri/src/ssh.rs` ligne 301

```rust
pub fn log(&self, which: &str, lines: usize) -> Result<String, String> {
    let n = lines.clamp(10, 5000);
    let cmd = match which {
        "console" => format!(
            "{}journalctl -u {} -n {n} --no-pager -o short-iso",
            self.sudo(),
            quote(&self.service)
        ),
        "access" | "error" => format!(
            "{}tail -n {n} {}",
            self.sudo(),
            quote(&format!("{}/{which}.log", self.log_dir))
…
```

### [SSH-14] Libellé du fichier distant

utilisateur@hôte:chemin.

`app/src-tauri/src/ssh.rs` ligne 320

```rust
pub fn label(&self) -> String {
    format!("{}@{}:{}", self.user, self.host, self.config_path)
}
```

### [SSH-15] Erreurs SSH

Messages clairs : empreinte changée (refus), clé refusée, sudo avec mot de passe, hôte introuvable, connexion refusée, délai.

`app/src-tauri/src/ssh.rs` ligne 326

```rust
fn explain(stderr: &str, host: &str) -> String {
    let e = stderr.trim();
    if e.contains("REMOTE HOST IDENTIFICATION HAS CHANGED")
        || e.contains("Host key verification failed")
    {
        return format!(
            "L'empreinte de {host} a changé depuis la première connexion : refus par sécurité. Si le serveur a été réinstallé, vérifie l'empreinte puis lance « ssh-keygen -R {host} »."
        );
    }
    if e.contains("Permission denied") {
        return format!(
            "Clé SSH refusée par {host} (ou phrase de passe non chargée dans l'agent SSH)."
…
```


## MID

Contrôleurs MIDI : entrée, voyants

### [MID-01] Événement MIDI

blast://midi, envoyé à l'interface à chaque note ou contrôleur reçu.

`app/src-tauri/src/midi.rs` ligne 9

```rust
pub const EV_MIDI: &str = "blast://midi";
```

### [MID-02] Message MIDI

Type, canal (0 à 15), numéro et valeur.

`app/src-tauri/src/midi.rs` ligne 13

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiMsg {
    pub kind: MidiKind,
    pub channel: u8,
    pub number: u8,
    pub value: u8,
}
```

### [MID-03] Type de message

Note ou contrôleur continu (CC).

`app/src-tauri/src/midi.rs` ligne 22

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MidiKind {
    Note,
    Cc,
}
```

### [MID-04] Lecture d'un message

Note jouée, note relâchée (valeur 0) ou CC ; les autres messages sont ignorés.

`app/src-tauri/src/midi.rs` ligne 30

```rust
pub fn parse(bytes: &[u8]) -> Option<MidiMsg> {
    let (&status, rest) = bytes.split_first()?;
    let channel = status & 0x0F;
    let (number, value) = match rest {
        [n, v, ..] => (*n & 0x7F, *v & 0x7F),
        _ => return None,
    };
    let (kind, value) = match status & 0xF0 {
        0x90 => (MidiKind::Note, value),
        0x80 => (MidiKind::Note, 0),
        0xB0 => (MidiKind::Cc, value),
        _ => return None,
…
```

### [MID-05] Écriture d'un message

Octets d'une note ou d'un CC, pour les voyants.

`app/src-tauri/src/midi.rs` ligne 52

```rust
pub fn encode(m: MidiMsg) -> [u8; 3] {
    let status = match m.kind {
        MidiKind::Note => 0x90,
        MidiKind::Cc => 0xB0,
    } | (m.channel & 0x0F);
    [status, m.number & 0x7F, m.value & 0x7F]
}
```

### [MID-06] Appareils MIDI

Entrées et sorties disponibles, appareils ouverts, erreur éventuelle.

`app/src-tauri/src/midi.rs` ligne 61

```rust
#[derive(Debug, Clone, Default, Serialize)]
pub struct MidiPorts {
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub input: Option<String>,
    pub output: Option<String>,
    pub error: Option<String>,
}
```

### [MID-07] Connexions MIDI

Entrée et sortie ouvertes, avec leur nom.

`app/src-tauri/src/midi.rs` ligne 71

```rust
#[derive(Default)]
pub struct Midi {
    input: Mutex<Option<(String, MidiInputConnection<()>)>>,
    output: Mutex<Option<(String, MidiOutputConnection)>>,
}
```

### [MID-08] Lister les appareils

Entrées et sorties MIDI du système.

`app/src-tauri/src/midi.rs` ligne 79

```rust
pub fn ports(&self) -> MidiPorts {
    let mut p = MidiPorts::default();
    match MidiInput::new(CLIENT) {
        Ok(i) => {
            p.inputs = i
                .ports()
                .iter()
                .filter_map(|x| i.port_name(x).ok())
                .collect()
        }
        Err(e) => p.error = Some(format!("MIDI indisponible : {e}")),
    }
…
```

### [MID-09] Ouvrir les appareils

Ouvre ou ferme l'entrée et la sortie seulement si le choix change.

`app/src-tauri/src/midi.rs` ligne 112

```rust
pub fn open<R: Runtime>(
    &self,
    app: &AppHandle<R>,
    input: Option<&str>,
    output: Option<&str>,
) -> Result<(), String> {
    let mut errors = Vec::new();
    if let Ok(mut g) = self.input.lock() {
        if g.as_ref().map(|(n, _)| n.as_str()) != input {
            *g = None;
            if let Some(name) = input {
                match connect_input(app.clone(), name) {
…
```

### [MID-10] Envoyer aux voyants

Écrit des messages sur la sortie ouverte.

`app/src-tauri/src/midi.rs` ligne 151

```rust
pub fn send(&self, msgs: &[MidiMsg]) -> Result<(), String> {
    let mut g = self.output.lock().map_err(|e| e.to_string())?;
    let Some((_, conn)) = g.as_mut() else {
        return Ok(());
    };
    for m in msgs {
        conn.send(&encode(*m))
            .map_err(|e| format!("envoi MIDI : {e}"))?;
    }
    Ok(())
}
```

### [MID-11] Ouvrir l'entrée

Se branche sur le contrôleur choisi et relaie ses notes et CC à l'interface.

`app/src-tauri/src/midi.rs` ligne 165

```rust
fn connect_input<R: Runtime>(
    app: AppHandle<R>,
    name: &str,
) -> Result<MidiInputConnection<()>, String> {
    let mut input = MidiInput::new(CLIENT).map_err(|e| format!("MIDI indisponible : {e}"))?;
    input.ignore(midir::Ignore::All);
    let port = input
        .ports()
        .into_iter()
        .find(|p| input.port_name(p).is_ok_and(|n| n == name))
        .ok_or_else(|| format!("contrôleur « {name} » introuvable (branché ?)"))?;
    input
…
```

### [MID-12] Ouvrir la sortie

Se branche sur la sortie choisie pour les voyants.

`app/src-tauri/src/midi.rs` ligne 191

```rust
fn connect_output(name: &str) -> Result<MidiOutputConnection, String> {
    let output = MidiOutput::new(CLIENT).map_err(|e| format!("MIDI indisponible : {e}"))?;
    let port = output
        .ports()
        .into_iter()
        .find(|p| output.port_name(p).is_ok_and(|n| n == name))
        .ok_or_else(|| format!("sortie « {name} » introuvable"))?;
    output
        .connect(&port, "blast-voyants")
        .map_err(|e| format!("ouverture de « {name} » : {e}"))
}
```


## STR

Lecture en flux des titres longs, analyse et Opus (blast-core)

### [STR-01] Réglages du flux

Seuil de 10 minutes, fenêtre de 48 blocs d'une demi-seconde (24 s), blocs de 1024 images pour le rééchantillonnage, silence sous −50 dBFS.

`crates/blast-core/src/stream.rs` ligne 23

```rust
pub const STREAM_MIN_SECS: f64 = 600.0;
```

### [STR-02] Bloc de la fenêtre

Étiquette (numéro du bloc présent, vide ou en écriture) et échantillons rangés en atomiques, sans verrou ni code unsafe.

`crates/blast-core/src/stream.rs` ligne 31

```rust
struct Slot {
    tag: AtomicUsize,
    data: Box<[AtomicU32]>,
}
```

### [STR-03] Titre en flux

Fenêtre de blocs, durée (estimée puis exacte), fin de fichier, position de lecture, gain d'égalisation, fin audible et arrêt.

`crates/blast-core/src/stream.rs` ligne 37

```rust
pub struct StreamPcm {
    chunk_frames: usize,
    slots: Box<[Slot]>,
    total: AtomicUsize,
    eof: AtomicBool,
    play_pos: AtomicUsize,
    gain: AtomicU32,
    audible_end: AtomicUsize,
    stop: AtomicBool,
    peaks: Box<[AtomicU8]>,
    analysed: AtomicBool,
}
```

### [STR-04] Lecture d'une image

Côté fil audio : publie la position, lit l'image si son bloc est présent et n'a pas changé pendant la lecture (verrou de séquence), sinon rend la main sans attendre.

`crates/blast-core/src/stream.rs` ligne 102

```rust
#[inline]
pub fn frame(&self, pos: usize) -> Option<(f32, f32)> {
    self.play_pos.store(pos, Ordering::Relaxed);
    let chunk = pos / self.chunk_frames;
    let off = (pos % self.chunk_frames) * 2;
    let slot = &self.slots[chunk % SLOTS];
    let t1 = slot.tag.load(Ordering::Acquire);
    if t1 != chunk + 1 {
        return None;
    }
    let l = f32::from_bits(slot.data[off].load(Ordering::Relaxed));
    let r = f32::from_bits(slot.data[off + 1].load(Ordering::Relaxed));
…
```

### [STR-05] Écriture d'un bloc

Marque le bloc en écriture, copie les échantillons, puis publie son numéro.

`crates/blast-core/src/stream.rs` ligne 127

```rust
fn commit(&self, chunk: usize, data: &[f32]) {
    let slot = &self.slots[chunk % SLOTS];
    slot.tag.store(WRITING, Ordering::Relaxed);
    fence(Ordering::Release);
    for (i, cell) in slot.data.iter().enumerate() {
        cell.store(
            data.get(i).copied().unwrap_or(0.0).to_bits(),
            Ordering::Relaxed,
        );
    }
    slot.tag.store(chunk + 1, Ordering::Release);
}
```

### [STR-06] Propriétaire du flux

Arrête les fils de décodage et d'analyse quand le dernier titre qui l'utilise disparaît.

`crates/blast-core/src/stream.rs` ligne 150

```rust
pub struct StreamOwner {
    pub pcm: Arc<StreamPcm>,
}
```

### [STR-07] Source décodée

Lecteur de conteneur, décodeur et piste suivie.

`crates/blast-core/src/stream.rs` ligne 167

```rust
struct Source {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    opus: Option<OpusSource>,
    buf: Option<SampleBuffer<f32>>,
}
```

### [STR-08] Décodeur Opus

Paquets Opus décodés par libopus à 48 kHz, pré-saut retiré en début de fichier.

`crates/blast-core/src/stream.rs` ligne 176

```rust
struct OpusSource {
    dec: opus::Decoder,
    channels: usize,
    pre_skip: usize,
    skip: usize,
    pcm: Vec<f32>,
}
```

### [STR-09] Ouverture d'un fichier

Reconnaissance du conteneur d'après le contenu et l'extension.

`crates/blast-core/src/stream.rs` ligne 227

```rust
pub fn open_format(path: &Path) -> Result<symphonia::core::probe::ProbeResult, DecodeError> {
    let file = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    Ok(symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
…
```

### [STR-10] Paquet suivant

Décode le paquet suivant de la piste en stéréo entrelacé (mono dupliqué).

`crates/blast-core/src/stream.rs` ligne 290

```rust
fn next(&mut self, out: &mut Vec<f32>) -> Result<bool, DecodeError> {
    loop {
        let packet = match self.format.next_packet() {
            Ok(p) => p,
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Ok(false)
            }
            Err(SymError::ResetRequired) => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        if packet.track_id() != self.track_id {
            continue;
…
```

### [STR-11] Décodeur vide

Remplaçant du décodeur Symphonia pour Opus, décodé à part.

`crates/blast-core/src/stream.rs` ligne 363

```rust
struct NullDecoder(symphonia::core::codecs::CodecParameters);
```

### [STR-12] Rééchantillonnage en continu

Rééchantillonneur sinc par blocs, latence retirée, remis à zéro à chaque saut.

`crates/blast-core/src/stream.rs` ligne 402

```rust
struct StreamResampler {
    rs: Option<SincFixedIn<f32>>,
    delay: usize,
    trim: usize,
    fifo: [Vec<f32>; 2],
}
```

### [STR-13] Flux ouvert

Propriétaire du flux et fréquence d'origine.

`crates/blast-core/src/stream.rs` ligne 490

```rust
pub struct StreamOpen {
    pub owner: Arc<StreamOwner>,
    pub source_rate: u32,
}
```

### [STR-14] Durée estimée

Durée annoncée par le conteneur, pour choisir entre mémoire et flux.

`crates/blast-core/src/stream.rs` ligne 496

```rust
pub fn estimate_secs(path: &Path) -> Option<f64> {
    let (_, rate, n) = Source::open(path).ok()?;
    n.map(|n| n as f64 / f64::from(rate))
}
```

### [STR-15] Ouverture en flux

Prépare la fenêtre et lance le fil de décodage et le fil d'analyse ; refuse un fichier sans durée connue.

`crates/blast-core/src/stream.rs` ligne 502

```rust
pub fn open_stream(
    path: &Path,
    target_rate: u32,
    normalize: Option<f32>,
) -> Result<StreamOpen, DecodeError> {
    let (source, source_rate, n_frames) = Source::open(path)?;
    let n = n_frames.ok_or(DecodeError::Format("durée inconnue".into()))?;
    let estimate = (n as f64 * f64::from(target_rate) / f64::from(source_rate)).round() as usize;
    let pcm = Arc::new(StreamPcm::new(target_rate, estimate));
    let resampler = StreamResampler::new(source_rate, target_rate)?;
    let reader = pcm.clone();
    let p = path.to_path_buf();
…
```

### [STR-16] Fil de décodage

Remplit la fenêtre en avance sur la lecture, se place ailleurs dans le fichier quand la platine saute, attend quand la fenêtre est pleine, fixe la durée exacte en fin de fichier.

`crates/blast-core/src/stream.rs` ligne 530

```rust
fn feed(pcm: Arc<StreamPcm>, mut src: Source, mut rs: StreamResampler, target_rate: u32) {
    let cf = pcm.chunk_frames;
    let mut next_chunk = 0usize;
    let mut chunk: Vec<f32> = Vec::with_capacity(cf * 2);
    let mut decoded = Vec::new();
    let mut produced = Vec::new();
    let mut at_eof = false;
    while !pcm.stopped() {
        let want = pcm.play_chunk();
        let stale = !pcm.has(want) && want != next_chunk;
        if stale || want > next_chunk {
            next_chunk = want;
…
```

### [STR-17] Fil d'analyse

Relit le titre en entier à part pour mesurer sa fin audible et son volume perçu, puis règle le gain d'égalisation.

`crates/blast-core/src/stream.rs` ligne 583

```rust
fn analyse(pcm: Arc<StreamPcm>, path: PathBuf, target_rate: u32, normalize: Option<f32>) {
    let Ok((mut src, rate, n_src)) = Source::open(&path) else {
        return;
    };
    let n_src = n_src.unwrap_or(1).max(1) as usize;
    let mut bins = vec![0u8; WAVE_BINS];
    let mut meter = LoudnessMeter::new(rate as f32);
    let threshold = db_to_gain(SILENCE_DB);
    let mut frames = 0usize;
    let mut last_loud = 0usize;
    let mut buf = Vec::new();
    while !pcm.stopped() {
…
```

### [STR-18] Fin audible en mémoire

Dernière image au-dessus de −50 dBFS d'un titre en mémoire.

`crates/blast-core/src/stream.rs` ligne 641

```rust
pub fn audible_end(samples: &[f32]) -> usize {
    let threshold = db_to_gain(SILENCE_DB);
    samples
        .chunks_exact(2)
        .rposition(|f| f[0].abs() > threshold || f[1].abs() > threshold)
        .map_or(0, |i| i + 1)
}
```

### [STR-19] Décodage complet par la source

Décode tout un fichier par la source (Opus compris), pour un titre court.

`crates/blast-core/src/stream.rs` ligne 633

```rust
pub(crate) fn decode_all(path: &Path) -> Result<(Vec<f32>, u32), DecodeError> {
    let (mut src, rate, n) = Source::open(path)?;
    let mut out = Vec::with_capacity(n.unwrap_or(0) as usize * 2);
    while src.next(&mut out)? {}
    Ok((out, rate))
}
```


## OGG

Encodage Opus et Ogg Vorbis, titres dans le flux (blast-cast)

### [OGG-01] Constantes Ogg

Nom de l'encodeur dans les étiquettes, fréquence Opus (48 kHz), trame Opus de 20 ms (960 échantillons), page Ogg toutes les 5 trames (100 ms) pour garder une faible latence.

`crates/blast-cast/src/ogg_enc.rs` ligne 11

```rust
const VENDOR: &str = concat!("BLAST Broadcaster ", env!("CARGO_PKG_VERSION"));
```

### [OGG-02] Tampon de sortie

Reçoit les pages Ogg écrites par l'encodeur, vidé à chaque bloc.

`crates/blast-cast/src/ogg_enc.rs` ligne 17

```rust
#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);
```

### [OGG-03] Étiquettes du titre

Découpe « Artiste - Titre » en ARTIST et TITLE (sinon TITLE seul), sans caractère de contrôle, 512 caractères au plus.

`crates/blast-cast/src/ogg_enc.rs` ligne 42

```rust
pub fn song_tags(song: &str) -> Vec<(&'static str, String)> {
    let clean: String = song.chars().filter(|c| !c.is_control()).take(512).collect();
    let clean = clean.trim();
    if clean.is_empty() {
        return Vec::new();
    }
    match clean.split_once(" - ") {
        Some((a, t)) if !a.trim().is_empty() && !t.trim().is_empty() => vec![
            ("ARTIST", a.trim().to_string()),
            ("TITLE", t.trim().to_string()),
        ],
        _ => vec![("TITLE", clean.to_string())],
…
```

### [OGG-04] Numéro de flux

Numéro de série Ogg différent pour chaque flux chaîné, tiré de l'horloge au départ.

`crates/blast-cast/src/ogg_enc.rs` ligne 58

```rust
fn next_serial(serial: &mut u32) -> u32 {
    *serial = serial.wrapping_mul(1_103_515_245).wrapping_add(12_345) | 1;
    *serial
}
```

### [OGG-05] Séparation des canaux

Passe un bloc stéréo entrelacé en canaux séparés, ou en mono par moyenne.

`crates/blast-cast/src/ogg_enc.rs` ligne 70

```rust
fn split(interleaved: &[f32], mono: bool, planar: &mut [Vec<f32>]) {
    let frames = interleaved.as_chunks::<2>().0;
    if mono {
        planar[0].extend(frames.iter().map(|[l, r]| (l + r) * 0.5));
    } else {
        planar[0].extend(frames.iter().map(|[l, _]| *l));
        planar[1].extend(frames.iter().map(|[_, r]| *r));
    }
}
```

### [OGG-06] Encodeur Vorbis

Ogg Vorbis en débit moyen (ABR) ; à chaque titre, termine le flux et en ouvre un nouveau avec les nouvelles étiquettes (flux chaînés, lus par Icecast et les lecteurs).

`crates/blast-cast/src/ogg_enc.rs` ligne 81

```rust
pub struct VorbisStream {
    enc: Option<VorbisEncoder<Sink>>,
    sink: Sink,
    rate: u32,
    channels: u8,
    kbps: u32,
    serial: u32,
    planar: Vec<Vec<f32>>,
    out: Vec<u8>,
}
```

### [OGG-07] En-tête OpusHead

Paquet d'identification Opus (RFC 7845) : version, canaux, pré-saut, fréquence d'origine, gain nul, famille 0.

`crates/blast-cast/src/ogg_enc.rs` ligne 171

```rust
pub fn opus_head(channels: u8, pre_skip: u16, input_rate: u32) -> Vec<u8> {
    let mut h = b"OpusHead".to_vec();
    h.push(1);
    h.push(channels);
    h.extend_from_slice(&pre_skip.to_le_bytes());
    h.extend_from_slice(&input_rate.to_le_bytes());
    h.extend_from_slice(&0i16.to_le_bytes());
    h.push(0);
    h
}
```

### [OGG-08] Étiquettes OpusTags

Paquet de commentaires Opus : nom de l'encodeur, ARTIST et TITLE.

`crates/blast-cast/src/ogg_enc.rs` ligne 183

```rust
pub fn opus_tags(song: &str) -> Vec<u8> {
    let mut t = b"OpusTags".to_vec();
    t.extend_from_slice(&(VENDOR.len() as u32).to_le_bytes());
    t.extend_from_slice(VENDOR.as_bytes());
    let tags = song_tags(song);
    t.extend_from_slice(&(tags.len() as u32).to_le_bytes());
    for (k, v) in tags {
        let c = format!("{k}={v}");
        t.extend_from_slice(&(c.len() as u32).to_le_bytes());
        t.extend_from_slice(c.as_bytes());
    }
    t
…
```

### [OGG-09] Encodeur Opus

Rééchantillonne à 48 kHz si besoin (FFT), encode par trames de 20 ms, numérote les positions d'échantillons ; à chaque titre, ferme le flux sur la trame suivante et en ouvre un nouveau avec ses en-têtes.

`crates/blast-cast/src/ogg_enc.rs` ligne 198

```rust
pub struct OpusStream {
    enc: opus::Encoder,
    resampler: Option<FftFixedOut<f32>>,
    writer: PacketWriter<'static, Sink>,
    sink: Sink,
    channels: u8,
    input_rate: u32,
    pre_skip: u16,
    serial: u32,
    seed: u32,
    granule: u64,
    in_page: u32,
…
```


## RDS

Codeur RDS : RadioText et nom de station par TCP ou port série, texte simple ou UECP (blast-cast)

### [RDS-01] Longueurs RDS

Nom de station (PS) sur 8 caractères, RadioText sur 64.

`crates/blast-cast/src/rds.rs` ligne 9

```rust
pub const PS_LEN: usize = 8;
```

### [RDS-02] Protocole du codeur

Texte simple (lignes PS= et RT=) ou UECP (norme EBU SPB 490).

`crates/blast-cast/src/rds.rs` ligne 13

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RdsProtocol {
    Text,
    Uecp,
}
```

### [RDS-03] Liaison au codeur

Réseau TCP (adresse, port) ou port série (chemin, vitesse).

`crates/blast-cast/src/rds.rs` ligne 21

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdsTarget {
    Tcp { host: String, port: u16 },
    Serial { path: String, baud: u32 },
}
```

### [RDS-04] État du codeur

Connexion en cours, connecté, texte envoyé ou erreur.

`crates/blast-cast/src/rds.rs` ligne 28

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdsStatus {
    Connecting,
    Connected,
    Sent(String),
    Error(String),
}
```

### [RDS-05] Lettre simplifiée

Ramène une lettre accentuée ou un signe typographique à l'ASCII ; écarte les caractères de contrôle (retour à la ligne compris, pour qu'un titre ne puisse pas injecter de commande).

`crates/blast-cast/src/rds.rs` ligne 37

```rust
fn fold(c: char) -> Option<char> {
    Some(match c {
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'À' | 'Á' | 'Â' | 'Ä' | 'Ã' | 'Å' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
…
```

### [RDS-06] Texte ASCII

Texte replié en ASCII, espaces resserrés, coupé à la longueur voulue.

`crates/blast-cast/src/rds.rs` ligne 69

```rust
pub fn ascii_text(s: &str, max: usize) -> String {
    let mut out = String::with_capacity(max);
    let mut space = false;
    for c in s.chars().filter_map(fold) {
        if c == ' ' {
            if space || out.is_empty() {
                continue;
            }
            space = true;
        } else {
            space = false;
        }
…
```

### [RDS-07] Jeu de caractères RDS

Code d'une lettre dans la table RDS (lettres accentuées françaises comprises), sinon sa version ASCII.

`crates/blast-cast/src/rds.rs` ligne 90

```rust
fn rds_byte(c: char) -> Option<u8> {
    Some(match c {
        'á' => 0x80,
        'à' => 0x81,
        'é' => 0x82,
        'è' => 0x83,
        'í' => 0x84,
        'ì' => 0x85,
        'ó' => 0x86,
        'ò' => 0x87,
        'ú' => 0x88,
        'ù' => 0x89,
…
```

### [RDS-08] Texte RDS

Octets RDS d'un texte, espaces resserrés, coupé à la longueur voulue.

`crates/blast-cast/src/rds.rs` ligne 142

```rust
pub fn rds_text(s: &str, max: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(max);
    for c in s.chars() {
        if out.len() == max {
            break;
        }
        if let Some(b) = rds_byte(c) {
            if b == b' ' && (out.is_empty() || out.last() == Some(&b' ')) {
                continue;
            }
            out.push(b);
        }
…
```

### [RDS-09] CRC UECP

CRC-CCITT (polynôme 0x1021, départ 0xFFFF) inversé.

`crates/blast-cast/src/rds.rs` ligne 162

```rust
pub fn crc_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
…
```

### [RDS-10] Trame UECP

Adresse 0, séquence 0, longueur, message, CRC, avec bourrage des octets FD, FE et FF, entre les octets FE et FF.

`crates/blast-cast/src/rds.rs` ligne 178

```rust
pub fn uecp_frame(msg: &[u8]) -> Vec<u8> {
    let mut body = vec![0x00, 0x00, 0x00, msg.len() as u8];
    body.extend_from_slice(msg);
    let crc = crc_ccitt(&body);
    body.extend_from_slice(&crc.to_be_bytes());
    let mut out = Vec::with_capacity(body.len() + 4);
    out.push(0xFE);
    for b in body {
        match b {
            0xFD..=0xFF => out.extend_from_slice(&[0xFD, b - 0xFD]),
            _ => out.push(b),
        }
…
```

### [RDS-11] Message PS

Message UECP 0x02 : nom de station sur 8 caractères complétés d'espaces.

`crates/blast-cast/src/rds.rs` ligne 196

```rust
pub fn uecp_ps(ps: &str) -> Vec<u8> {
    let mut text = rds_text(ps, PS_LEN);
    text.resize(PS_LEN, b' ');
    let mut msg = vec![0x02, 0x00, 0x00];
    msg.extend_from_slice(&text);
    uecp_frame(&msg)
}
```

### [RDS-12] Message RadioText

Message UECP 0x0A : longueur, bit A/B qui bascule à chaque nouveau texte, texte sur 64 caractères au plus.

`crates/blast-cast/src/rds.rs` ligne 205

```rust
pub fn uecp_rt(rt: &str, toggle: bool) -> Vec<u8> {
    let text = rds_text(rt, RT_LEN);
    let mut msg = vec![0x0A, 0x00, 0x00, (text.len() + 1) as u8, u8::from(toggle)];
    msg.extend_from_slice(&text);
    uecp_frame(&msg)
}
```

### [RDS-13] Commandes texte

Lignes PS=… et RT=… terminées par CR LF, en ASCII.

`crates/blast-cast/src/rds.rs` ligne 213

```rust
pub fn text_commands(ps: &str, rt: &str) -> Vec<u8> {
    format!(
        "PS={}\r\nRT={}\r\n",
        ascii_text(ps, PS_LEN),
        ascii_text(rt, RT_LEN)
    )
    .into_bytes()
}
```

### [RDS-14] Modèle de RadioText

Remplace {artiste}, {titre}, {morceau} et {station} ; affiche la station quand aucun morceau ne passe.

`crates/blast-cast/src/rds.rs` ligne 223

```rust
pub fn render_radiotext(template: &str, artist: &str, title: &str, station: &str) -> String {
    let song = match (artist.trim(), title.trim()) {
        ("", t) => t.to_string(),
        (a, "") => a.to_string(),
        (a, t) => format!("{a} - {t}"),
    };
    let out = template
        .replace("{artiste}", artist.trim())
        .replace("{titre}", title.trim())
        .replace("{morceau}", &song)
        .replace("{station}", station.trim());
    let out = out.trim().trim_matches('-').trim();
…
```

### [RDS-15] Connexion au codeur

Ouvre la liaison TCP (délai de 4 s) ou série et y écrit les octets.

`crates/blast-cast/src/rds.rs` ligne 243

```rust
enum Link {
    Tcp(TcpStream),
    Serial(Box<dyn serialport::SerialPort>),
}
```

### [RDS-16] Textes en cours

PS et RadioText à tenir à jour sur le codeur.

`crates/blast-cast/src/rds.rs` ligne 280

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
struct Texts {
    ps: String,
    rt: String,
}
```

### [RDS-17] Envoi RDS

Fil d'envoi au codeur : reçoit les textes, s'arrête quand on le lâche.

`crates/blast-cast/src/rds.rs` ligne 287

```rust
pub struct RdsSender {
    tx: Sender<Option<(String, String)>>,
}
```

### [RDS-18] Rythme d'envoi

Renvoi des textes toutes les 60 s ; nouvel essai après une erreur, de 2 s jusqu'à 30 s.

`crates/blast-cast/src/rds.rs` ligne 314

```rust
const RESEND_EVERY: Duration = Duration::from_secs(60);
```

### [RDS-19] Encodage des textes

Octets à envoyer selon le protocole choisi.

`crates/blast-cast/src/rds.rs` ligne 318

```rust
fn encode(protocol: RdsProtocol, t: &Texts, toggle: bool) -> Vec<u8> {
    match protocol {
        RdsProtocol::Text => text_commands(&t.ps, &t.rt),
        RdsProtocol::Uecp => {
            let mut out = uecp_ps(&t.ps);
            out.extend(uecp_rt(&t.rt, toggle));
            out
        }
    }
}
```

### [RDS-20] Boucle d'envoi

Connecte, reconnecte après une coupure, envoie les textes à chaque changement et régulièrement, et remonte l'état.

`crates/blast-cast/src/rds.rs` ligne 346

```rust
fn run(
    target: RdsTarget,
    protocol: RdsProtocol,
    rx: Receiver<Option<(String, String)>>,
    status: impl Fn(RdsStatus),
) {
    let mut texts: Option<Texts> = None;
    let mut link: Option<Link> = None;
    let mut retry = Duration::from_secs(2);
    let mut next_try = Instant::now();
    let mut last_sent = Instant::now();
    let mut dirty = false;
…
```

### [RDS-21] Envoi d'essai

Ouvre la liaison et envoie une fois PS et RadioText (bouton Tester le RDS).

`crates/blast-cast/src/rds.rs` ligne 330

```rust
pub fn send_once(
    target: &RdsTarget,
    protocol: RdsProtocol,
    ps: &str,
    rt: &str,
) -> Result<(), String> {
    let mut link = Link::open(target)?;
    let t = Texts {
        ps: ps.to_string(),
        rt: rt.to_string(),
    };
    link.send(&encode(protocol, &t, true))
…
```


## AURA

Pilotage d'OBS par obs-websocket (blast-aura)

### [AURA-01] Réglages Aura

Logiciel visé (OBS ou LENS), adresse, port, connexion au démarrage et source texte « Now Playing ».

`crates/blast-aura/src/lib.rs` ligne 14

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuraSettings {
    pub host: String,
    pub port: u16,
    pub auto_connect: bool,
    pub now_playing_source: String,
    pub target: String,
}
```

### [AURA-02] Actions OBS élémentaires

Changer de scène, lancer ou arrêter stream et enregistrement, afficher une source, écrire un texte.

`crates/blast-aura/src/lib.rs` ligne 75

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum AuraAction {
    SetScene(String),
    StartStream,
    StopStream,
    StartRecord,
    StopRecord,
    SetSourceVisible {
        scene: String,
        source: String,
        visible: bool,
    },
…
```

### [AURA-03] Informations du logiciel

Nom (OBS, LENS…), versions du logiciel et d'obs-websocket, plateforme.

`crates/blast-aura/src/lib.rs` ligne 94

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ObsInfo {
    pub app: String,
    pub obs_version: String,
    pub websocket_version: String,
    pub platform: String,
}
```

### [AURA-04] Erreurs OBS

Connexion impossible, authentification refusée ou réponse inattendue.

`crates/blast-aura/src/lib.rs` ligne 103

```rust
#[derive(Debug)]
pub enum AuraError {
    Connect(String),
    Protocol(String),
    PasswordRequired,
    AuthFailed,
}
```

### [AURA-05] Authentification obs-websocket

SHA-256 du mot de passe et du sel, puis du défi, encodés en base64.

`crates/blast-aura/src/lib.rs` ligne 125

```rust
pub fn auth_response(password: &str, salt: &str, challenge: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD;
    let secret = b64.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
    b64.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}
```

### [AURA-06] Lecture d'un message

Lit le prochain message texte JSON de la WebSocket.

`crates/blast-aura/src/lib.rs` ligne 132

```rust
pub(crate) fn read_json(ws: &mut tungstenite::WebSocket<TcpStream>) -> Result<Value, AuraError> {
    loop {
        match ws.read() {
            Ok(Message::Text(t)) => {
                return serde_json::from_str(t.as_str())
                    .map_err(|e| AuraError::Protocol(e.to_string()))
            }
            Ok(Message::Close(frame)) => {
                let code: u16 = frame.as_ref().map(|f| f.code.into()).unwrap_or(0);
                return Err(if code == 4009 {
                    AuraError::AuthFailed
                } else {
…
```

### [AURA-07] Test de connexion OBS

Se connecte, s'authentifie et renvoie les versions.

`crates/blast-aura/src/lib.rs` ligne 157

```rust
pub fn test_connection(
    settings: &AuraSettings,
    password: Option<&str>,
) -> Result<ObsInfo, AuraError> {
    let addr = (settings.host.trim(), settings.port)
        .to_socket_addrs()
        .map_err(|e| AuraError::Connect(e.to_string()))?
        .next()
        .ok_or_else(|| AuraError::Connect("adresse inconnue".into()))?;
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4))
        .map_err(|e| AuraError::Connect(e.to_string()))?;
    stream
…
```

### [AURA-08] Abonnement aux événements

Masque de tous les événements obs-websocket (2047).

`crates/blast-aura/src/client.rs` ligne 19

```rust
const EVENTS_ALL: u32 = 2047;
```

### [AURA-09] Sources audio

Types de sources traités comme audio, ceux d'OBS et ceux de LENS (lens_audio_input, lens_audio_output).

`crates/blast-aura/src/client.rs` ligne 23

```rust
const AUDIO_KINDS: &[&str] = &[
    "lens_audio_input",
    "lens_audio_output",
    "pulse_input_capture",
    "pulse_output_capture",
    "pipewire-audio-capture-input",
    "pipewire-audio-capture-output",
    "alsa_input_capture",
    "jack_output_capture",
    "wasapi_input_capture",
    "wasapi_output_capture",
    "wasapi_process_output_capture",
…
```

### [AURA-10] Commandes OBS

Scène, stream, enregistrement, pause, replay, capture, volume, muet, texte et rafraîchissement.

`crates/blast-aura/src/client.rs` ligne 41

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ObsCommand {
    SetScene(String),
    ToggleStream,
    ToggleRecord,
    ToggleRecordPause,
    SaveReplay,
    Screenshot(PathBuf),
    SetVolume { input: String, mul: f32 },
    ToggleMute(String),
    SetText { source: String, text: String },
    Refresh,
…
```

### [AURA-11] Source audio OBS

Nom et type d'une source audio.

`crates/blast-aura/src/client.rs` ligne 56

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ObsInput {
    pub name: String,
    pub kind: String,
}
```

### [AURA-12] Événements OBS / LENS

Connexion (avec le nom du logiciel), scènes, stream, enregistrement, sources, volume, informations et erreurs.

`crates/blast-aura/src/client.rs` ligne 63

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ObsEvent {
    Connecting,
    Connected {
        app: String,
        obs_version: String,
        websocket_version: String,
    },
    Disconnected {
        reason: String,
        retrying: bool,
    },
…
```

### [AURA-13] Client OBS

Fil de connexion persistant, piloté par commandes, qui remonte des événements.

`crates/blast-aura/src/client.rs` ligne 103

```rust
pub struct AuraClient {
    commands: Sender<ObsCommand>,
    events: Receiver<ObsEvent>,
    stop: Arc<AtomicBool>,
}
```

### [AURA-14] Fin de session OBS

Arrêt demandé ou coupure.

`crates/blast-aura/src/client.rs` ligne 141

```rust
enum End {
    Stopped,
    Lost(String),
    Fatal(String),
}
```

### [AURA-15] Boucle de connexion

Se reconnecte avec un délai croissant de 2 à 30 secondes.

`crates/blast-aura/src/client.rs` ligne 148

```rust
fn run(
    settings: AuraSettings,
    password: Option<String>,
    commands: Receiver<ObsCommand>,
    events: Sender<ObsEvent>,
    stop: Arc<AtomicBool>,
) {
    let mut delay = Duration::from_secs(2);
    while !stop.load(Ordering::Relaxed) {
        let _ = events.send(ObsEvent::Connecting);
        let started = Instant::now();
        match session(&settings, password.as_deref(), &commands, &events, &stop) {
…
```

### [AURA-16] Lecture non bloquante

Reconnaît une attente sans données sur la socket.

`crates/blast-aura/src/client.rs` ligne 192

```rust
fn would_block(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(io) if matches!(io.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut))
}
```

### [AURA-17] Session OBS

État d'une connexion : requêtes en attente par requestId et sources suivies.

`crates/blast-aura/src/client.rs` ligne 197

```rust
struct Session<'a> {
    ws: WebSocket<TcpStream>,
    events: &'a Sender<ObsEvent>,
    seq: u64,
    current_scene: Option<String>,
    audio_inputs: HashSet<String>,
    pending_input: HashMap<String, String>,
}
```

### [AURA-18] Traitement de session

Envoi des requêtes, lecture des réponses et des événements, conversion en ObsEvent.

`crates/blast-aura/src/client.rs` ligne 207

```rust
impl Session<'_> {
    fn request(
        &mut self,
        kind: &str,
        id_prefix: &str,
        data: Value,
    ) -> Result<(), tungstenite::Error> {
        self.seq += 1;
        let id = format!("{id_prefix}#{}", self.seq);
        if let Some(name) = data["inputName"].as_str() {
            if matches!(id_prefix, "mute" | "vol") {
                self.pending_input.insert(id.clone(), name.to_string());
…
```

### [AURA-19] Poignée de main

Hello, Identify avec authentification et attente de Identified.

`crates/blast-aura/src/client.rs` ligne 440

```rust
fn handshake(settings: &AuraSettings, password: Option<&str>) -> Result<Handshake, AuraError> {
    let addr = (settings.host.trim(), settings.port)
        .to_socket_addrs()
        .map_err(|e| AuraError::Connect(e.to_string()))?
        .next()
        .ok_or_else(|| AuraError::Connect("adresse inconnue".into()))?;
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4))
        .map_err(|e| AuraError::Connect(e.to_string()))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| AuraError::Connect(e.to_string()))?;
    let (mut ws, _) = tungstenite::client(settings.url(), stream)
…
```

### [AURA-20] Session complète

Ouvre la WebSocket, s'identifie et fait tourner la session.

`crates/blast-aura/src/client.rs` ligne 495

```rust
fn session(
    settings: &AuraSettings,
    password: Option<&str>,
    commands: &Receiver<ObsCommand>,
    events: &Sender<ObsEvent>,
    stop: &AtomicBool,
) -> End {
    let (ws, (app, obs_version), websocket_version) = match handshake(settings, password) {
        Ok(v) => v,
        Err(e @ (AuraError::AuthFailed | AuraError::PasswordRequired)) => {
            return End::Fatal(e.to_string())
        }
…
```

### [AURA-21] Pause de la boucle OBS

Attente quand la socket non bloquante n'a rien à lire ; évite les lectures à délai, dont l'état est indéterminé sous Windows après expiration.

`crates/blast-aura/src/client.rs` ligne 21

```rust
const IDLE: Duration = Duration::from_millis(15);
```

### [AURA-22] Logiciels pilotables

OBS Studio (port 4455) et Black-Lab LENS (port 4456).

`crates/blast-aura/src/lib.rs` ligne 25

```rust
pub const AURA_TARGETS: &[(&str, &str, u16)] = &[
    ("obs", "OBS Studio", 4455),
    ("lens", "Black-Lab LENS", 4456),
];
```

### [AURA-23] Reconnaissance du logiciel

Lit la réponse GetVersion : application et applicationVersion (LENS) ou obsVersion (OBS), texte borné.

`crates/blast-aura/src/lib.rs` ligne 57

```rust
pub fn identify_app(data: &Value, fallback: &str) -> (String, String) {
    let app = match data["application"].as_str().map(str::trim) {
        Some(a) if a.to_ascii_uppercase().contains("LENS") => "LENS".to_string(),
        Some(a) if !a.is_empty() => a.chars().take(24).collect(),
        _ if data["obsVersion"].is_string() => "OBS".to_string(),
        _ => fallback.to_string(),
    };
    let version = data["applicationVersion"]
        .as_str()
        .or(data["obsVersion"].as_str())
        .unwrap_or("?")
        .chars()
…
```

### [AURA-24] Résultat de la poignée de main

WebSocket ouvert, logiciel et version, version d'obs-websocket.

`crates/blast-aura/src/client.rs` ligne 437

```rust
type Handshake = (WebSocket<TcpStream>, (String, String), String);
```


## LIB

Bibliothèque SQLite, historique et règles de séparation (blast-library)

### [LIB-01] Version du schéma

Numéro de version de la base (2 : type des passages et des titres), enregistré dans la table meta.

`crates/blast-library/src/sqlite.rs` ligne 10

```rust
const SCHEMA_VERSION: i64 = 4;
```

### [LIB-02] Schéma SQLite

Tables tracks, historique_diffusion et meta, avec leurs index.

`crates/blast-library/src/sqlite.rs` ligne 13

```rust
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

### [LIB-03] Titre en bibliothèque

Chemin, titre, artiste, album, genre, année, durée et type enregistrés.

`crates/blast-library/src/lib.rs` ligne 72

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrackMeta {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i32>,
    pub duration: Option<f64>,
    pub kind: Kind,
    pub bpm: Option<f32>,
    pub mtime: Option<i64>,
…
```

### [LIB-04] Règles de séparation

Activation et délais minimaux entre deux passages d'un même artiste ou d'un même titre.

`crates/blast-library/src/lib.rs` ligne 114

```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeparationRules {
    pub enabled: bool,
    pub artist_minutes: u32,
    pub title_minutes: u32,
}
```

### [LIB-05] Règle enfreinte

Artiste ou titre passé trop récemment, avec le délai restant ; décrite en français pour la playlist.

`crates/blast-library/src/lib.rs` ligne 133

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum Violation {
    Title { minutes_ago: u32, limit: u32 },
    Artist { minutes_ago: u32, limit: u32 },
}
```

### [LIB-06] Ligne d'historique

Un passage : début, type, titre, artiste, durée diffusée, diffusion en direct et auditeurs.

`crates/blast-library/src/lib.rs` ligne 154

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HistoryRow {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub kind: Kind,
    pub started_at: i64,
    pub duration_played: Option<f64>,
    pub on_air: bool,
    pub listeners: Option<u32>,
}
```

### [LIB-07] Statistiques

Nombre de titres connus et de passages enregistrés.

`crates/blast-library/src/lib.rs` ligne 168

```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LibraryStats {
    pub tracks: i64,
    pub plays: i64,
}
```

### [LIB-08] Base SQLite

Implémentation SQLite de l'interface de stockage, en mode WAL : titres connus et historique de diffusion.

`crates/blast-library/src/sqlite.rs` ligne 64

```rust
pub struct SqliteStore {
    conn: Connection,
    label: String,
}
```

### [LIB-09] Ouverture de la base

Ouvre ou crée la base et applique le schéma.

`crates/blast-library/src/sqlite.rs` ligne 71

```rust
pub fn open(path: &Path) -> Result<Self, StoreError> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let conn = Connection::open(path).map_err(err)?;
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(err)?;
    conn.busy_timeout(std::time::Duration::from_secs(3))
        .map_err(err)?;
    Self::init(conn, format!("SQLite ({})", path.display()))
}
```

### [LIB-10] Enregistrement des titres

Ajoute ou met à jour les titres scannés.

`crates/blast-library/src/sqlite.rs` ligne 185

```rust
fn upsert_tracks(&mut self, tracks: &[TrackMeta], now: i64) -> Result<usize, StoreError> {
    let tx = self.conn.transaction().map_err(err)?;
    {
        let mut st = tx
            .prepare_cached(
                "INSERT INTO tracks(path, title, artist, album, genre, year, duration, kind, bpm, mtime, added_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(path) DO UPDATE SET
                    title = excluded.title, artist = excluded.artist, album = excluded.album,
                    genre = excluded.genre, year = excluded.year, duration = excluded.duration,
                    kind = excluded.kind, bpm = COALESCE(excluded.bpm, tracks.bpm),
                    mtime = COALESCE(excluded.mtime, tracks.mtime)",
…
```

### [LIB-11] Début de passage

Inscrit un passage dans historique_diffusion et renvoie son identifiant.

`crates/blast-library/src/sqlite.rs` ligne 221

```rust
fn record_play(&mut self, p: &NewPlay) -> Result<i64, StoreError> {
    let track_id: Option<i64> = self
        .conn
        .query_row(
            "SELECT id FROM tracks WHERE path = ?1",
            params![p.path],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    self.conn
        .execute(
…
```

### [LIB-12] Fin de passage

Enregistre la durée réellement écoutée.

`crates/blast-library/src/sqlite.rs` ligne 260

```rust
fn finish_play(&mut self, id: i64, duration_played: f64) -> Result<(), StoreError> {
    self.conn
        .execute(
            "UPDATE historique_diffusion SET duration_played = ?2 WHERE id = ?1",
            params![id, duration_played],
        )
        .map_err(err)?;
    Ok(())
}
```

### [LIB-13] Recherche des derniers passages en SQL

Dernier passage d'un titre ou d'un artiste depuis une date, morceaux seulement, par requêtes indexées.

`crates/blast-library/src/sqlite.rs` ligne 148

```rust
impl PlayLookup for SqliteStore {
    fn last_title_play(
        &self,
        path: &str,
        title: &str,
        artist: &str,
        since: i64,
    ) -> Result<Option<i64>, StoreError> {
        self.conn
            .query_row(
                "SELECT MAX(started_at) FROM historique_diffusion
                 WHERE started_at >= ?1 AND kind = 'morceau'
…
```

### [LIB-14] Derniers passages *(retiré)*

Renvoyait les derniers passages ; remplacé par les tampons mémoire [LIB-36].

### [LIB-15] Passages sur une période

Renvoie les passages entre deux instants, éventuellement d'une seule catégorie.

`crates/blast-library/src/sqlite.rs` ligne 271

```rust
fn history_between(
    &self,
    from: i64,
    to: i64,
    kind: Option<Kind>,
    limit: u32,
) -> Result<Vec<HistoryRow>, StoreError> {
    let mut st = self
        .conn
        .prepare_cached(
            "SELECT id, path, title, artist, kind, started_at, duration_played, on_air, listeners
             FROM historique_diffusion
…
```

### [LIB-16] Purge

Supprime les passages plus anciens qu'une date.

`crates/blast-library/src/sqlite.rs` ligne 294

```rust
fn purge_older_than(&mut self, cutoff: i64) -> Result<usize, StoreError> {
    self.conn
        .execute(
            "DELETE FROM historique_diffusion WHERE started_at < ?1",
            params![cutoff],
        )
        .map_err(err)
}
```

### [LIB-17] Effacement

Vide tout l'historique.

`crates/blast-library/src/sqlite.rs` ligne 304

```rust
fn clear_history(&mut self) -> Result<usize, StoreError> {
    self.conn
        .execute("DELETE FROM historique_diffusion", [])
        .map_err(err)
}
```

### [LIB-18] Calcul des statistiques

Compte les titres et les passages.

`crates/blast-library/src/sqlite.rs` ligne 436

```rust
fn stats(&self) -> Result<LibraryStats, StoreError> {
    let count = |sql: &str| self.conn.query_row(sql, [], |r| r.get(0)).map_err(err);
    Ok(LibraryStats {
        tracks: count("SELECT COUNT(*) FROM tracks")?,
        plays: count("SELECT COUNT(*) FROM historique_diffusion")?,
    })
}
```

### [LIB-19] Champ CSV

Met un champ entre guillemets si nécessaire.

`crates/blast-library/src/lib.rs` ligne 262

```rust
fn csv_field(s: &str) -> String {
    if s.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
```

### [LIB-20] Export CSV

Produit l'historique au format CSV avec le type et des dates lisibles.

`crates/blast-library/src/lib.rs` ligne 271

```rust
pub fn history_csv(rows: &[HistoryRow], format_time: impl Fn(i64) -> String) -> String {
    let mut out = String::from(
        "\u{feff}date;type;artiste;titre;duree_diffusee_s;antenne;auditeurs;fichier\r\n",
    );
    for r in rows.iter().rev() {
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{}\r\n",
            format_time(r.started_at),
            r.kind.as_str(),
            csv_field(&r.artist),
            csv_field(&r.title),
            r.duration_played
…
```

### [LIB-21] Type de passage

Morceau, jingle ou pub ; morceau par défaut.

`crates/blast-library/src/lib.rs` ligne 30

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Morceau,
    Jingle,
    Pub,
}
```

### [LIB-22] Erreur de stockage

Erreur d'une base, quelle qu'elle soit, décrite en texte.

`crates/blast-library/src/lib.rs` ligne 60

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);
```

### [LIB-23] Nouveau passage

Ce qu'on enregistre au début d'un passage : fichier, titre, artiste, type, heure, diffusion en direct et auditeurs.

`crates/blast-library/src/lib.rs` ligne 102

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct NewPlay {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub kind: Kind,
    pub started_at: i64,
    pub on_air: bool,
    pub listeners: Option<u32>,
}
```

### [LIB-24] Recherche des derniers passages

Ce que les règles de séparation demandent à une source : dernier passage d'un titre, dernier passage d'un artiste.

`crates/blast-library/src/lib.rs` ligne 175

```rust
pub trait PlayLookup {
    fn last_title_play(
        &self,
        path: &str,
        title: &str,
        artist: &str,
        since: i64,
    ) -> Result<Option<i64>, StoreError>;

    fn last_artist_play(&self, artist: &str, since: i64) -> Result<Option<i64>, StoreError>;
}
```

### [LIB-25] Interface de stockage

Opérations attendues d'une base d'historique ; SQLite aujourd'hui, MariaDB ou MySQL pourront s'y brancher.

`crates/blast-library/src/lib.rs` ligne 188

```rust
pub trait HistoryStore: PlayLookup + Send {
    fn backend(&self) -> String;
    fn upsert_tracks(&mut self, tracks: &[TrackMeta], now: i64) -> Result<usize, StoreError>;
    fn record_play(&mut self, play: &NewPlay) -> Result<i64, StoreError>;
    fn finish_play(&mut self, id: i64, duration_played: f64) -> Result<(), StoreError>;
    fn history_between(
        &self,
        from: i64,
        to: i64,
        kind: Option<Kind>,
        limit: u32,
    ) -> Result<Vec<HistoryRow>, StoreError>;
…
```

### [LIB-26] Application des règles

Vérifie titre puis artiste sur n'importe quelle source (tampons mémoire ou base).

`crates/blast-library/src/lib.rs` ligne 223

```rust
pub fn check_rules<L: PlayLookup + ?Sized>(
    source: &L,
    path: &str,
    title: &str,
    artist: &str,
    now: i64,
    rules: &SeparationRules,
) -> Result<Option<Violation>, StoreError> {
    if !rules.enabled {
        return Ok(None);
    }
    let ago = |t: i64| ((now - t).max(0) / 60) as u32;
…
```

### [LIB-27] Index de la version 2

Index par type et par date de l'historique, et par type des titres.

`crates/blast-library/src/sqlite.rs` ligne 54

```rust
const INDEXES_V2: &str = "
CREATE INDEX IF NOT EXISTS idx_hist_kind ON historique_diffusion(kind, started_at);
```

### [LIB-28] Migration

Ajoute la colonne type aux bases de version 1, sans perte de données.

`crates/blast-library/src/sqlite.rs` ligne 107

```rust
fn migrate(conn: &Connection) -> Result<(), rusqlite::Error> {
    let columns = [
        ("tracks", "kind", "TEXT NOT NULL DEFAULT 'morceau'"),
        (
            "historique_diffusion",
            "kind",
            "TEXT NOT NULL DEFAULT 'morceau'",
        ),
        ("tracks", "bpm", "REAL"),
        ("tracks", "mtime", "INTEGER"),
        ("tracks", "kind_override", "TEXT"),
    ];
…
```

### [LIB-29] Tampon circulaire

Passages les plus récents en premier ; sait s'il contient tout l'historique ou seulement sa fin.

`crates/blast-library/src/cache.rs` ligne 5

```rust
#[derive(Debug, Clone)]
struct Ring {
    rows: VecDeque<HistoryRow>,
    complete: bool,
}
```

### [LIB-30] Tampons mémoire

Tampon global et un tampon par catégorie, de même taille.

`crates/blast-library/src/cache.rs` ligne 33

```rust
#[derive(Debug, Clone)]
pub struct HistoryCache {
    cap: usize,
    all: Ring,
    by_kind: [Ring; 3],
}
```

### [LIB-31] Pré-remplissage

Charge un tampon depuis la base au démarrage.

`crates/blast-library/src/cache.rs` ligne 55

```rust
pub fn prefill(&mut self, kind: Option<Kind>, newest_first: Vec<HistoryRow>) {
    let ring = match kind {
        None => &mut self.all,
        Some(k) => &mut self.by_kind[k.index()],
    };
    ring.complete = newest_first.len() < self.cap;
    ring.rows = newest_first.into_iter().take(self.cap).collect();
}
```

### [LIB-32] Ajout d'un passage

Met à jour le tampon global et celui de la catégorie.

`crates/blast-library/src/cache.rs` ligne 65

```rust
pub fn push(&mut self, row: HistoryRow) {
    let k = row.kind.index();
    self.by_kind[k].push(row.clone(), self.cap);
    self.all.push(row, self.cap);
}
```

### [LIB-33] Durée d'un passage

Complète la durée diffusée dans tous les tampons.

`crates/blast-library/src/cache.rs` ligne 72

```rust
pub fn finish(&mut self, id: i64, duration_played: f64) {
    for ring in std::iter::once(&mut self.all).chain(self.by_kind.iter_mut()) {
        if let Some(r) = ring.rows.iter_mut().find(|r| r.id == id) {
            r.duration_played = Some(duration_played);
        }
    }
}
```

### [LIB-34] Couverture

Indique si les tampons contiennent tout ce qui s'est passé depuis une date.

`crates/blast-library/src/cache.rs` ligne 88

```rust
pub fn covers(&self, kind: Kind, since: i64) -> bool {
    self.by_kind[kind.index()].covers(since)
}
```

### [LIB-35] Recherche en mémoire

Dernier passage d'un titre ou d'un artiste dans le tampon des morceaux, sans requête.

`crates/blast-library/src/cache.rs` ligne 111

```rust
impl PlayLookup for HistoryCache {
    fn last_title_play(
        &self,
        path: &str,
        title: &str,
        artist: &str,
        since: i64,
    ) -> Result<Option<i64>, StoreError> {
        Ok(self
            .songs(since)
            .find(|r| {
                r.path == path
…
```

### [LIB-36] Historique

Base et tampons mémoire réunis derrière un point d'entrée unique.

`crates/blast-library/src/history.rs` ligne 9

```rust
pub struct History {
    store: Box<dyn HistoryStore>,
    cache: HistoryCache,
    offline_id: i64,
    store_lookups: Cell<u64>,
}
```

### [LIB-37] Ouverture de l'historique

Ouvre l'historique sur une base et pré-remplit les tampons ; la taille se change à chaud.

`crates/blast-library/src/history.rs` ligne 18

```rust
pub fn new(store: Box<dyn HistoryStore>, capacity: usize) -> Result<Self, StoreError> {
    let mut h = Self {
        store,
        cache: HistoryCache::new(capacity),
        offline_id: 0,
        store_lookups: Cell::new(0),
    };
    h.reload()?;
    Ok(h)
}
```

### [LIB-38] Enregistrement d'un passage

Écrit en base et dans les tampons ; si la base échoue, le passage reste en mémoire avec un identifiant provisoire.

`crates/blast-library/src/history.rs` ligne 91

```rust
pub fn record(&mut self, play: NewPlay) -> (i64, Option<StoreError>) {
    let (id, error) = match self.store.record_play(&play) {
        Ok(id) => (id, None),
        Err(e) => {
            self.offline_id -= 1;
            (self.offline_id, Some(e))
        }
    };
    self.cache.push(HistoryRow {
        id,
        path: play.path,
        title: play.title,
…
```

### [LIB-39] Règles de séparation

En mémoire quand les tampons couvrent la fenêtre des règles, sinon en base (règles de plusieurs jours).

`crates/blast-library/src/history.rs` ligne 123

```rust
pub fn check(
    &self,
    path: &str,
    title: &str,
    artist: &str,
    now: i64,
    rules: &SeparationRules,
) -> Result<Option<Violation>, StoreError> {
    if !self.store.shared() && self.cache.covers(Kind::Morceau, now - rules_window(rules)) {
        check_rules(&self.cache, path, title, artist, now, rules)
    } else {
        self.store_lookups.set(self.store_lookups.get() + 1);
…
```

### [LIB-40] Historique pour l'export

Lit dans la base tout l'historique d'une période et d'une catégorie, sans limite.

`crates/blast-library/src/history.rs` ligne 148

```rust
pub fn between(
    &self,
    from: i64,
    to: i64,
    kind: Option<Kind>,
) -> Result<Vec<HistoryRow>, StoreError> {
    self.store.history_between(from, to, kind, u32::MAX)
}
```

### [LIB-41] Titre de la bibliothèque

Ce que les grilles savent d'un titre : tags, BPM, durée, type, nombre de passages et dernier passage.

`crates/blast-library/src/lib.rs` ligne 87

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LibraryTrack {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub genre: String,
    pub year: Option<i32>,
    pub bpm: Option<f32>,
    pub duration: Option<f64>,
    pub kind: Kind,
    pub play_count: i64,
    pub last_played: Option<i64>,
…
```

### [LIB-42] Liste des titres

Tous les titres connus de la base, pour les grilles.

`crates/blast-library/src/sqlite.rs` ligne 311

```rust
fn tracks(&self) -> Result<Vec<LibraryTrack>, StoreError> {
    let mut st = self
        .conn
        .prepare_cached(
            "SELECT path, title, artist, genre, year, bpm, duration, COALESCE(kind_override, kind),
                    play_count, last_played
             FROM tracks ORDER BY path",
        )
        .map_err(err)?;
    let rows = st
        .query_map([], |r| {
            let kind: String = r.get(7)?;
…
```

### [LIB-43] Dates de modification

Date de modification enregistrée pour chaque fichier, pour ne relire que ce qui a changé.

`crates/blast-library/src/sqlite.rs` ligne 341

```rust
fn track_mtimes(&self) -> Result<std::collections::HashMap<String, i64>, StoreError> {
    let mut st = self
        .conn
        .prepare_cached("SELECT path, mtime FROM tracks WHERE mtime IS NOT NULL")
        .map_err(err)?;
    let rows = st
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}
```

### [LIB-44] Taille du planning

7 jours de 24 heures.

`crates/blast-library/src/rotation.rs` ligne 7

```rust
pub const SCHEDULE_SLOTS: usize = 7 * 24;
```

### [LIB-45] Plafond d'ancienneté

Au-delà d'une semaine sans passage, tous les titres ont le même poids.

`crates/blast-library/src/rotation.rs` ligne 9

```rust
const STALE_HOURS: f64 = 168.0;
```

### [LIB-46] Règles d'une catégorie

Types, mots de genre, années, BPM, dossiers et playlists M3U ; un critère vide n'impose rien, une année ou un BPM à 0 non plus.

`crates/blast-library/src/rotation.rs` ligne 12

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CategoryRule {
    pub kinds: Vec<Kind>,
    pub genres: Vec<String>,
    pub year_min: Option<i32>,
    pub year_max: Option<i32>,
    pub bpm_min: Option<f32>,
    pub bpm_max: Option<f32>,
    pub folders: Vec<String>,
    pub playlists: Vec<String>,
    pub genres_out: Vec<String>,
…
```

### [LIB-47] Correspondance

Un titre entre dans la catégorie s'il remplit tous les critères renseignés ; sans année ou sans BPM, il ne passe pas un filtre d'année ou de BPM.

`crates/blast-library/src/rotation.rs` ligne 62

```rust
pub fn matches(&self, t: &LibraryTrack) -> bool {
    if !self.kinds.is_empty() && !self.kinds.contains(&t.kind) {
        return false;
    }
    if !self.genres.is_empty() && !words_hit(&self.genres, &t.genre) {
        return false;
    }
    if words_hit(&self.genres_out, &t.genre) || words_hit(&self.artists_out, &t.artist) {
        return false;
    }
    let secs = |v: Option<f64>| v.filter(|s| *s > 0.0);
    if !in_range(t.duration, secs(self.duration_min), secs(self.duration_max)) {
…
```

### [LIB-48] Catégorie de grille

Nom, couleur et règles.

`crates/blast-library/src/rotation.rs` ligne 122

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RotationCategory {
    pub id: String,
    pub name: String,
    pub color: String,
    pub rule: CategoryRule,
}
```

### [LIB-49] Grille

Nom, couleur et suite ordonnée de catégories, jouée en boucle.

`crates/blast-library/src/rotation.rs` ligne 132

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clock {
    pub id: String,
    pub name: String,
    pub color: String,
    pub slots: Vec<String>,
    pub on_hour: bool,
    pub hour_jingle: String,
}
```

### [LIB-50] Grilles et planning

Catégories, grilles, émissions, contenu de chaque heure de la semaine (grille ou émission) et grille hors planning.

`crates/blast-library/src/rotation.rs` ligne 156

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rotation {
    pub categories: Vec<RotationCategory>,
    pub clocks: Vec<Clock>,
    pub programs: Vec<Program>,
    pub schedule: Vec<String>,
    pub default_clock: Option<String>,
}
```

### [LIB-51] Validation des grilles

Noms présents, identifiants uniques, aucune référence à une catégorie ou une grille supprimée.

`crates/blast-library/src/rotation.rs` ligne 219

```rust
pub fn validate(&self) -> Result<(), String> {
    let mut ids = std::collections::HashSet::new();
    for c in &self.categories {
        if c.name.trim().is_empty() {
            return Err("Chaque catégorie doit avoir un nom.".into());
        }
        if c.id.is_empty() || !ids.insert(c.id.as_str()) {
            return Err(format!(
                "Identifiant de catégorie invalide : « {} ».",
                c.name
            ));
        }
…
```

### [LIB-52] Contenu d'une heure

Grille ou émission du planning pour un jour et une heure, sinon grille hors planning ; une grille sans case est ignorée.

`crates/blast-library/src/rotation.rs` ligne 270

```rust
pub fn scheduled(rotation: &Rotation, weekday: usize, hour: usize) -> Option<Scheduled<'_>> {
    let slot = weekday.min(6) * 24 + hour.min(23);
    if let Some(id) = rotation.schedule.get(slot).filter(|id| !id.is_empty()) {
        if let Some(p) = rotation.program(id) {
            return Some(Scheduled::Program(p));
        }
        if let Some(c) = rotation.clock(id).filter(|c| !c.slots.is_empty()) {
            return Some(Scheduled::Clock(c));
        }
    }
    default_clock(rotation).map(Scheduled::Clock)
}
```

### [LIB-53] Poids d'un titre

Heures écoulées depuis le dernier passage (une semaine au plus), plus un : un titre oublié pèse beaucoup plus qu'un titre récent.

`crates/blast-library/src/rotation.rs` ligne 293

```rust
pub fn weight(t: &LibraryTrack, now: i64) -> f64 {
    let hours = t
        .last_played
        .map_or(STALE_HOURS, |at| (now - at).max(0) as f64 / 3600.0);
    hours.min(STALE_HOURS) + 1.0
}
```

### [LIB-54] Tirage pondéré

Choisit un titre au hasard proportionnellement à son poids.

`crates/blast-library/src/rotation.rs` ligne 301

```rust
pub fn pick_weighted<'a>(
    candidates: &[&'a LibraryTrack],
    now: i64,
    roll: f64,
) -> Option<&'a LibraryTrack> {
    let total: f64 = candidates.iter().map(|t| weight(t, now)).sum();
    if candidates.is_empty() || total <= 0.0 {
        return None;
    }
    let mut target = roll.clamp(0.0, 0.999_999) * total;
    for t in candidates {
        target -= weight(t, now);
…
```

### [LIB-56] Contenu des playlists

Pour chaque playlist M3U (clé normalisée), l'ensemble des chemins normalisés qu'elle contient.

`crates/blast-library/src/rotation.rs` ligne 39

```rust
pub type PlaylistSets = HashMap<String, HashSet<String>>;
```

### [LIB-57] Clé de chemin

Chemin normalisé pour comparer : barres obliques, minuscules, sans barre finale.

`crates/blast-library/src/rotation.rs` ligne 42

```rust
pub fn path_key(p: &str) -> String {
    norm_path(p)
}
```

### [LIB-58] Correspondance avec playlists

Applique les règles d'une catégorie, puis exige que le titre figure dans l'une de ses playlists M3U s'il y en a.

`crates/blast-library/src/rotation.rs` ligne 106

```rust
pub fn matches_with(&self, t: &LibraryTrack, lists: &PlaylistSets) -> bool {
    if !self.matches(t) {
        return false;
    }
    if self.playlists.is_empty() {
        return true;
    }
    let key = norm_path(&t.path);
    self.playlists
        .iter()
        .filter_map(|p| lists.get(&norm_path(p)))
        .any(|set| set.contains(&key))
…
```

### [LIB-59] Émission

Nom, couleur et fichier M3U d'une émission à placer dans le planning.

`crates/blast-library/src/rotation.rs` ligne 144

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub color: String,
    pub path: String,
    pub on_hour: bool,
    pub hour_jingle: String,
}
```

### [LIB-60] Contenu programmé

Une heure du planning contient une grille ou une émission.

`crates/blast-library/src/rotation.rs` ligne 167

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scheduled<'a> {
    Clock(&'a Clock),
    Program(&'a Program),
}
```

### [LIB-61] Playlists utilisées

Liste sans doublon des fichiers M3U cités par les catégories et les émissions.

`crates/blast-library/src/rotation.rs` ligne 205

```rust
pub fn playlist_paths(&self) -> Vec<String> {
    let mut out: Vec<String> = self
        .categories
        .iter()
        .flat_map(|c| c.rule.playlists.iter().cloned())
        .chain(self.programs.iter().map(|p| p.path.clone()))
        .filter(|p| !p.trim().is_empty())
        .collect();
    out.sort();
    out.dedup();
    out
}
```

### [LIB-62] Grille hors planning

Grille utilisée pour les heures vides du planning et après la fin d'une émission ; ignorée si elle n'a aucune case.

`crates/blast-library/src/rotation.rs` ligne 284

```rust
pub fn default_clock(rotation: &Rotation) -> Option<&Clock> {
    rotation
        .default_clock
        .as_deref()
        .and_then(|id| rotation.clock(id))
        .filter(|c| !c.slots.is_empty())
}
```

### [LIB-63] Recherche de mots

Vrai si la valeur contient l'un des mots de la liste, sans tenir compte de la casse ; sert aux genres voulus et aux exclusions.

`crates/blast-library/src/rotation.rs` ligne 31

```rust
fn words_hit(list: &[String], value: &str) -> bool {
    let value = value.to_lowercase();
    list.iter()
        .map(|w| w.trim().to_lowercase())
        .any(|w| !w.is_empty() && value.contains(&w))
}
```

### [LIB-64] Temps de repos

Vrai si le titre n'a jamais été joué ou l'a été il y a au moins le nombre d'heures de repos de la catégorie.

`crates/blast-library/src/rotation.rs` ligne 98

```rust
pub fn rested(&self, t: &LibraryTrack, now: i64) -> bool {
    match (self.rest_hours.filter(|h| *h > 0.0), t.last_played) {
        (Some(h), Some(at)) => (now - at) as f64 >= h * 3600.0,
        _ => true,
    }
}
```

### [LIB-65] Départ à l'heure pile

Pour une grille ou une émission du planning : rend le chemin du jingle de l'heure (éventuellement vide) si elle démarre à l'heure pile, sinon rien.

`crates/blast-library/src/rotation.rs` ligne 182

```rust
pub fn on_hour(&self) -> Option<&str> {
    let (on, jingle) = match self {
        Scheduled::Clock(c) => (c.on_hour, &c.hour_jingle),
        Scheduled::Program(p) => (p.on_hour, &p.hour_jingle),
    };
    on.then_some(jingle.trim())
}
```

### [LIB-66] Empreinte d'un chemin

Hachage FNV-1a 64 bits d'un chemin de fichier : clé d'unicité des titres et des diffusions dans MariaDB, où un chemin TEXT ne peut pas être indexé en entier.

`crates/blast-library/src/lib.rs` ligne 20

```rust
pub fn path_hash(path: &str) -> i64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h as i64
}
```

### [LIB-67] Correction du type (SQLite)

Enregistre ou efface le type forcé d'un titre (créé s'il est inconnu) et met le type effectif sur ses diffusions passées.

`crates/blast-library/src/sqlite.rs` ligne 353

```rust
fn set_kind(
    &mut self,
    path: &str,
    kind: Option<Kind>,
    effective: Kind,
    now: i64,
) -> Result<(), StoreError> {
    let tx = self.conn.transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO tracks(path, kind, kind_override, added_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(path) DO UPDATE SET kind_override = excluded.kind_override",
        params![path, effective.as_str(), kind.map(Kind::as_str), now],
…
```

### [LIB-68] Types forcés (SQLite)

Rend les titres dont le type a été corrigé à la main, avec ce type.

`crates/blast-library/src/sqlite.rs` ligne 376

```rust
fn kind_overrides(&self) -> Result<std::collections::HashMap<String, Kind>, StoreError> {
    let mut st = self
        .conn
        .prepare_cached(
            "SELECT path, kind_override FROM tracks WHERE kind_override IS NOT NULL",
        )
        .map_err(err)?;
    let rows = st
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(err)?;
    let mut out = std::collections::HashMap::new();
    for r in rows {
…
```

### [LIB-69] Import de diffusions (SQLite)

Ajoute des diffusions venant d'une autre base en ignorant celles déjà présentes (même fichier, même heure de départ).

`crates/blast-library/src/sqlite.rs` ligne 397

```rust
fn import_plays(&mut self, rows: &[HistoryRow]) -> Result<usize, StoreError> {
    let tx = self.conn.transaction().map_err(err)?;
    let mut added = 0;
    {
        let mut exists = tx
            .prepare_cached(
                "SELECT 1 FROM historique_diffusion WHERE path = ?1 AND started_at = ?2",
            )
            .map_err(err)?;
        let mut insert = tx
            .prepare_cached(
                "INSERT INTO historique_diffusion(path, title, artist, kind, started_at, duration_played, on_air, listeners)
…
```

### [LIB-70] Version du schéma MariaDB

Numéro de version du schéma, écrit dans blast_meta.

`crates/blast-library/src/mysql_store.rs` ligne 13

```rust
const SCHEMA_VERSION: &str = "1";
```

### [LIB-71] Tables MariaDB

blast_meta, tracks et historique_diffusion en InnoDB utf8mb4 (comparaisons sans tenir compte de la casse), créées si elles manquent ; unicité par empreinte de chemin et par diffusion.

`crates/blast-library/src/mysql_store.rs` ligne 16

```rust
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
…
```

### [LIB-72] Script de création

Script SQL livré avec BLAST pour créer la base et l'utilisateur, affiché et copié depuis les réglages.

`crates/blast-library/src/mysql_store.rs` ligne 60

```rust
pub const MYSQL_SCRIPT: &str = include_str!("../sql/mariadb.sql");
```

### [LIB-73] Paramètres de connexion MariaDB

Serveur, port, base, utilisateur, mot de passe, TLS et acceptation d'un certificat auto-signé.

`crates/blast-library/src/mysql_store.rs` ligne 63

```rust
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
```

### [LIB-74] Magasin MariaDB / MySQL

Connexion unique sous RefCell (le magasin n'est utilisé que par le contrôleur), libellé, version du serveur et drapeau de connexion rompue.

`crates/blast-library/src/mysql_store.rs` ligne 84

```rust
pub struct MysqlStore {
    conn: RefCell<Conn>,
    label: String,
    version: String,
    broken: Cell<bool>,
}
```

### [LIB-75] Coupe d'un texte

Tronque un texte au nombre de caractères de sa colonne pour ne pas être refusé en mode strict.

`crates/blast-library/src/mysql_store.rs` ligne 92

```rust
fn cut(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}
```

### [LIB-76] Connexion MariaDB

Ouvre la connexion TCP (délais de connexion, lecture et écriture bornés, TLS rustls en option), crée les tables manquantes et lit la version du serveur.

`crates/blast-library/src/mysql_store.rs` ligne 98

```rust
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
…
```

### [LIB-77] Message d'erreur MariaDB

Traduit les erreurs courantes (accès refusé, base absente, droits insuffisants, TLS) en message compréhensible.

`crates/blast-library/src/mysql_store.rs` ligne 170

```rust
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
…
```

### [LIB-78] Règles de séparation (MariaDB)

Dernière diffusion du titre (par empreinte de chemin, ou titre et artiste) et de l'artiste depuis une date, sur toute la base, donc tous postes confondus.

`crates/blast-library/src/mysql_store.rs` ligne 217

```rust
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
…
```

### [LIB-79] Mise à jour des titres (MariaDB)

Insère ou met à jour les titres scannés par lot, dans une transaction, sans toucher au type forcé.

`crates/blast-library/src/mysql_store.rs` ligne 258

```rust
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
…
```

### [LIB-80] Diffusion (MariaDB)

Enregistre une diffusion ; si un autre poste l'a déjà enregistrée à la même seconde, reprend sa ligne sans compter deux passages.

`crates/blast-library/src/mysql_store.rs` ligne 291

```rust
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
…
```

### [LIB-81] Correction du type (MariaDB)

Même rôle que LIB-67 sur MariaDB, partagé entre les postes.

`crates/blast-library/src/mysql_store.rs` ligne 422

```rust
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
…
```

### [LIB-82] Import de diffusions (MariaDB)

INSERT IGNORE par paquets de 500, puis recalcul du nombre de passages et du dernier passage de chaque titre ; rend le nombre de diffusions ajoutées.

`crates/blast-library/src/mysql_store.rs` ligne 461

```rust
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
…
```

### [LIB-83] Identifiants locaux en panne

Décalage ajouté aux identifiants des diffusions écrites en local pendant une panne, pour les distinguer de ceux de MariaDB.

`crates/blast-library/src/failover.rs` ligne 10

```rust
pub const LOCAL_ID_BASE: i64 = 1 << 40;
```

### [LIB-84] Délai entre deux essais

Une minute entre deux tentatives de reconnexion à MariaDB.

`crates/blast-library/src/failover.rs` ligne 12

```rust
const RETRY: Duration = Duration::from_secs(60);
```

### [LIB-85] Délai de connexion

Trois secondes au plus pour joindre MariaDB à l'ouverture et aux nouveaux essais.

`crates/blast-library/src/failover.rs` ligne 14

```rust
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
```

### [LIB-86] Magasin avec bascule

MariaDB quand il répond, sinon la base SQLite du poste ; garde l'heure de début de panne et le message à remonter.

`crates/blast-library/src/failover.rs` ligne 17

```rust
pub struct FailoverStore {
    cfg: MysqlConfig,
    remote: RefCell<Option<MysqlStore>>,
    local: RefCell<SqliteStore>,
    down_since: Cell<Option<i64>>,
    last_try: Cell<Instant>,
    message: RefCell<Option<String>>,
}
```

### [LIB-87] Ouverture avec bascule

Tente la connexion à MariaDB ; en cas d'échec, démarre en local et note la panne.

`crates/blast-library/src/failover.rs` ligne 28

```rust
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
…
```

### [LIB-88] Lecture avec bascule

Lit dans MariaDB ; si la connexion est rompue pendant la lecture, passe en local et relit là.

`crates/blast-library/src/failover.rs` ligne 66

```rust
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
…
```

### [LIB-89] Écriture avec bascule

Écrit dans MariaDB ; si la connexion est rompue, passe en local et écrit là ; une erreur de requête ordinaire est remontée telle quelle.

`crates/blast-library/src/failover.rs` ligne 87

```rust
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
…
```

### [LIB-90] Surveillance de la connexion

Remonte le message de panne, puis chaque minute retente MariaDB ; au retour, recopie les diffusions faites en local depuis le début de la panne.

`crates/blast-library/src/failover.rs` ligne 148

```rust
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
…
```

### [LIB-91] Diffusion avec bascule

Une diffusion écrite en local reçoit un identifiant décalé, pour que sa fin soit enregistrée au bon endroit.

`crates/blast-library/src/failover.rs` ligne 178

```rust
fn record_play(&mut self, play: &NewPlay) -> Result<i64, StoreError> {
    self.write(
        |r| r.record_play(play),
        |l| l.record_play(play).map(|id| id + LOCAL_ID_BASE),
    )
}
```

### [LIB-92] Copie d'une base vers une autre

Copie les titres, les types forcés et toutes les diffusions, sans doublons ; rend le nombre de titres envoyés et de diffusions ajoutées.

`crates/blast-library/src/failover.rs` ligne 250

```rust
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
…
```

### [LIB-93] Surveillance de l'historique

Transmet les messages de la base et, avec une base partagée, recharge régulièrement les derniers passages pour voir ceux des autres postes.

`crates/blast-library/src/history.rs` ligne 56

```rust
pub fn poll(&mut self, now: i64, refresh: bool) -> (Option<String>, bool) {
    let message = self.store.poll(now);
    let reload = message.is_some() || (refresh && self.store.shared());
    (message, reload && self.reload().is_ok())
}
```

### [LIB-94] Correction du type (historique)

Enregistre la correction dans la base puis recharge les derniers passages affichés.

`crates/blast-library/src/history.rs` ligne 67

```rust
pub fn set_kind(
    &mut self,
    path: &str,
    kind: Option<Kind>,
    effective: Kind,
    now: i64,
) -> Result<(), StoreError> {
    self.store.set_kind(path, kind, effective, now)?;
    self.reload()
}
```


## LIVE

Chat en direct (blast-live, en préparation)

### [LIVE-01] Plateforme de chat

Twitch, YouTube, Kick, TikTok, Facebook ou autre, déduite du type indiqué par la source.

`crates/blast-live/src/lib.rs` ligne 10

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Twitch,
    YouTube,
    Kick,
    TikTok,
    Facebook,
    Other,
}
```

### [LIVE-02] Message de chat

Identifiant, plateforme et type d'origine, nom affiché et identifiant du viewer, couleur, badges, texte, action (/me), message de BLAST lui-même, don (bits, montant) et heure.

`crates/blast-live/src/lib.rs` ligne 35

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChatMessage {
    pub id: String,
    pub platform: Platform,
    pub source: String,
    pub author: String,
    pub login: String,
    pub color: String,
    pub badges: Vec<String>,
    pub text: String,
    pub action: bool,
    pub own: bool,
…
```

### [LIVE-03] Commande de chat

Demande de titre, titre en cours ou déclenchement d'un son.

`crates/blast-live/src/lib.rs` ligne 73

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ChatCommand {
    Request(String),
    NowPlaying,
    Sfx(String),
}
```

### [LIVE-04] Lecture des commandes

Reconnaît !request (ou !sr), !np (ou !song) et !sfx dans un message.

`crates/blast-live/src/lib.rs` ligne 81

```rust
pub fn parse_command(text: &str) -> Option<ChatCommand> {
    let text = text.trim();
    let rest = text.strip_prefix('!')?;
    let (cmd, arg) = match rest.split_once(char::is_whitespace) {
        Some((c, a)) => (c, a.trim()),
        None => (rest, ""),
    };
    match cmd.to_lowercase().as_str() {
        "request" | "sr" if !arg.is_empty() => Some(ChatCommand::Request(arg.to_string())),
        "np" | "song" => Some(ChatCommand::NowPlaying),
        "sfx" if !arg.is_empty() => Some(ChatCommand::Sfx(arg.to_string())),
        _ => None,
…
```

### [LIVE-05] Événement de chat

État de connexion (connecté, écriture possible, détail), message, annonce (abonnement, raid…), effacement des messages d'un viewer ou de tout le chat, suppression d'un message.

`crates/blast-live/src/lib.rs` ligne 52

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatEvent {
    Status {
        connected: bool,
        writable: bool,
        detail: String,
    },
    Message(ChatMessage),
    Notice {
        text: String,
    },
…
```

### [LIVE-06] Ligne IRC

Tags, préfixe, commande et paramètres d'une ligne du protocole IRC de Twitch.

`crates/blast-live/src/irc.rs` ligne 3

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IrcMessage {
    pub tags: HashMap<String, String>,
    pub prefix: String,
    pub command: String,
    pub params: Vec<String>,
}
```

### [LIVE-07] Valeur de tag

Décode les caractères échappés d'une valeur de tag IRC (\s pour l'espace, \: pour le point-virgule…).

`crates/blast-live/src/irc.rs` ligne 26

```rust
fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some(':') => out.push(';'),
            Some('s') => out.push(' '),
            Some('\\') => out.push('\\'),
…
```

### [LIVE-08] Lecture d'une ligne IRC

Découpe tags, préfixe, commande, paramètres et texte final.

`crates/blast-live/src/irc.rs` ligne 48

```rust
pub fn parse_line(line: &str) -> Option<IrcMessage> {
    let mut rest = line.trim_end_matches(['\r', '\n']);
    if rest.is_empty() {
        return None;
    }
    let mut msg = IrcMessage::default();
    if let Some(r) = rest.strip_prefix('@') {
        let (tags, after) = r.split_once(' ')?;
        for pair in tags.split(';') {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            msg.tags.insert(k.to_string(), unescape(v));
        }
…
```

### [LIVE-09] Rythmes du client Twitch

Pause de la boucle, délai minimal entre deux messages envoyés (20 par 30 s), silence maximal avant reconnexion, attente maximale entre deux essais.

`crates/blast-live/src/twitch.rs` ligne 12

```rust
const IDLE: Duration = Duration::from_millis(15);
```

### [LIVE-10] Réglages de connexion Twitch

Chaîne, compte et jeton (facultatifs), serveur, port et chiffrement ; l'écriture n'est possible qu'avec un compte et un jeton.

`crates/blast-live/src/twitch.rs` ligne 18

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TwitchConfig {
    pub channel: String,
    pub login: String,
    pub token: String,
    pub host: String,
    pub port: u16,
    pub tls: bool,
}
```

### [LIVE-11] Nom de chaîne

Accepte un nom, #nom ou un lien twitch.tv/… et renvoie le nom en minuscules.

`crates/blast-live/src/twitch.rs` ligne 46

```rust
pub fn normalize_channel(input: &str) -> String {
    let s = input.trim();
    let s = s
        .rsplit_once("twitch.tv/")
        .map(|(_, rest)| rest)
        .unwrap_or(s);
    s.trim_start_matches('#')
        .split(['/', '?', ' '])
        .next()
        .unwrap_or("")
        .to_lowercase()
}
```

### [LIVE-12] Transport

Connexion TCP non bloquante, chiffrée par rustls (certificat vérifié par le magasin du système) ou en clair pour les tests.

`crates/blast-live/src/twitch.rs` ligne 83

```rust
enum Transport {
    Plain(TcpStream),
    Tls(Box<rustls::ClientConnection>, TcpStream),
}
```

### [LIVE-13] Fin de session

Arrêt demandé, reconnexion demandée par Twitch, connexion perdue ou refus définitif (jeton refusé).

`crates/blast-live/src/twitch.rs` ligne 195

```rust
enum End {
    Stopped,
    Reconnect,
    Lost(String),
    Fatal(String),
}
```

### [LIVE-14] Badges

Noms des badges d'un message (broadcaster, moderator, vip, subscriber…).

`crates/blast-live/src/twitch.rs` ligne 210

```rust
fn badges(tag: &str) -> Vec<String> {
    tag.split(',')
        .filter_map(|b| b.split('/').next())
        .filter(|b| !b.is_empty())
        .map(str::to_string)
        .collect()
}
```

### [LIVE-15] Message Twitch

Convertit un PRIVMSG en message de chat, avec le nom affiché, la couleur, les badges et les actions /me.

`crates/blast-live/src/twitch.rs` ligne 219

```rust
fn to_message(m: &IrcMessage) -> ChatMessage {
    let raw = m.trailing();
    let (text, action) = match raw
        .strip_prefix("\u{1}ACTION ")
        .and_then(|t| t.strip_suffix('\u{1}'))
    {
        Some(t) => (t.to_string(), true),
        None => (raw.to_string(), false),
    };
    let login = m.nick().to_string();
    let display = m.tag("display-name");
    let bits = m.tag("bits");
…
```

### [LIVE-16] Session IRC

Identification (anonyme justinfan ou compte + jeton), rejoint la chaîne, répond aux PING, traduit les messages, envoie la file d'attente au rythme autorisé et renvoie localement les messages envoyés.

`crates/blast-live/src/twitch.rs` ligne 256

```rust
fn session(
    cfg: &TwitchConfig,
    emit: &(dyn Fn(ChatEvent) + Send),
    out: &Receiver<String>,
    stop: &AtomicBool,
) -> End {
    let mut t = match Transport::open(cfg) {
        Ok(t) => t,
        Err(e) => return End::Lost(format!("connexion impossible : {e}")),
    };
    let writable = cfg.writable();
    let nick = if writable {
…
```

### [LIVE-17] Boucle de connexion

Enchaîne les sessions avec une attente croissante (1 à 30 s) ; s'arrête sur un jeton refusé.

`crates/blast-live/src/twitch.rs` ligne 411

```rust
fn run(
    cfg: TwitchConfig,
    emit: Box<dyn Fn(ChatEvent) + Send>,
    out: Receiver<String>,
    stop: Arc<AtomicBool>,
) {
    let writable = cfg.writable();
    let mut backoff = 1;
    while !stop.load(Ordering::Relaxed) {
        emit(ChatEvent::Status {
            connected: false,
            writable,
…
```

### [LIVE-18] Client Twitch

Fil de connexion, file des messages à envoyer et arrêt propre.

`crates/blast-live/src/twitch.rs` ligne 462

```rust
pub struct TwitchClient {
    out: Sender<String>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    pub config: TwitchConfig,
}
```

### [LIVE-19] Connexion chiffrée

Configuration rustls avec vérification du certificat par le magasin du système, partagée par les clients Twitch et Social Stream Ninja.

`crates/blast-live/src/twitch.rs` ligne 67

```rust
pub(crate) fn tls_connection(host: &str) -> io::Result<rustls::ClientConnection> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier =
        rustls_platform_verifier::Verifier::new(provider.clone()).map_err(io::Error::other)?;
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(io::Error::other)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    let name =
        rustls::pki_types::ServerName::try_from(host.to_string()).map_err(io::Error::other)?;
…
```

### [LIVE-20] Rythmes du client Social Stream Ninja

Pause de la boucle, ping toutes les 30 s, attente maximale entre deux essais, canal des messages de chat (4) et canal des commandes (1).

`crates/blast-live/src/ssn.rs` ligne 15

```rust
const IDLE: Duration = Duration::from_millis(15);
```

### [LIVE-21] Réglages de connexion Social Stream Ninja

Identifiant de session, serveur, port et chiffrement ; adresse /join/SESSION/4/1.

`crates/blast-live/src/ssn.rs` ligne 22

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct SsnConfig {
    pub session: String,
    pub host: String,
    pub port: u16,
    pub tls: bool,
}
```

### [LIVE-22] Identifiant de session

Accepte l'identifiant seul ou un lien contenant session=… et renvoie l'identifiant.

`crates/blast-live/src/ssn.rs` ligne 52

```rust
pub fn session_id(input: &str) -> String {
    let s = input.trim();
    let from_query = s
        .split(['?', '&'])
        .find_map(|p| p.strip_prefix("session=").or_else(|| p.strip_prefix("s=")));
    from_query
        .unwrap_or(s)
        .split(['&', '#', '/', ' '])
        .next()
        .unwrap_or("")
        .to_string()
}
```

### [LIVE-23] Flux réseau

Connexion en clair (tests) ou chiffrée, lue et écrite par le WebSocket.

`crates/blast-live/src/ssn.rs` ligne 66

```rust
enum Stream {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}
```

### [LIVE-24] Ouverture du WebSocket

Connexion, chiffrement, poignée de main WebSocket bloquante avec délai, puis passage en mode non bloquant.

`crates/blast-live/src/ssn.rs` ligne 106

```rust
fn open(cfg: &SsnConfig) -> Result<WebSocket<Stream>, String> {
    let addr = (cfg.host.as_str(), cfg.port)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("adresse introuvable")?;
    let sock =
        TcpStream::connect_timeout(&addr, Duration::from_secs(6)).map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_secs(8)))
        .map_err(|e| e.to_string())?;
    sock.set_nodelay(true).map_err(|e| e.to_string())?;
    let stream = if cfg.tls {
…
```

### [LIVE-25] Texte sans HTML

Retire les balises d'un message, remplace les émoticônes par leur texte alternatif et décode les entités.

`crates/blast-live/src/ssn.rs` ligne 132

```rust
fn strip_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let tag = &rest[start..start + end + 1];
        if tag.to_ascii_lowercase().starts_with("<img") {
…
```

### [LIVE-26] Message Social Stream Ninja

Convertit l'objet JSON reçu (chatname, chatmessage, type, nameColor, moderator, membership, hasDonation, event…) en message ou en annonce.

`crates/blast-live/src/ssn.rs` ligne 203

```rust
pub fn parse_message(json_text: &str) -> Option<ChatEvent> {
    let v: Value = serde_json::from_str(json_text).ok()?;
    let author = text_of(v.get("chatname")?);
    let raw = text_of(&v["chatmessage"]);
    let text = if truthy(&v["textonly"]) {
        raw.trim().to_string()
    } else {
        strip_html(&raw)
    };
    let source = text_of(&v["type"]).to_ascii_lowercase();
    if truthy(&v["event"]) {
        let text = if text.is_empty() {
…
```

### [LIVE-27] Commande d'envoi

Construit {action: sendChat, value, target} pour écrire sur une plateforme, ou sur toutes sans target.

`crates/blast-live/src/ssn.rs` ligne 258

```rust
pub fn send_command(text: &str, target: Option<&str>) -> String {
    let mut cmd = json!({ "action": "sendChat", "value": text });
    if let Some(t) = target.filter(|t| !t.is_empty()) {
        cmd["target"] = Value::String(t.to_string());
    }
    cmd.to_string()
}
```

### [LIVE-28] Session Social Stream Ninja

Lit les messages, envoie les commandes en attente, ping régulier ; un envoi qui bloquerait est gardé en file.

`crates/blast-live/src/ssn.rs` ligne 276

```rust
fn session(
    cfg: &SsnConfig,
    emit: &(dyn Fn(ChatEvent) + Send),
    out: &Receiver<(String, Option<String>)>,
    stop: &AtomicBool,
) -> End {
    let mut ws = match open(cfg) {
        Ok(ws) => ws,
        Err(e) => return End::Lost(format!("connexion impossible : {e}")),
    };
    emit(ChatEvent::Status {
        connected: true,
…
```

### [LIVE-29] Boucle de connexion Social Stream Ninja

Enchaîne les sessions avec une attente croissante (1 à 30 s).

`crates/blast-live/src/ssn.rs` ligne 343

```rust
fn run(
    cfg: SsnConfig,
    emit: Box<dyn Fn(ChatEvent) + Send>,
    out: Receiver<(String, Option<String>)>,
    stop: Arc<AtomicBool>,
) {
    let mut backoff = 1;
    while !stop.load(Ordering::Relaxed) {
        emit(ChatEvent::Status {
            connected: false,
            writable: false,
            detail: "connexion à Social Stream Ninja…".into(),
…
```

### [LIVE-30] Client Social Stream Ninja

Fil de connexion, file des messages à envoyer avec leur plateforme et arrêt propre.

`crates/blast-live/src/ssn.rs` ligne 381

```rust
pub struct SsnClient {
    out: Sender<(String, Option<String>)>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}
```


## ICE

Serveur Icecast : configuration icecast.xml, statistiques, administration et processus (blast-ice)

### [ICE-01] Erreurs Icecast

Serveur injoignable, identifiants admin refusés, statut HTTP inattendu, réponse illisible, action refusée par Icecast ou erreur de fichier, avec un message en français.

`crates/blast-ice/src/lib.rs` ligne 13

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IceError {
    Unreachable(String),
    Unauthorized,
    Http(u16),
    Invalid(String),
    Refused(String),
    Io(String),
}
```

### [ICE-02] Mot de passe aléatoire

Caractères alphanumériques sans les signes ambigus (0, O, 1, l, I), tirés par le générateur aléatoire du système.

`crates/blast-ice/src/lib.rs` ligne 46

```rust
pub fn random_password(len: usize) -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bytes = vec![0u8; len];
    if getrandom::fill(&mut bytes).is_err() {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = (seed >> ((i % 16) * 8)) as u8 ^ (i as u8).wrapping_mul(97);
        }
    }
…
```

### [ICE-03] Limites du serveur

Clients, sources, taille de file par auditeur, délais client, en-têtes et source, rafale à la connexion ; valeurs par défaut d'Icecast.

`crates/blast-ice/src/config.rs` ligne 7

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerLimits {
    pub clients: u32,
    pub sources: u32,
    pub queue_size: u32,
    pub client_timeout: u32,
    pub header_timeout: u32,
    pub source_timeout: u32,
    pub burst_size: u32,
}
```

### [ICE-04] Authentification du serveur

Mots de passe des sources et des relais, identifiant et mot de passe admin.

`crates/blast-ice/src/config.rs` ligne 34

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerAuth {
    pub source_password: String,
    pub relay_password: String,
    pub admin_user: String,
    pub admin_password: String,
}
```

### [ICE-05] Port d'écoute

Port, adresse d'écoute, compatibilité Shoutcast (qui occupe aussi le port suivant) et HTTPS (<ssl> en 2.4, <tls> en 2.5). `key` désigne la balise d'origine pour en garder les options non gérées.

`crates/blast-ice/src/config.rs` ligne 44

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListenSocket {
    pub key: Option<usize>,
    pub port: u16,
    pub bind_address: String,
    pub shoutcast_mount: String,
    pub ssl: bool,
}
```

### [ICE-06] Mountpoint déclaré

Nom, identifiant et mot de passe propres, limite d'auditeurs, secours et retour automatique, présentation imposée, annuaire (laisser la source décider, toujours, jamais) et masquage.

`crates/blast-ice/src/config.rs` ligne 55

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mount {
    pub key: Option<usize>,
    pub mount_name: String,
    pub username: String,
    pub password: String,
    pub max_listeners: u32,
    pub fallback_mount: String,
    pub fallback_override: bool,
    pub public: Option<bool>,
    pub stream_name: String,
…
```

### [ICE-07] Chemins

basedir, logdir, webroot, adminroot, fichier PID et certificat TLS (paths/ssl-certificate en 2.4, security/tls-context/tls-certificate en 2.5).

`crates/blast-ice/src/config.rs` ligne 75

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paths {
    pub basedir: String,
    pub logdir: String,
    pub webroot: String,
    pub adminroot: String,
    pub pidfile: String,
    pub ssl_certificate: String,
}
```

### [ICE-08] Journalisation

Fichiers d'accès et d'erreurs, niveau de 1 à 4, taille maximale et archivage (balise ajoutée seulement si l'archivage est activé).

`crates/blast-ice/src/config.rs` ligne 87

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Logging {
    pub accesslog: String,
    pub errorlog: String,
    pub loglevel: u8,
    pub logsize: u32,
    pub logarchive: bool,
}
```

### [ICE-09] Configuration éditable

Partie de icecast.xml présentée dans l'interface : serveur, sécurité, ports, limites, mountpoints, chemins et journaux.

`crates/blast-ice/src/config.rs` ligne 110

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IceConfig {
    pub location: String,
    pub admin: String,
    pub hostname: String,
    pub limits: ServerLimits,
    pub auth: ServerAuth,
    pub sockets: Vec<ListenSocket>,
    pub mounts: Vec<Mount>,
    pub paths: Paths,
    pub logging: Logging,
…
```

### [ICE-10] Modèle de configuration neuve

icecast.xml minimal : un port 8000, en-tête CORS, alias de la page d'état, chroot désactivé.

`crates/blast-ice/src/config.rs` ligne 125

```rust
const STARTER: &str = r#"<icecast>
    <location>Terre</location>
    <admin>icemaster@localhost</admin>
    <hostname>localhost</hostname>
    <limits></limits>
    <authentication></authentication>
    <listen-socket><port>8000</port></listen-socket>
    <http-headers>
        <header name="Access-Control-Allow-Origin" value="*" />
    </http-headers>
    <fileserve>1</fileserve>
    <paths>
…
```

### [ICE-11] Document icecast.xml

Arbre XML complet du fichier. Seules les balises gérées sont modifiées : commentaires, relais, authentification des mountpoints, en-têtes et sécurité sont conservés.

`crates/blast-ice/src/config.rs` ligne 149

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct IceDocument {
    root: Element,
}
```

### [ICE-12] Lecture de la configuration

Extrait la configuration éditable ; une balise absente prend la valeur par défaut d'Icecast, une limite d'auditeurs négative signifie « sans limite ».

`crates/blast-ice/src/config.rs` ligne 296

```rust
pub fn read(&self) -> IceConfig {
    let r = &self.root;
    let empty = Element::new("");
    let limits = r.get_child("limits").unwrap_or(&empty);
    let auth = r.get_child("authentication").unwrap_or(&empty);
    let paths = r.get_child("paths").unwrap_or(&empty);
    let logging = r.get_child("logging").unwrap_or(&empty);
    let d = ServerLimits::default();
    let ld = Logging::default();
    IceConfig {
        location: text(r, "location"),
        admin: text(r, "admin"),
…
```

### [ICE-13] Application de la configuration

Réécrit les balises gérées ; une valeur vide retire la balise. Ports et mountpoints sont reconstruits à l'emplacement des anciens, à partir de leur balise d'origine.

`crates/blast-ice/src/config.rs` ligne 386

```rust
pub fn apply(&mut self, cfg: &IceConfig) {
    let modern = modern(&self.root);
    let r = &mut self.root;
    set(r, "location", &cfg.location);
    set(r, "admin", &cfg.admin);
    set(r, "hostname", &cfg.hostname);

    let l = child_mut(r, "limits");
    let lim = &cfg.limits;
    for (name, v) in [
        ("clients", lim.clients),
        ("sources", lim.sources),
…
```

### [ICE-14] Écriture du XML

Indentation de quatre espaces, sans déclaration XML, comme le fichier fourni avec Icecast.

`crates/blast-ice/src/config.rs` ligne 529

```rust
pub fn to_xml(&self) -> String {
    let mut out = Vec::new();
    let config = EmitterConfig::new()
        .perform_indent(true)
        .indent_string("    ")
        .write_document_declaration(false);
    if self.root.write_with_config(&mut out, config).is_err() {
        return String::new();
    }
    let mut text = String::from_utf8(out).unwrap_or_default();
    text.push('\n');
    text
…
```

### [ICE-15] Validation

Refuse un hostname vide, l'absence de port, un port en double (compatibilité Shoutcast comprise), un mot de passe vide, des limites nulles, un niveau de journal hors de 1 à 4, un mountpoint mal nommé ou en double, un secours qui pointe sur lui-même. Avertit pour un mot de passe « hackme » ou un secours non déclaré.

`crates/blast-ice/src/config.rs` ligne 545

```rust
impl IceConfig {
    pub fn validate(&self) -> Result<Vec<String>, String> {
        let mut warnings = Vec::new();
        if self.hostname.trim().is_empty() {
            return Err("Indique le nom d'hôte du serveur (hostname).".into());
        }
        if self.sockets.is_empty() {
            return Err("Il faut au moins un port d'écoute.".into());
        }
        let mut taken: Vec<(u16, &str)> = Vec::new();
        for s in &self.sockets {
            if s.port == 0 {
…
```

### [ICE-16] Chemins absolus

Rend webroot, adminroot, basedir et le certificat absolus par rapport au dossier d'installation, et place journaux et fichier PID dans le dossier indiqué. Sert quand la configuration est copiée hors du dossier d'Icecast.

`crates/blast-ice/src/config.rs` ligne 646

```rust
pub fn rebase(&mut self, base: &Path, log_dir: &Path) {
    let absolute = |p: &str| -> String {
        let trimmed = p.trim();
        if trimmed.is_empty() || Path::new(trimmed).is_absolute() {
            return trimmed.to_string();
        }
        let rel = trimmed.trim_start_matches("./").trim_start_matches(".\\");
        base.join(rel).display().to_string()
    };
    self.paths.basedir = absolute(&self.paths.basedir);
    self.paths.webroot = absolute(&self.paths.webroot);
    self.paths.adminroot = absolute(&self.paths.adminroot);
…
```

### [ICE-17] Résolution des chemins

Chemin relatif au dossier de travail (ou à basedir), chemin complet d'un journal et premier port d'écoute.

`crates/blast-ice/src/config.rs` ligne 670

```rust
pub fn resolve(&self, workdir: &Path, value: &str) -> PathBuf {
    let p = Path::new(value.trim());
    if p.is_absolute() {
        return p.to_path_buf();
    }
    let base = if self.paths.basedir.trim().is_empty() {
        workdir.to_path_buf()
    } else {
        workdir.join(self.paths.basedir.trim())
    };
    base.join(value.trim().trim_start_matches("./"))
}
```

### [ICE-18] Test d'écriture

Ouvre le fichier en ajout sans le modifier, ou crée un fichier témoin dans le dossier s'il n'existe pas encore.

`crates/blast-ice/src/config.rs` ligne 701

```rust
pub fn is_writable(path: &Path) -> bool {
    if path.exists() {
        return std::fs::OpenOptions::new().append(true).open(path).is_ok();
    }
    let Some(dir) = path.parent() else {
        return false;
    };
    let probe = dir.join(format!(".blast-probe-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}
```

### [ICE-19] Écriture avec sauvegarde

Copie l'ancien fichier en .bak-<horodatage>, écrit un fichier temporaire puis le renomme, et ne garde que les dernières sauvegardes.

`crates/blast-ice/src/config.rs` ligne 715

```rust
pub fn write_file(path: &Path, xml: &str, keep: usize) -> Result<Option<PathBuf>, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or("chemin de configuration invalide")?;
    let dir = path.parent().map(PathBuf::from).unwrap_or_default();
    if !dir.as_os_str().is_empty() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let mut backup = None;
    if path.exists() {
        let secs = std::time::SystemTime::now()
…
```

### [ICE-20] Liste des sauvegardes

Sauvegardes d'un fichier de configuration, de la plus ancienne à la plus récente.

`crates/blast-ice/src/config.rs` ligne 745

```rust
pub fn backups(path: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Vec::new();
    };
    let prefix = format!("{}.bak-", name.to_string_lossy());
    let mut list: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with(&prefix))
…
```

### [ICE-21] Statistiques d'un mountpoint

Auditeurs, pic, limite, débit, nom, genre, titre en cours (artiste ajouté s'il est séparé), type, adresse et logiciel de la source, début de diffusion, octets envoyés.

`crates/blast-ice/src/stats.rs` ligne 6

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MountStats {
    pub mount: String,
    pub listeners: u32,
    pub listener_peak: u32,
    pub max_listeners: Option<u32>,
    pub slow_listeners: u32,
    pub bitrate: String,
    pub server_name: String,
    pub server_description: String,
    pub genre: String,
    pub title: String,
…
```

### [ICE-22] Statistiques du serveur

Version, hôte, date de lancement, auditeurs, sources, clients, compteurs de connexions et mountpoints actifs.

`crates/blast-ice/src/stats.rs` ligne 30

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ServerStats {
    pub server_id: String,
    pub host: String,
    pub location: String,
    pub admin: String,
    pub server_start: String,
    pub started_at: Option<i64>,
    pub listeners: u32,
    pub sources: u32,
    pub clients: u32,
    pub client_connections: u64,
…
```

### [ICE-23] Auditeur

Identifiant Icecast, adresse IP, lecteur utilisé et durée de connexion en secondes.

`crates/blast-ice/src/stats.rs` ligne 49

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Listener {
    pub id: u64,
    pub ip: String,
    pub user_agent: String,
    pub connected_secs: u64,
}
```

### [ICE-24] Lecture des dates

Date ISO 8601 d'Icecast (décalage +0100 ou +01:00), sinon format RFC 2822 ; renvoie un horodatage Unix.

`crates/blast-ice/src/stats.rs` ligne 76

```rust
pub fn parse_time(iso: &str, rfc: &str) -> Option<i64> {
    let iso = iso.trim();
    if !iso.is_empty() {
        for f in ["%Y-%m-%dT%H:%M:%S%z", "%Y-%m-%dT%H:%M:%S%:z"] {
            if let Ok(t) = chrono::DateTime::parse_from_str(iso, f) {
                return Some(t.timestamp());
            }
        }
    }
    chrono::DateTime::parse_from_rfc2822(rfc.trim())
        .ok()
        .map(|t| t.timestamp())
…
```

### [ICE-25] Lecture de /admin/stats

Transforme la réponse XML des statistiques admin en statistiques du serveur.

`crates/blast-ice/src/stats.rs` ligne 102

```rust
pub fn parse_stats(xml: &str) -> Result<ServerStats, IceError> {
    let r = parse_root(xml)?;
    let mounts = children(&r, "source")
        .map(|s| {
            let title = text(s, "title");
            let artist = text(s, "artist");
            MountStats {
                mount: s.attributes.get("mount").cloned().unwrap_or_default(),
                listeners: num(s, "listeners"),
                listener_peak: num(s, "listener_peak"),
                max_listeners: text(s, "max_listeners").parse().ok(),
                slow_listeners: num(s, "slow_listeners"),
…
```

### [ICE-26] Lecture de /admin/listclients

Transforme la liste XML des auditeurs d'un mountpoint.

`crates/blast-ice/src/stats.rs` ligne 164

```rust
pub fn parse_listeners(xml: &str) -> Result<Vec<Listener>, IceError> {
    let r = parse_root(xml)?;
    Ok(children(&r, "source")
        .flat_map(|s| children(s, "listener"))
        .map(|l| Listener {
            id: {
                let id: u64 = num(l, "ID");
                if id == 0 {
                    l.attributes
                        .get("id")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0)
…
```

### [ICE-27] Réponse d'une action admin

Lit <iceresponse> : return vaut 1 en cas de succès, sinon le message est renvoyé comme refus.

`crates/blast-ice/src/stats.rs` ligne 188

```rust
pub fn parse_response(xml: &str) -> Result<String, IceError> {
    let r = Element::parse(xml.as_bytes()).map_err(|e| IceError::Invalid(e.to_string()))?;
    let message = text(&r, "message");
    if text(&r, "return") == "1" {
        Ok(message)
    } else {
        Err(IceError::Refused(if message.is_empty() {
            "sans précision".into()
        } else {
            message
        }))
    }
…
```

### [ICE-28] Actions admin

Déconnecter un auditeur, couper une source, déplacer les auditeurs vers un autre mountpoint, changer le titre affiché.

`crates/blast-ice/src/client.rs` ligne 9

```rust
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum AdminAction {
    KillClient { mount: String, id: u64 },
    KillSource { mount: String },
    MoveClients { mount: String, destination: String },
    Metadata { mount: String, song: String },
}
```

### [ICE-29] Point d'accès admin

Hôte, port, HTTPS, identifiant et mot de passe admin, logiciel annoncé. Une adresse IPv6 est mise entre crochets.

`crates/blast-ice/src/client.rs` ligne 19

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
    pub https: bool,
    pub user: String,
    pub password: String,
    pub user_agent: String,
}
```

### [ICE-30] Encodage d'URL

Encode un paramètre de requête en pourcentages, « / » compris dans les caractères gardés.

`crates/blast-ice/src/client.rs` ligne 30

```rust
pub fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
```

### [ICE-31] Requête HTTP

GET avec authentification Basic, délai de 5 s, certificats du système, 401 ou 403 : identifiants refusés, 400 : message de la page d'erreur d'Icecast, corps limité à 8 Mo.

`crates/blast-ice/src/client.rs` ligne 92

```rust
fn get(&self, path: &str, admin: bool) -> Result<String, IceError> {
    let url = format!("{}{path}", self.base());
    let mut req = Self::agent(Duration::from_secs(5))
        .get(&url)
        .header("User-Agent", &self.user_agent);
    if admin {
        let auth = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", self.user, self.password));
        req = req.header("Authorization", &format!("Basic {auth}"));
    }
    let mut resp = req
        .call()
…
```

### [ICE-32] Sonde

Interroge /status-json.xsl sans authentification pour savoir si le serveur répond et lire sa version.

`crates/blast-ice/src/client.rs` ligne 124

```rust
pub fn probe(&self) -> Result<String, IceError> {
    let body = self.get("/status-json.xsl", false)?;
    let id = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v["icestats"]["server_id"].as_str().map(String::from));
    Ok(id.unwrap_or_else(|| "Icecast".into()))
}
```

### [ICE-33] Statistiques admin

Lit /admin/stats avec les identifiants admin.

`crates/blast-ice/src/client.rs` ligne 133

```rust
pub fn stats(&self) -> Result<ServerStats, IceError> {
    parse_stats(&self.get("/admin/stats", true)?)
}
```

### [ICE-34] Liste des auditeurs

Lit /admin/listclients pour un mountpoint.

`crates/blast-ice/src/client.rs` ligne 138

```rust
pub fn listeners(&self, mount: &str) -> Result<Vec<Listener>, IceError> {
    parse_listeners(&self.get(&format!("/admin/listclients?mount={}", encode(mount)), true)?)
}
```

### [ICE-35] Exécution d'une action admin

Appelle killclient, killsource, moveclients ou metadata (mode updinfo) et renvoie le message d'Icecast.

`crates/blast-ice/src/client.rs` ligne 143

```rust
pub fn run(&self, action: &AdminAction) -> Result<String, IceError> {
    let path = match action {
        AdminAction::KillClient { mount, id } => {
            format!("/admin/killclient?mount={}&id={id}", encode(mount))
        }
        AdminAction::KillSource { mount } => {
            format!("/admin/killsource?mount={}", encode(mount))
        }
        AdminAction::MoveClients { mount, destination } => format!(
            "/admin/moveclients?mount={}&destination={}",
            encode(mount),
            encode(destination)
…
```

### [ICE-36] Installation détectée

Dossier, exécutable, fichier de configuration, dossiers web et admin d'une installation d'Icecast.

`crates/blast-ice/src/process.rs` ligne 8

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Install {
    pub dir: PathBuf,
    pub exe: PathBuf,
    pub config: Option<PathBuf>,
    pub web: Option<PathBuf>,
    pub admin: Option<PathBuf>,
}
```

### [ICE-37] Recherche dans un dossier

Cherche icecast.exe, icecast2.exe, icecast ou icecast2 à la racine ou dans bin, puis icecast.xml et les dossiers web et admin.

`crates/blast-ice/src/process.rs` ligne 26

```rust
pub fn find_in(dir: &Path) -> Option<Install> {
    let names = ["icecast.exe", "icecast2.exe", "icecast", "icecast2"];
    let exes: Vec<PathBuf> = names
        .iter()
        .flat_map(|n| [dir.join("bin").join(n), dir.join(n)])
        .collect();
    let exe = first_file(&exes)?;
    Some(Install {
        dir: dir.to_path_buf(),
        exe,
        config: first_file(&[
            dir.join("icecast.xml"),
…
```

### [ICE-38] Détection

Sous Windows, les dossiers de Program Files dont le nom contient « icecast » ; ailleurs, les paquets icecast2, icecast, /usr/local et Homebrew.

`crates/blast-ice/src/process.rs` ligne 53

```rust
pub fn detect() -> Vec<Install> {
    let mut found = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
            let Some(root) = std::env::var_os(var).map(PathBuf::from) else {
                continue;
            };
            let Ok(entries) = std::fs::read_dir(&root) else {
                continue;
            };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_lowercase();
…
```

### [ICE-39] Processus Icecast

Lance l'exécutable avec -c dans son dossier de travail, sortie vers console.log, sans fenêtre de console sous Windows ; échec si Icecast s'arrête dans les 1,2 s. Reprend un PID existant. Arrêt par SIGTERM puis arrêt forcé, ou TerminateProcess sous Windows.

`crates/blast-ice/src/process.rs` ligne 115

```rust
pub struct Process {
    child: Option<Child>,
    pub pid: u32,
}
```

### [ICE-40] Arrêt par PID

taskkill /F sous Windows, kill -KILL ailleurs, pour un Icecast lancé lors d'une session précédente de BLAST.

`crates/blast-ice/src/process.rs` ligne 211

```rust
pub fn stop_pid(pid: u32) -> Result<(), String> {
    let status = if cfg!(windows) {
        quiet(&mut Command::new("taskkill"))
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    } else {
        quiet(&mut Command::new("kill"))
            .args(["-KILL", &pid.to_string()])
            .status()
    };
…
```

### [ICE-41] Vérification d'un PID

Le nom du processus contient « icecast » (/proc sous Linux, tasklist sous Windows, ps sinon), pour ne jamais arrêter un autre programme qui aurait repris le même numéro.

`crates/blast-ice/src/process.rs` ligne 231

```rust
pub fn pid_is_icecast(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let name = if cfg!(target_os = "linux") {
        std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default()
    } else if cfg!(windows) {
        quiet(&mut Command::new("tasklist"))
            .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
…
```

### [ICE-42] Fin d'un fichier

Dernières lignes d'un journal, en lisant au plus les 256 derniers Ko.

`crates/blast-ice/src/process.rs` ligne 254

```rust
pub fn tail(path: &Path, lines: usize) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("{} : {e}", path.display()))?;
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let window = 256 * 1024;
    let start = len.saturating_sub(window);
    f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf);
    let all: Vec<&str> = text.lines().collect();
    let skip = usize::from(start > 0);
    let from = all.len().saturating_sub(lines).max(skip.min(all.len()));
…
```

### [ICE-43] Message d'une page d'erreur

Texte d'une page d'erreur HTML d'Icecast, sans le code HTTP placé devant.

`crates/blast-ice/src/client.rs` ligne 44

```rust
pub fn error_message(body: &str) -> Option<String> {
    let inner = body.split_once("<body>").map(|(_, b)| b).unwrap_or(body);
    let mut text = String::new();
    let mut in_tag = false;
    for c in inner.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
…
```

### [ICE-44] Format Icecast 2.5

Reconnaît un fichier au format 2.5 : bloc security/tls-context, balise <tls> dans un port ou niveau de journal écrit en toutes lettres. La réécriture garde alors ce format.

`crates/blast-ice/src/config.rs` ligne 201

```rust
fn modern(r: &Element) -> bool {
    let tls_context = r
        .get_child("security")
        .is_some_and(|s| s.get_child("tls-context").is_some());
    let tls_socket = elements(r, "listen-socket").any(|s| s.get_child("tls").is_some());
    let level = r
        .get_child("logging")
        .map(|l| text(l, "loglevel"))
        .unwrap_or_default();
    tls_context || tls_socket || (!level.is_empty() && level.parse::<u8>().is_err())
}
```

### [ICE-45] Niveau de journal

Lit le niveau en chiffre (1 à 4, Icecast 2.4) ou en toutes lettres (error, warning, information, debug, Icecast 2.5) ; il est réécrit dans la forme du fichier.

`crates/blast-ice/src/config.rs` ligne 214

```rust
fn level_from(value: &str, default: u8) -> u8 {
    match value.trim().to_ascii_lowercase().as_str() {
        "error" | "eror" => 1,
        "warning" | "warn" => 2,
        "information" | "info" => 3,
        "debug" | "dbug" => 4,
        v => v.parse().unwrap_or(default),
    }
}
```


## CLI

Outil en ligne de commande « blast » (blast-cli)

### [CLI-01] Arguments

Point d'entrée des arguments de la commande blast.

`crates/blast-cli/src/main.rs` ligne 17

```rust
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}
```

### [CLI-02] Sous-commandes

devices, info, play et render.

`crates/blast-cli/src/main.rs` ligne 23

```rust
#[derive(Subcommand)]
enum Cmd {
    #[command(about = "Liste les sorties audio disponibles")]
    Devices,
    #[command(about = "Affiche les informations des fichiers (durée, fréquence, tags)")]
    Info {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    #[command(
        about = "Joue une liste de fichiers en les enchaînant par un fondu sur les platines A et B"
    )]
…
```

### [CLI-03] Lancement

Analyse les arguments et exécute la sous-commande.

`crates/blast-cli/src/main.rs` ligne 68

```rust
fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.cmd {
        Cmd::Devices => devices(),
        Cmd::Info { files } => info(&files),
        Cmd::Play {
            files,
            fade,
            device,
        } => play(&files, fade, device.as_deref()),
        Cmd::Render {
            files,
…
```

### [CLI-04] Résultat générique

Résultat avec erreur quelconque pour la ligne de commande.

`crates/blast-cli/src/main.rs` ligne 96

```rust
type AnyResult = Result<(), Box<dyn std::error::Error>>;
```

### [CLI-05] Horodatage

Formate une durée en minutes et secondes.

`crates/blast-cli/src/main.rs` ligne 99

```rust
fn clock(frames: usize, rate: u32) -> String {
    let secs = frames as u64 / rate.max(1) as u64;
    format!("{:02}:{:02}", secs / 60, secs % 60)
}
```

### [CLI-06] blast devices

Liste les sorties et entrées audio.

`crates/blast-cli/src/main.rs` ligne 105

```rust
fn devices() -> AnyResult {
    let default = engine::default_output_device();
    for name in engine::list_output_devices()? {
        let mark = if Some(&name) == default.as_ref() {
            "*"
        } else {
            " "
        };
        println!("{mark} {name}");
    }
    Ok(())
}
```

### [CLI-07] blast info

Affiche les tags et la durée de fichiers audio.

`crates/blast-cli/src/main.rs` ligne 119

```rust
fn info(files: &[PathBuf]) -> AnyResult {
    for path in files {
        match decode_file(path, 48_000) {
            Ok(t) => println!(
                "{}  {}  {} Hz  {}",
                clock(t.frames(), t.sample_rate),
                path.display(),
                t.source_rate,
                t.display_name()
            ),
            Err(e) => println!("--:--  {}  {e}", path.display()),
        }
…
```

### [CLI-08] Enchaîneur

Charge les fichiers à tour de rôle sur les deux platines.

`crates/blast-cli/src/main.rs` ligne 136

```rust
struct Sequencer {
    files: Vec<PathBuf>,
    next: usize,
    finished: usize,
    rate: u32,
    names: [String; 2],
}
```

### [CLI-09] Logique d'enchaînement

Choisit la platine libre et le fichier suivant à chaque fin de titre.

`crates/blast-cli/src/main.rs` ligne 145

```rust
impl Sequencer {
    fn new(files: &[PathBuf], rate: u32) -> Self {
        Self {
            files: files.to_vec(),
            next: 0,
            finished: 0,
            rate,
            names: [String::new(), String::new()],
        }
    }

    fn load_next(&mut self, deck: DeckId) -> Option<Arc<Track>> {
…
```

### [CLI-10] Ligne de platine

Affiche l'état d'une platine dans le terminal.

`crates/blast-cli/src/main.rs` ligne 205

```rust
fn deck_line(id: DeckId, s: &DeckStatus, rate: u32, name: &str) -> String {
    let icon = match s.state {
        DeckState::Playing => "▶",
        DeckState::Paused => "‖",
        DeckState::Loaded => "■",
        DeckState::Finished => "✓",
        DeckState::Empty => "·",
    };
    let short: String = name.chars().take(28).collect();
    format!(
        "[{id}] {icon} {}/{} {:<28}",
        clock(s.position, rate),
…
```

### [CLI-11] Crossfader texte

Dessine la position du crossfader.

`crates/blast-cli/src/main.rs` ligne 223

```rust
fn fader(pos: f32) -> String {
    let width = 11;
    let cursor = (pos.clamp(0.0, 1.0) * (width - 1) as f32).round() as usize;
    (0..width)
        .map(|i| if i == cursor { '●' } else { '━' })
        .collect()
}
```

### [CLI-12] Vumètre texte

Dessine un vumètre en caractères.

`crates/blast-cli/src/main.rs` ligne 232

```rust
fn meter(peak: f32) -> String {
    let width = 10;
    let filled = (peak.clamp(0.0, 1.0) * width as f32).round() as usize;
    format!("{}{}", "█".repeat(filled), " ".repeat(width - filled))
}
```

### [CLI-13] blast play

Joue des fichiers en auto-mix sur la sortie audio.

`crates/blast-cli/src/main.rs` ligne 239

```rust
fn play(files: &[PathBuf], fade: f32, device: Option<&str>) -> AnyResult {
    let engine = Engine::start(device)?;
    let rate = engine.sample_rate();
    println!(
        "Sortie : {} ({} Hz, {} canaux) — fondu {:.1} s — Ctrl+C pour arrêter",
        engine.device_name(),
        rate,
        engine.channels(),
        fade
    );

    let mut seq = Sequencer::new(files, rate);
…
```

### [CLI-14] blast render

Mixe des fichiers hors temps réel vers un fichier WAV.

`crates/blast-cli/src/main.rs` ligne 295

```rust
fn render(files: &[PathBuf], output: &Path, fade: f32, rate: u32, pcm16: bool) -> AnyResult {
    let mut mixer = Mixer::new(rate);
    let mut seq = Sequencer::new(files, rate);
    let mut pending: Vec<Command> = Vec::new();
    seq.start(|c| pending.push(c), fade);
    for c in pending.drain(..) {
        mixer.apply(c);
    }

    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: rate,
…
```


## APP

Démarrage de l'application et commandes Tauri

### [APP-01] Démarrage

Ouvre le journal, charge les réglages, lance le contrôleur et ajoute les fichiers passés en argument.

`app/src-tauri/src/main.rs` ligne 24

```rust
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let paths = app.path();
    let log_path = paths
        .app_log_dir()
        .map(|d| d.join("blast.log"))
        .unwrap_or_else(|_| PathBuf::from("blast.log"));
    if let Err(e) = journal::init(&log_path) {
        eprintln!("journal {} : {e}", log_path.display());
    }
    let config_path = paths
        .app_config_dir()
        .map(|d| d.join("config.toml"))
…
```

### [APP-02] Point d'entrée

Construit l'application Tauri, déclare les commandes et journalise un arrêt anormal.

`app/src-tauri/src/main.rs` ligne 102

```rust
fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(window_flags())
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(hotkeys::on_shortcut)
…
```

### [APP-03] État partagé

Canal vers le contrôleur, réglages en mémoire, chemins et trousseau.

`app/src-tauri/src/api.rs` ligne 19

```rust
pub struct App {
    pub tx: Sender<UiCommand>,
    pub config: Mutex<AppConfig>,
    pub config_path: PathBuf,
    pub db_path: PathBuf,
    pub secrets: Arc<Secrets>,
    pub lib_info: crate::database::SharedLibInfo,
    pub ice: crate::icecast::IceManager,
}
```

### [APP-04] Sortie vue par l'interface

Réglages d'une sortie et présence d'un mot de passe enregistré.

`app/src-tauri/src/api.rs` ligne 30

```rust
#[derive(Serialize)]
pub struct OutputView {
    #[serde(flatten)]
    cfg: OutputConfig,
    has_password: bool,
}
```

### [APP-05] Réglages vus par l'interface

Tout ce qu'affiche la fenêtre Réglages : sorties, OBS, audio, voix, pads, automation et périphériques.

`app/src-tauri/src/api.rs` ligne 38

```rust
#[derive(Serialize)]
pub struct SettingsView {
    outputs: Vec<OutputView>,
    aura: AuraSettings,
    aura_has_password: bool,
    chat: crate::config::ChatSettings,
    chat_has_token: bool,
    ssn_has_session: bool,
    audio: AudioSettings,
    automation: AutomationSettings,
    categories: CategorySettings,
    jingles: JingleSettings,
…
```

### [APP-06] Écriture des réglages

Construit la vue des réglages, enregistre une modification puis la transmet au contrôleur, range un mot de passe.

`app/src-tauri/src/api.rs` ligne 80

```rust
impl App {
    fn view(&self, warning: Option<String>) -> SettingsView {
        let cfg = self.config.lock().map(|c| c.clone()).unwrap_or_default();
        SettingsView {
            outputs: cfg
                .outputs
                .iter()
                .map(|o| OutputView {
                    has_password: self.secrets.has(&output_key(&o.id)),
                    cfg: o.clone(),
                })
                .collect(),
…
```

### [APP-07] Commande blast

Transmet une commande de l'interface au contrôleur.

`app/src-tauri/src/api.rs` ligne 165

```rust
#[tauri::command]
pub fn blast(state: tauri::State<'_, App>, cmd: UiCommand) -> Result<(), String> {
    state.tx.send(cmd).map_err(|e| e.to_string())
}
```

### [APP-08] Commande themes

Liste les thèmes intégrés et ceux de l'utilisateur.

`app/src-tauri/src/api.rs` ligne 171

```rust
#[tauri::command]
pub fn themes(app: tauri::AppHandle) -> Vec<serde_json::Value> {
    let dir = app.path().app_config_dir().ok().map(|d| d.join("themes"));
    themes::list(dir.as_deref())
}
```

### [APP-09] Commande themes_dir

Crée et renvoie le dossier des thèmes de l'utilisateur.

`app/src-tauri/src/api.rs` ligne 178

```rust
#[tauri::command]
pub fn themes_dir(app: tauri::AppHandle) -> Option<String> {
    let dir = app.path().app_config_dir().ok()?.join("themes");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.to_string_lossy().into_owned())
}
```

### [APP-10] Commande get_settings

Renvoie la vue des réglages.

`app/src-tauri/src/api.rs` ligne 186

```rust
#[tauri::command]
pub fn get_settings(state: tauri::State<'_, App>) -> SettingsView {
    state.view(None)
}
```

### [APP-11] Commande save_output

Valide et enregistre une sortie, range son mot de passe.

`app/src-tauri/src/api.rs` ligne 192

```rust
#[tauri::command]
pub fn save_output(
    state: tauri::State<'_, App>,
    mut output: OutputConfig,
    password: Option<String>,
) -> Result<SettingsView, String> {
    output.validate()?;
    if output.id.is_empty() {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
…
```

### [APP-12] Commande delete_output

Supprime une sortie et son mot de passe.

`app/src-tauri/src/api.rs` ligne 218

```rust
#[tauri::command]
pub fn delete_output(state: tauri::State<'_, App>, id: String) -> Result<SettingsView, String> {
    state.secrets.delete(&output_key(&id));
    state.commit(|cfg| cfg.outputs.retain(|o| o.id != id))?;
    Ok(state.view(None))
}
```

### [APP-13] Commande test_output

Teste une sortie sans l'enregistrer.

`app/src-tauri/src/api.rs` ligne 226

```rust
#[tauri::command]
pub async fn test_output(
    state: tauri::State<'_, App>,
    output: OutputConfig,
    password: Option<String>,
) -> Result<String, String> {
    output.validate()?;
    let pw = password
        .filter(|p| !p.is_empty())
        .or_else(|| state.secrets.get(&output_key(&output.id)))
        .ok_or("Saisis le mot de passe de la source.")?;
    tauri::async_runtime::spawn_blocking(move || {
…
```

### [APP-14] Commande save_aura

Enregistre les réglages OBS et leur mot de passe.

`app/src-tauri/src/api.rs` ligne 245

```rust
#[tauri::command]
pub fn save_aura(
    state: tauri::State<'_, App>,
    aura: AuraSettings,
    password: Option<String>,
) -> Result<SettingsView, String> {
    if aura.host.trim().is_empty() || aura.port == 0 {
        return Err("Indique l'adresse et le port du serveur WebSocket.".into());
    }
    let mut aura = aura;
    if !blast_aura::AURA_TARGETS
        .iter()
…
```

### [APP-15] Commande test_aura

Teste la connexion à OBS.

`app/src-tauri/src/api.rs` ligne 348

```rust
#[tauri::command]
pub async fn test_aura(
    state: tauri::State<'_, App>,
    aura: AuraSettings,
    password: Option<String>,
) -> Result<String, String> {
    let pw = password
        .filter(|p| !p.is_empty())
        .or_else(|| state.secrets.get(AURA_KEY));
    tauri::async_runtime::spawn_blocking(move || {
        blast_aura::test_connection(&aura, pw.as_deref())
            .map(|i| {
…
```

### [APP-16] Commande save_audio

Enregistre la sortie audio, prise en compte au redémarrage.

`app/src-tauri/src/api.rs` ligne 379

```rust
#[tauri::command]
pub fn save_audio(
    state: tauri::State<'_, App>,
    device: Option<String>,
    cue_device: Option<String>,
    obs_device: Option<String>,
    normalize: bool,
    normalize_lufs: f32,
) -> Result<SettingsView, String> {
    let device = device.filter(|d| !d.is_empty());
    let cue_device = cue_device.filter(|d| !d.is_empty());
    let obs_device = obs_device
…
```

### [APP-17] Commande save_voice

Enregistre les réglages de Voice FX en conservant le choix du micro.

`app/src-tauri/src/api.rs` ligne 417

```rust
#[tauri::command]
pub fn save_voice(state: tauri::State<'_, App>, voice: VoiceSettings) -> Result<(), String> {
    state.commit(move |cfg| {
        let VoiceSettings {
            enabled,
            input_device,
            ..
        } = cfg.voice.clone();
        cfg.voice = VoiceSettings {
            enabled,
            input_device,
            ..voice
…
```

### [APP-18] Commande save_input

Enregistre le micro et son activation, pris en compte au redémarrage.

`app/src-tauri/src/api.rs` ligne 435

```rust
#[tauri::command]
pub fn save_input(
    state: tauri::State<'_, App>,
    enabled: bool,
    device: Option<String>,
) -> Result<SettingsView, String> {
    let device = device.filter(|d| !d.is_empty());
    state.commit(move |cfg| {
        cfg.voice.enabled = enabled;
        cfg.voice.input_device = device;
    })?;
    Ok(state.view(Some(
…
```

### [APP-19] Commande save_pad

Affecte un son à un pad.

`app/src-tauri/src/api.rs` ligne 452

```rust
#[tauri::command]
pub fn save_pad(state: tauri::State<'_, App>, pad: PadConfig) -> Result<(), String> {
    if pad.index >= PAD_COUNT {
        return Err("Pad inexistant.".into());
    }
    if !pad.path.is_file() {
        return Err(format!("Fichier introuvable : {}", pad.path.display()));
    }
    let mut pad = pad;
    if pad.name.trim().is_empty() {
        pad.name = pad
            .path
…
```

### [APP-20] Commande clear_pad

Vide un pad.

`app/src-tauri/src/api.rs` ligne 504

```rust
#[tauri::command]
pub fn clear_pad(state: tauri::State<'_, App>, index: u16) -> Result<(), String> {
    state.commit(move |cfg| cfg.soundboard.pads.retain(|p| p.index != index))
}
```

### [APP-21] Commande save_sfx_volume

Enregistre le volume de la Sound FX.

`app/src-tauri/src/api.rs` ligne 510

```rust
#[tauri::command]
pub fn save_sfx_volume(state: tauri::State<'_, App>, volume_db: f32) -> Result<(), String> {
    state.commit(move |cfg| cfg.soundboard.volume_db = volume_db.clamp(-60.0, 6.0))
}
```

### [APP-22] Commande save_master_preset

Choisit le préréglage du traitement antenne.

`app/src-tauri/src/api.rs` ligne 516

```rust
#[tauri::command]
pub fn save_master_preset(state: tauri::State<'_, App>, preset: String) -> Result<(), String> {
    if !blast_core::MASTER_PRESETS
        .iter()
        .any(|(id, _)| *id == preset)
    {
        return Err(format!("Préréglage inconnu : {preset}"));
    }
    state.commit(move |cfg| cfg.audio.master_preset = preset)
}
```

### [APP-23] Commande save_automation

Enregistre les règles de séparation et la durée de conservation.

`app/src-tauri/src/api.rs` ligne 528

```rust
#[tauri::command]
pub fn save_automation(
    state: tauri::State<'_, App>,
    automation: AutomationSettings,
) -> Result<SettingsView, String> {
    if automation.memory_size == 0 || automation.memory_size > 5000 {
        return Err(
            "La mémoire de l'historique doit être comprise entre 1 et 5000 passages.".into(),
        );
    }
    state.commit(move |cfg| cfg.automation = automation)?;
    Ok(state.view(None))
…
```

### [APP-24] Commande export_history

Exporte en CSV l'historique complet de la base, filtré par catégorie et par période.

`app/src-tauri/src/api.rs` ligne 586

```rust
#[tauri::command]
pub fn export_history(
    state: tauri::State<'_, App>,
    path: String,
    kind: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
) -> Result<usize, String> {
    let kind = match kind.as_deref() {
        None | Some("") | Some("all") => None,
        Some(k) => Some(Kind::parse(k).ok_or_else(|| format!("Catégorie inconnue : {k}"))?),
    };
…
```

### [APP-25] Informations de l'application

Version, dépôt, journal, dossier de réglages et préférences de mise à jour.

`app/src-tauri/src/api.rs` ligne 629

```rust
#[derive(Serialize)]
pub struct AppInfo {
    version: &'static str,
    repository: String,
    releases: String,
    log_path: Option<String>,
    config_dir: Option<String>,
    updates: config::UpdateSettings,
    platform: &'static str,
    installer: Option<&'static str>,
}
```

### [APP-26] Commande app_info

Renvoie les informations de l'onglet À propos.

`app/src-tauri/src/api.rs` ligne 642

```rust
#[tauri::command]
pub fn app_info(state: tauri::State<'_, App>) -> AppInfo {
    let updates = state
        .config
        .lock()
        .map(|c| c.updates.clone())
        .unwrap_or_default();
    AppInfo {
        version: update::CURRENT,
        repository: format!("https://github.com/{}", update::REPO),
        releases: update::releases_page(),
        log_path: journal::path().map(|p| p.display().to_string()),
…
```

### [APP-27] Commande check_update

Interroge GitHub ; au démarrage, ne signale que les versions plus récentes et non ignorées.

`app/src-tauri/src/api.rs` ligne 662

```rust
#[tauri::command]
pub async fn check_update(
    state: tauri::State<'_, App>,
    automatic: bool,
) -> Result<Option<update::UpdateInfo>, String> {
    let skipped = state
        .config
        .lock()
        .ok()
        .and_then(|c| c.updates.skipped.clone());
    let info = tauri::async_runtime::spawn_blocking(update::check)
        .await
…
```

### [APP-28] Commande save_updates

Enregistre la vérification au démarrage et la version ignorée.

`app/src-tauri/src/api.rs` ligne 812

```rust
#[tauri::command]
pub fn save_updates(
    state: tauri::State<'_, App>,
    check_on_start: Option<bool>,
    skip: Option<String>,
) -> Result<(), String> {
    state.commit(move |cfg| {
        if let Some(v) = check_on_start {
            cfg.updates.check_on_start = v;
        }
        if skip.is_some() {
            cfg.updates.skipped = skip;
…
```

### [APP-29] Commande open_link

Ouvre dans le navigateur un lien du dépôt GitHub, et seulement celui-ci.

`app/src-tauri/src/api.rs` ligne 829

```rust
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    let allowed = format!("https://github.com/{}", update::REPO);
    if url != allowed && !url.starts_with(&format!("{allowed}/")) {
        return Err("Lien non autorisé.".into());
    }
    open::that_detached(&url).map_err(|e| e.to_string())
}
```

### [APP-30] Commande open_folder

Ouvre le dossier du journal ou des réglages.

`app/src-tauri/src/api.rs` ligne 839

```rust
#[tauri::command]
pub fn open_folder(state: tauri::State<'_, App>, which: String) -> Result<(), String> {
    let dir = match which.as_str() {
        "config" => state.config_path.parent().map(PathBuf::from),
        "log" => journal::path().and_then(|p| p.parent().map(PathBuf::from)),
        _ => None,
    }
    .ok_or("Dossier inconnu.")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    open::that_detached(&dir).map_err(|e| e.to_string())
}
```

### [APP-31] Commande save_categories

Enregistre les mots-clés de dossier des jingles et des pubs ; la playlist est reclassée aussitôt.

`app/src-tauri/src/api.rs` ligne 543

```rust
#[tauri::command]
pub fn save_categories(
    state: tauri::State<'_, App>,
    categories: CategorySettings,
) -> Result<SettingsView, String> {
    let clean = |list: Vec<String>| -> Vec<String> {
        list.into_iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .collect()
    };
    let categories = CategorySettings {
…
```

### [APP-32] Commande save_jingles

Enregistre le dossier des jingles (vérifié) et leur volume.

`app/src-tauri/src/api.rs` ligne 564

```rust
#[tauri::command]
pub fn save_jingles(
    state: tauri::State<'_, App>,
    dirs: Option<Vec<PathBuf>>,
    volume_db: Option<f32>,
) -> Result<(), String> {
    if let Some(d) = &dirs {
        if let Some(missing) = d.iter().find(|p| !p.is_dir()) {
            return Err(format!("Dossier introuvable : {}", missing.display()));
        }
    }
    state.commit(move |cfg| {
…
```

### [APP-33] Formats d'image de fond

JPEG, PNG, WebP et AVIF.

`app/src-tauri/src/api.rs` ligne 852

```rust
const IMAGE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "avif"];
```

### [APP-34] Poids maximal de l'image de fond

40 Mo.

`app/src-tauri/src/api.rs` ligne 854

```rust
const MAX_IMAGE_BYTES: u64 = 40 * 1024 * 1024;
```

### [APP-35] Vue de l'apparence

Réglages du verre dépoli et chemin de l'image de fond copiée.

`app/src-tauri/src/api.rs` ligne 857

```rust
#[derive(Serialize)]
pub struct AppearanceView {
    settings: AppearanceSettings,
    image: Option<String>,
}
```

### [APP-36] Calcul de la vue d'apparence

Lit les réglages et vérifie que l'image de fond existe encore ; gère le dossier de BLAST où l'image est copiée et le ménage des anciennes images.

`app/src-tauri/src/api.rs` ligne 872

```rust
fn appearance_view(&self) -> AppearanceView {
    let settings = self
        .config
        .lock()
        .map(|c| c.appearance.clone())
        .unwrap_or_default();
    let image = settings
        .background
        .as_ref()
        .map(|name| self.config_dir().join(name))
        .filter(|p| p.is_file())
        .map(|p| p.display().to_string());
…
```

### [APP-37] Commande get_appearance

Renvoie l'apparence au démarrage de l'interface.

`app/src-tauri/src/api.rs` ligne 901

```rust
#[tauri::command]
pub fn get_appearance(state: tauri::State<'_, App>) -> AppearanceView {
    state.appearance_view()
}
```

### [APP-38] Commande save_appearance

Enregistre activation, flou, opacité et assombrissement, bornés à des valeurs sûres.

`app/src-tauri/src/api.rs` ligne 907

```rust
#[tauri::command]
pub fn save_appearance(
    state: tauri::State<'_, App>,
    appearance: AppearanceSettings,
) -> Result<AppearanceView, String> {
    let appearance = appearance.clamped();
    state.commit(move |cfg| {
        cfg.appearance = AppearanceSettings {
            background: cfg.appearance.background.clone(),
            ..appearance
        }
    })?;
…
```

### [APP-39] Commande set_background

Copie l'image choisie dans le dossier de BLAST sous un nom unique, active le verre et supprime l'image précédente.

`app/src-tauri/src/api.rs` ligne 923

```rust
#[tauri::command]
pub fn set_background(
    state: tauri::State<'_, App>,
    path: PathBuf,
) -> Result<AppearanceView, String> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .filter(|e| IMAGE_EXTENSIONS.contains(&e.as_str()))
        .ok_or("Format d'image non pris en charge (JPEG, PNG, WebP ou AVIF).")?;
    let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
    if size > MAX_IMAGE_BYTES {
…
```

### [APP-40] Commande clear_background

Retire l'image de fond ; le verre s'affiche alors sur un dégradé du thème.

`app/src-tauri/src/api.rs` ligne 951

```rust
#[tauri::command]
pub fn clear_background(state: tauri::State<'_, App>) -> Result<AppearanceView, String> {
    state.commit(|cfg| cfg.appearance.background = None)?;
    state.remove_backgrounds(None);
    Ok(state.appearance_view())
}
```

### [APP-41] Commande save_library_dirs

Enregistre les dossiers de la bibliothèque (vérifiés) ; le contrôleur les relit aussitôt.

`app/src-tauri/src/api.rs` ligne 959

```rust
#[tauri::command]
pub fn save_library_dirs(
    state: tauri::State<'_, App>,
    dirs: Vec<PathBuf>,
) -> Result<SettingsView, String> {
    if let Some(missing) = dirs.iter().find(|p| !p.is_dir()) {
        return Err(format!("Dossier introuvable : {}", missing.display()));
    }
    state.commit(move |cfg| cfg.library.dirs = dirs)?;
    Ok(state.view(None))
}
```

### [APP-42] Commande save_rotation

Valide puis enregistre catégories, grilles, planning et grille hors planning.

`app/src-tauri/src/api.rs` ligne 972

```rust
#[tauri::command]
pub fn save_rotation(
    state: tauri::State<'_, App>,
    rotation: blast_library::Rotation,
) -> Result<SettingsView, String> {
    rotation.validate()?;
    let mut rotation = rotation;
    rotation
        .schedule
        .resize(blast_library::SCHEDULE_SLOTS, String::new());
    state.commit(move |cfg| cfg.rotation = rotation)?;
    Ok(state.view(None))
…
```

### [APP-43] Commande rotation_counts

Compte les titres de la bibliothèque qui correspondent à des règles de catégorie, pour l'aperçu en direct.

`app/src-tauri/src/api.rs` ligne 987

```rust
#[tauri::command]
pub async fn rotation_counts(
    state: tauri::State<'_, App>,
    rules: Vec<blast_library::CategoryRule>,
) -> Result<Vec<[usize; 2]>, String> {
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::RotationTracks { reply })
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let tracks = rx
…
```

### [APP-44] Fermeture

À la sortie, demande au contrôleur d'écrire la playlist et attend jusqu'à 5 s.

`app/src-tauri/src/main.rs` ligne 203

```rust
fn on_event(handle: &tauri::AppHandle, event: tauri::RunEvent) {
    if matches!(event, tauri::RunEvent::Exit) {
        prepare_exit(handle);
    }
}
```

### [APP-45] Enregistrement du chat

Enregistre les réglages du chat ; le jeton Twitch et l'identifiant de session Social Stream Ninja vont au trousseau ; refuse d'activer Social Stream Ninja sans identifiant.

`app/src-tauri/src/api.rs` ligne 267

```rust
#[tauri::command]
pub fn save_chat(
    state: tauri::State<'_, App>,
    chat: crate::config::ChatSettings,
    token: Option<String>,
    forget_token: Option<bool>,
    ssn_session: Option<String>,
) -> Result<SettingsView, String> {
    if forget_token.unwrap_or(false) {
        state.secrets.delete(crate::secrets::CHAT_KEY);
    }
    let mut warning = state.store_password(
…
```

### [APP-46] Enregistrement du volume des platines

Garde le volume des deux platines dans les réglages, arrondi au demi-décibel, quand le curseur est relâché.

`app/src-tauri/src/api.rs` ligne 297

```rust
#[tauri::command]
pub fn save_deck_gains(state: tauri::State<'_, App>, gains: [f32; 2]) -> Result<(), String> {
    state.commit(move |cfg| cfg.audio.deck_gain_db = gains.map(|g| (g * 2.0).round() / 2.0))
}
```

### [APP-47] Pochette d'une platine

Commande deck_cover : demande au contrôleur la pochette chargée et la renvoie en binaire brut (vide s'il n'y en a pas).

`app/src-tauri/src/api.rs` ligne 303

```rust
#[tauri::command]
pub async fn deck_cover(
    state: tauri::State<'_, App>,
    deck: crate::controller::Deck,
) -> Result<tauri::ipc::Response, String> {
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::Cover { deck, reply })
        .map_err(|e| e.to_string())?;
    let cover = tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(2))
…
```

### [APP-48] Installer la mise à jour

Refuse pendant la diffusion, micro ouvert ou platine en lecture ; télécharge le paquet signé, vérifie la signature, prépare l'arrêt, installe puis redémarre BLAST.

`app/src-tauri/src/api.rs` ligne 745

```rust
#[tauri::command]
pub async fn install_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, App>,
) -> Result<(), String> {
    use tauri::Emitter;
    use tauri_plugin_updater::UpdaterExt;
    if update::installer().is_none() {
        return Err("Cette copie de BLAST a été compilée depuis les sources : mets-la à jour avec git pull et le script d'installation.".into());
    }
    let busy = |state: &tauri::State<'_, App>| -> Result<(), String> {
        let (reply, rx) = crossbeam_channel::bounded(1);
…
```

### [APP-49] Préparer la fermeture

Arrête le serveur Icecast lancé par BLAST et enregistre la playlist ; utilisé à la fermeture et avant une mise à jour.

`app/src-tauri/src/main.rs` ligne 216

```rust
pub(crate) fn prepare_exit(handle: &tauri::AppHandle) {
    use tauri_plugin_window_state::AppHandleExt;
    let _ = handle.save_window_state(window_flags());
    let Some(state) = handle.try_state::<api::App>() else {
        return;
    };
    let servers = state
        .config
        .lock()
        .map(|c| c.icecast.servers.clone())
        .unwrap_or_default();
    state.ice.stop_on_exit(&servers);
…
```

### [APP-50] Progression du téléchargement

Évènement envoyé environ tous les 256 Ko : octets reçus et taille totale.

`app/src-tauri/src/api.rs` ligne 809

```rust
pub const EV_UPDATE_PROGRESS: &str = "blast://update-progress";
```

### [APP-51] Enregistrer la disposition

Garde dans la configuration la disposition des bureaux A/B/C envoyée par l'interface, après vérification.

`app/src-tauri/src/api.rs` ligne 697

```rust
#[tauri::command]
pub fn save_layout(state: tauri::State<'_, App>, layout: String) -> Result<(), String> {
    if !crate::config::valid_layout(&layout) {
        return Err("Disposition invalide.".into());
    }
    state.commit(move |cfg| cfg.layout = Some(layout))
}
```

### [APP-52] État des raccourcis

Raccourcis en vigueur, raccourcis globaux refusés et session Wayland.

`app/src-tauri/src/api.rs` ligne 706

```rust
#[derive(Serialize)]
pub struct HotkeyStatus {
    bindings: Vec<crate::config::Binding>,
    errors: Vec<String>,
    wayland: bool,
}
```

### [APP-53] Enregistrer les raccourcis

Vérifie la liste, réenregistre les raccourcis globaux et la garde dans les réglages ; sans liste, revient aux raccourcis d'origine.

`app/src-tauri/src/api.rs` ligne 714

```rust
#[tauri::command]
pub fn save_shortcuts(
    app: tauri::AppHandle,
    state: tauri::State<'_, App>,
    bindings: Option<Vec<crate::config::Binding>>,
) -> Result<HotkeyStatus, String> {
    if bindings
        .as_deref()
        .is_some_and(|b| !crate::config::valid_bindings(b))
    {
        return Err("Raccourcis invalides.".into());
    }
…
```

### [APP-54] Lire l'état des raccourcis

Raccourcis en vigueur et problèmes éventuels des raccourcis globaux.

`app/src-tauri/src/api.rs` ligne 735

```rust
#[tauri::command]
pub fn hotkey_status(app: tauri::AppHandle, state: tauri::State<'_, App>) -> HotkeyStatus {
    HotkeyStatus {
        bindings: state.shortcuts(),
        errors: crate::hotkeys::errors(&app),
        wayland: crate::hotkeys::wayland(),
    }
}
```

### [APP-55] Enregistrer le style d'un pad

Mode et couleur d'un pad, contrôlés avant enregistrement.

`app/src-tauri/src/api.rs` ligne 484

```rust
#[tauri::command]
pub fn save_pad_style(
    state: tauri::State<'_, App>,
    index: u16,
    mode: String,
    color: String,
) -> Result<(), String> {
    if !crate::config::PAD_MODES.contains(&mode.as_str()) || !crate::config::valid_pad_color(&color)
    {
        return Err("Réglage de pad invalide.".into());
    }
    state.commit(move |cfg| {
…
```

### [APP-56] Enregistrer Antenne FM

Réglages contrôlés et nettoyés avant enregistrement.

`app/src-tauri/src/api.rs` ligne 1030

```rust
#[tauri::command]
pub fn save_antenna(
    state: tauri::State<'_, App>,
    antenna: crate::config::AntennaSettings,
) -> Result<SettingsView, String> {
    let mut antenna = antenna;
    antenna.sanitize()?;
    state.commit(move |cfg| cfg.antenna = antenna)?;
    Ok(state.view(None))
}
```

### [APP-57] Tester le RDS

Envoie au codeur le PS et un RadioText d'essai, hors du fil de l'interface.

`app/src-tauri/src/api.rs` ligne 1225

```rust
#[tauri::command]
pub async fn test_rds(antenna: crate::config::AntennaSettings) -> Result<String, String> {
    let mut a = antenna;
    a.rds_enabled = true;
    a.sanitize()?;
    let target = a.rds_target().ok_or("Codeur RDS non configuré.")?;
    let station = if a.rds_station.is_empty() {
        a.rds_ps.clone()
    } else {
        a.rds_station.clone()
    };
    let rt = blast_cast::rds::render_radiotext(&a.rds_rt, "BLAST", "Test RDS", &station);
…
```

### [APP-58] Commande midi_ports

Appareils MIDI disponibles et ouverts.

`app/src-tauri/src/api.rs` ligne 1249

```rust
#[tauri::command]
pub fn midi_ports(midi: tauri::State<'_, crate::midi::Midi>) -> crate::midi::MidiPorts {
    midi.ports()
}
```

### [APP-59] Commande save_midi

Nettoie, ouvre les appareils choisis et enregistre ; un appareil introuvable est signalé sans bloquer l'enregistrement.

`app/src-tauri/src/api.rs` ligne 1255

```rust
#[tauri::command]
pub fn save_midi(
    app: tauri::AppHandle,
    state: tauri::State<'_, App>,
    midi: tauri::State<'_, crate::midi::Midi>,
    settings: crate::config::MidiSettings,
) -> Result<SettingsView, String> {
    let mut settings = settings;
    settings.sanitize();
    let warning = midi
        .open(&app, settings.input.as_deref(), settings.output.as_deref())
        .err();
…
```

### [APP-60] Commande midi_send

Envoie au plus 256 messages aux voyants.

`app/src-tauri/src/api.rs` ligne 1272

```rust
#[tauri::command]
pub fn midi_send(
    midi: tauri::State<'_, crate::midi::Midi>,
    msgs: Vec<crate::midi::MidiMsg>,
) -> Result<(), String> {
    if msgs.len() > 256 {
        return Err("trop de messages MIDI".into());
    }
    midi.send(&msgs)
}
```

### [APP-61] Commande deck_wave

Renvoie à l'interface les crêtes de l'onde du titre chargé sur une platine, en binaire brut.

`app/src-tauri/src/api.rs` ligne 326

```rust
#[tauri::command]
pub async fn deck_wave(
    state: tauri::State<'_, App>,
    deck: crate::controller::Deck,
) -> Result<tauri::ipc::Response, String> {
    let (reply, rx) = crossbeam_channel::bounded(1);
    state
        .tx
        .send(UiCommand::Wave { deck, reply })
        .map_err(|e| e.to_string())?;
    let peaks = tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(2))
…
```

### [APP-62] Commande save_voicetrack

Enregistre les réglages du voice tracking après les avoir bornés.

`app/src-tauri/src/api.rs` ligne 1213

```rust
#[tauri::command]
pub fn save_voicetrack(
    state: tauri::State<'_, App>,
    voicetrack: crate::config::VoiceTrackSettings,
) -> Result<SettingsView, String> {
    let mut voicetrack = voicetrack;
    voicetrack.sanitize();
    state.commit(move |cfg| cfg.voicetrack = voicetrack)?;
    Ok(state.view(None))
}
```

### [APP-63] Commande save_database

Vérifie les réglages de la base, range le mot de passe dans le trousseau et enregistre.

`app/src-tauri/src/api.rs` ligne 1042

```rust
#[tauri::command]
pub fn save_database(
    state: tauri::State<'_, App>,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<SettingsView, String> {
    let mut database = database;
    database.validate()?;
    let warning = state.store_password(crate::secrets::DB_KEY, password);
    state.commit(move |cfg| cfg.database = database)?;
    Ok(state.view(warning))
}
```

### [APP-64] Paramètres de test

Construit la connexion MariaDB à partir du formulaire, avec le mot de passe saisi ou celui du trousseau.

`app/src-tauri/src/api.rs` ligne 1056

```rust
fn mysql_config(
    state: &App,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<blast_library::MysqlConfig, String> {
    let mut database = database;
    database.backend = crate::config::DbBackend::Mysql;
    database.validate()?;
    let password = password
        .filter(|p| !p.is_empty())
        .or_else(|| state.secrets.get(crate::secrets::DB_KEY))
        .unwrap_or_default();
…
```

### [APP-65] Commande test_database

Se connecte, crée les tables si besoin et rend la version du serveur et le contenu de la base.

`app/src-tauri/src/api.rs` ligne 1072

```rust
#[tauri::command]
pub async fn test_database(
    state: tauri::State<'_, App>,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<String, String> {
    let cfg = mysql_config(&state, database, password)?;
    tauri::async_runtime::spawn_blocking(move || {
        let store = blast_library::MysqlStore::connect(&cfg, std::time::Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        let stats = store.stats().map_err(|e| e.to_string())?;
        Ok(format!(
…
```

### [APP-66] Commande copy_to_mysql

Copie la base SQLite du poste vers MariaDB puis demande au contrôleur de recharger.

`app/src-tauri/src/api.rs` ligne 1095

```rust
#[tauri::command]
pub async fn copy_to_mysql(
    state: tauri::State<'_, App>,
    database: crate::config::DatabaseSettings,
    password: Option<String>,
) -> Result<String, String> {
    let cfg = mysql_config(&state, database, password)?;
    let db_path = state.db_path.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let local = blast_library::SqliteStore::open(&db_path).map_err(|e| e.to_string())?;
        let mut remote =
            blast_library::MysqlStore::connect(&cfg, std::time::Duration::from_secs(5))
…
```

### [APP-67] Commande database_script

Rend le script SQL de création de la base.

`app/src-tauri/src/api.rs` ligne 1121

```rust
#[tauri::command]
pub fn database_script() -> &'static str {
    blast_library::MYSQL_SCRIPT
}
```

### [APP-68] Fenêtre mémorisée

Ce que le module window-state retient de la fenêtre : taille, position et agrandissement ; enregistré aussi avant une mise à jour ou un arrêt par BLAST.

`app/src-tauri/src/main.rs` ligne 210

```rust
pub(crate) fn window_flags() -> tauri_plugin_window_state::StateFlags {
    use tauri_plugin_window_state::StateFlags;
    StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED
}
```

### [APP-69] Commande reset_window

Efface l'état mémorisé de la fenêtre, la remet à 1280 × 820 et la centre.

`app/src-tauri/src/api.rs` ligne 1127

```rust
#[tauri::command]
pub fn reset_window(window: tauri::WebviewWindow) -> Result<(), String> {
    use tauri_plugin_window_state::AppHandleExt;
    let app = window.app_handle();
    if let Ok(dir) = app.path().app_config_dir() {
        let _ = std::fs::remove_file(dir.join(app.filename()));
    }
    let _ = window.unmaximize();
    window
        .set_size(tauri::LogicalSize::new(1280.0, 820.0))
        .and_then(|_| window.center())
        .map_err(|e| e.to_string())
…
```

### [APP-70] Commande save_aura_audio

Vérifie le port et, en réseau, la présence du mot de passe Aura, puis enregistre.

`app/src-tauri/src/api.rs` ligne 1194

```rust
#[tauri::command]
pub fn save_aura_audio(
    state: tauri::State<'_, App>,
    aura_audio: crate::config::AuraAudioSettings,
) -> Result<SettingsView, String> {
    if aura_audio.port < 1024 {
        return Err("Choisis un port entre 1024 et 65535.".into());
    }
    if aura_audio.enabled && aura_audio.network && !state.secrets.has(AURA_KEY) {
        return Err(
            "En réseau, LENS se connecte avec le mot de passe Aura : enregistre-le d'abord ci-dessus."
                .into(),
…
```

### [APP-71] Commande save_blind_test

Vérifie et enregistre les réglages du blind test.

`app/src-tauri/src/api.rs` ligne 1142

```rust
#[tauri::command]
pub fn save_blind_test(
    state: tauri::State<'_, App>,
    blind_test: crate::config::BlindTestSettings,
) -> Result<SettingsView, String> {
    let mut blind_test = blind_test;
    blind_test.sanitize();
    state.commit(move |cfg| cfg.blind_test = blind_test)?;
    Ok(state.view(None))
}
```

### [APP-72] Enregistrer les réglages Eva

Vérifie l'adresse, range la clé dans le trousseau et refuse l'activation sans clé.

`app/src-tauri/src/api.rs` ligne 1154

```rust
#[tauri::command]
pub fn save_eva(
    state: tauri::State<'_, App>,
    eva: crate::config::EvaSettings,
    key: Option<String>,
) -> Result<SettingsView, String> {
    let mut eva = eva;
    eva.validate()?;
    let key = key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty());
    let warning = state.store_password(crate::secrets::EVA_KEY, key);
    if eva.enabled && !state.secrets.has(crate::secrets::EVA_KEY) {
        return Err(
…
```

### [APP-73] Tester Eva

Envoie un signal de fin hors partie : un refus d'Eva (409) prouve que la clé est bonne, un 401 qu'elle est refusée.

`app/src-tauri/src/api.rs` ligne 1175

```rust
#[tauri::command]
pub async fn test_eva(
    state: tauri::State<'_, App>,
    eva: crate::config::EvaSettings,
    key: Option<String>,
) -> Result<String, String> {
    let mut eva = eva;
    eva.validate()?;
    let key = key
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .or_else(|| state.secrets.get(crate::secrets::EVA_KEY))
…
```


## CFG

Réglages enregistrés (config.toml)

### [CFG-01] Réglages audio

Sortie audio choisie et préréglage du traitement antenne.

`app/src-tauri/src/config.rs` ligne 7

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    pub device: Option<String>,
    pub master_preset: String,
    pub deck_gain_db: [f32; 2],
    pub cue_device: Option<String>,
    pub obs_device: Option<String>,
    pub normalize: bool,
    pub normalize_lufs: f32,
}
```

### [CFG-02] Réglages Voice FX

Micro, gains, ducking, égaliseur, passe-haut, retour et préréglage de voix.

`app/src-tauri/src/config.rs` ligne 46

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceSettings {
    pub enabled: bool,
    pub input_device: Option<String>,
    pub mic_gain_db: f32,
    pub music_gain_db: f32,
    pub duck: bool,
    pub duck_db: f32,
    pub duck_attack_ms: u32,
    pub duck_release_ms: u32,
    pub low_db: f32,
…
```

### [CFG-03] Pad

Numéro, nom, fichier et couleur d'un pad.

`app/src-tauri/src/config.rs` ligne 175

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PadConfig {
    pub index: u16,
    pub name: String,
    pub path: PathBuf,
    pub color: String,
    pub mode: String,
}
```

### [CFG-04] Réglages Sound FX

Volume général et liste des pads.

`app/src-tauri/src/config.rs` ligne 195

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundboardSettings {
    pub volume_db: f32,
    pub pads: Vec<PadConfig>,
}
```

### [CFG-05] Nombre de pads

36 pads, en trois pages de 12.

`app/src-tauri/src/config.rs` ligne 203

```rust
pub const PAD_COUNT: u16 = 36;
```

### [CFG-06] Réglages d'automation

Règles de séparation, durée de conservation de l'historique et nombre de passages gardés en mémoire par catégorie (200 par défaut).

`app/src-tauri/src/config.rs` ligne 206

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutomationSettings {
    pub rules: blast_library::SeparationRules,
    pub history_days: u32,
    pub memory_size: u32,
}
```

### [CFG-07] Réglages de mise à jour

Vérification au démarrage et version ignorée.

`app/src-tauri/src/config.rs` ligne 262

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    pub check_on_start: bool,
    pub skipped: Option<String>,
}
```

### [CFG-08] Réglages complets

Contenu de config.toml ; aucun mot de passe n'y figure.

`app/src-tauri/src/config.rs` ligne 312

```rust

```

### [CFG-09] Chargement

Lit config.toml ; un fichier illisible est mis de côté et remplacé par les valeurs par défaut.

`app/src-tauri/src/config.rs` ligne 935

```rust
pub fn load(path: &Path) -> (AppConfig, Option<String>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (AppConfig::default(), None);
    };
    match toml::from_str(&text) {
        Ok(cfg) => (cfg, None),
        Err(e) => {
            let backup: PathBuf = path.with_extension("toml.bad");
            let _ = std::fs::rename(path, &backup);
            (
                AppConfig::default(),
                Some(format!(
…
```

### [CFG-10] Enregistrement

Écrit config.toml via un fichier temporaire renommé, pour ne jamais laisser de fichier à moitié écrit.

`app/src-tauri/src/config.rs` ligne 956

```rust
pub fn save(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}
```

### [CFG-11] Réglages des catégories

Mots-clés de dossier qui classent un fichier en jingle ou en pub.

`app/src-tauri/src/config.rs` ligne 225

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CategorySettings {
    pub jingle_keywords: Vec<String>,
    pub pub_keywords: Vec<String>,
    #[serde(skip)]
    pub overrides: std::sync::Arc<std::collections::HashMap<String, blast_library::Kind>>,
}
```

### [CFG-12] Réglages des jingles

Dossier de la box à jingles et volume des jingles.

`app/src-tauri/src/config.rs` ligne 245

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JingleSettings {
    pub dirs: Vec<PathBuf>,
    pub volume_db: f32,
}
```

### [CFG-13] Réglages d'apparence

Verre dépoli activé ou non, flou, opacité des panneaux, assombrissement du fond et image de fond.

`app/src-tauri/src/config.rs` ligne 320

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub glass: bool,
    pub blur: f64,
    pub opacity: f64,
    pub dim: f64,
    pub background: Option<String>,
}
```

### [CFG-14] Réglages de la bibliothèque

Dossiers de musique lus pour alimenter les grilles.

`app/src-tauri/src/config.rs` ligne 313

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibrarySettings {
    pub dirs: Vec<PathBuf>,
}
```

### [CFG-15] Profil d'un serveur Icecast

Nom, local ou distant, dossier d'installation, exécutable, fichier de configuration, adresse, port, HTTPS, identifiant admin, lancement au démarrage, arrêt à la fermeture et, pour un serveur distant, connexion SSH. Le mot de passe admin est dans le trousseau.

`app/src-tauri/src/config.rs` ligne 352

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IceServerProfile {
    pub id: String,
    pub name: String,
    pub remote: bool,
    pub install_dir: Option<PathBuf>,
    pub exe: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub host: String,
    pub port: u16,
    pub https: bool,
…
```

### [CFG-16] Serveurs Icecast

Liste des profils de serveurs Icecast.

`app/src-tauri/src/config.rs` ligne 391

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IcecastSettings {
    pub servers: Vec<IceServerProfile>,
}
```

### [CFG-17] Réglages du chat

Sources actives (Twitch direct, Social Stream Ninja), chaîne, compte qui écrit, connexion au démarrage, annonce des titres, commandes actives et limite de demandes par viewer.

`app/src-tauri/src/config.rs` ligne 279

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatSettings {
    pub twitch_enabled: bool,
    pub ssn_enabled: bool,
    pub channel: String,
    pub bot_login: String,
    pub autoconnect: bool,
    pub announce: bool,
    pub cmd_np: bool,
    pub cmd_request: bool,
    pub cmd_sfx: bool,
…
```

### [CFG-18] Taille maximale d'une disposition

Une disposition de bureaux enregistrée ne peut pas dépasser 32 Ko.

`app/src-tauri/src/config.rs` ligne 926

```rust
pub const LAYOUT_MAX_BYTES: usize = 32 * 1024;
```

### [CFG-19] Disposition valide

Disposition acceptée si c'est un objet JSON de taille raisonnable ; sinon les préréglages sont utilisés.

`app/src-tauri/src/config.rs` ligne 929

```rust
pub fn valid_layout(json: &str) -> bool {
    json.len() <= LAYOUT_MAX_BYTES
        && serde_json::from_str::<serde_json::Value>(json).is_ok_and(|v| v.is_object())
}
```

### [CFG-20] Raccourci clavier

Action, combinaison en touches physiques (indépendante du clavier AZERTY/QWERTY), libellé affiché et option globale.

`app/src-tauri/src/config.rs` ligne 828

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Binding {
    pub action: String,
    pub code: String,
    pub label: String,
    pub global: bool,
}
```

### [CFG-21] Raccourcis d'origine

F1 à F12 pour les emplacements de pads, Espace pour parler, M pour le verrou, Ctrl+1/2/3 pour les bureaux.

`app/src-tauri/src/config.rs` ligne 838

```rust
pub fn default_shortcuts() -> Vec<Binding> {
    let bind = |action: String, code: &str, label: &str| Binding {
        action,
        code: code.into(),
        label: label.into(),
        global: false,
    };
    let mut list: Vec<Binding> = (1..=12)
        .map(|n| bind(format!("slot:{n}"), &format!("F{n}"), &format!("F{n}")))
        .collect();
    list.push(bind("ptt".into(), "Space", "Espace"));
    list.push(bind("lock".into(), "", "M"));
…
```

### [CFG-22] Nombre maximal de raccourcis

256 raccourcis au plus.

`app/src-tauri/src/config.rs` ligne 862

```rust
pub const SHORTCUTS_MAX: usize = 256;
```

### [CFG-23] Actions autorisées

Liste fermée : antenne, bureaux, platines, emplacements 1 à 12, pads existants, jingles (par chemin) et commandes OBS / LENS (scènes 1 à 9).

`app/src-tauri/src/config.rs` ligne 865

```rust
pub fn valid_action(action: &str) -> bool {
    const FIXED: &[&str] = &[
        "ptt",
        "lock",
        "fade",
        "automix",
        "stop_sfx",
        "desk:A",
        "desk:B",
        "desk:C",
        "deck:A:play",
        "deck:A:pause",
…
```

### [CFG-24] Raccourcis valides

Actions connues, combinaisons courtes faites de lettres, chiffres et +, pas de raccourci global sans touche physique.

`app/src-tauri/src/config.rs` ligne 912

```rust
pub fn valid_bindings(list: &[Binding]) -> bool {
    list.len() <= SHORTCUTS_MAX
        && list.iter().all(|b| {
            valid_action(&b.action)
                && b.code.len() <= 64
                && b.label.chars().count() <= 48
                && b.code
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '+')
                && !(b.global && b.code.is_empty())
        })
}
```

### [CFG-25] Preset de voix perso

Nom, preset de base, égaliseur, coupe-bas et réglages de porte et de compresseur enregistrés par l'utilisateur.

`app/src-tauri/src/config.rs` ligne 70

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoicePreset {
    pub name: String,
    pub base: String,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
    pub highpass: bool,
    pub dyn_auto: bool,
    pub gate_db: f32,
    pub comp_amount: f32,
…
```

### [CFG-26] Limites des presets perso

Préfixe « perso: » de l'identifiant choisi et 40 presets au plus.

`app/src-tauri/src/config.rs` ligne 101

```rust
pub const CUSTOM_PRESET_PREFIX: &str = "perso:";
```

### [CFG-27] Nettoyage des réglages de voix

Écarte les presets perso sans nom, en double ou sur une base inconnue, revient à « naturel » si le preset choisi n'existe plus, borne porte et compression.

`app/src-tauri/src/config.rs` ligne 106

```rust
pub fn sanitize(&mut self) {
    let known = |id: &str| blast_core::VOICE_PRESETS.iter().any(|(k, _)| *k == id);
    let mut seen = std::collections::HashSet::new();
    self.custom_presets.retain(|p| {
        let name = p.name.trim();
        !name.is_empty()
            && name.chars().count() <= 40
            && known(&p.base)
            && seen.insert(name.to_lowercase())
    });
    self.custom_presets.truncate(CUSTOM_PRESETS_MAX);
    for p in &mut self.custom_presets {
…
```

### [CFG-28] Paramètres de la voix

Résout le preset choisi, perso compris, puis applique la porte et le compresseur manuels si le réglage automatique est coupé.

`app/src-tauri/src/config.rs` ligne 132

```rust
pub fn voice_params(&self) -> blast_core::VoiceParams {
    let base = match self.preset.strip_prefix(CUSTOM_PRESET_PREFIX) {
        Some(n) => self
            .custom_presets
            .iter()
            .find(|p| p.name == n)
            .map_or("naturel", |p| p.base.as_str()),
        None => self.preset.as_str(),
    };
    let mut p = blast_core::voice_preset(base);
    if !self.dyn_auto {
        blast_core::voice_dynamics(&mut p, self.gate_db, self.comp_amount);
…
```

### [CFG-29] Modes de pad

normal, boucle (loop) et maintenu (hold).

`app/src-tauri/src/config.rs` ligne 186

```rust
pub const PAD_MODES: &[&str] = &["normal", "loop", "hold"];
```

### [CFG-30] Couleur de pad valide

Accepte une couleur #rrggbb ou aucune.

`app/src-tauri/src/config.rs` ligne 189

```rust
pub fn valid_pad_color(c: &str) -> bool {
    c.is_empty()
        || (c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()))
}
```

### [CFG-31] Plage du niveau visé

Niveau d'égalisation accepté entre −30 et −8 LUFS.

`app/src-tauri/src/config.rs` ligne 20

```rust
pub const NORMALIZE_LUFS_RANGE: (f32, f32) = (-30.0, -8.0);
```

### [CFG-32] Niveau d'égalisation actif

Niveau visé borné quand l'égalisation est cochée, rien sinon.

`app/src-tauri/src/config.rs` ligne 24

```rust
pub fn normalize_target(&self) -> Option<f32> {
    let (lo, hi) = NORMALIZE_LUFS_RANGE;
    (self.normalize && self.normalize_lufs.is_finite())
        .then(|| self.normalize_lufs.clamp(lo, hi))
}
```

### [CFG-33] Réglages Antenne FM

Alarme de silence (seuil, délai, action, secours, seulement en diffusion), codeur RDS (liaison, protocole, PS, RadioText, nom hors morceau) et carte son de l'émetteur.

`app/src-tauri/src/config.rs` ligne 699

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AntennaSettings {
    pub silence_enabled: bool,
    pub silence_db: f32,
    pub silence_secs: u32,
    pub silence_only_on_air: bool,
    pub silence_action: String,
    pub silence_file: Option<PathBuf>,
    pub rds_enabled: bool,
    pub rds_link: String,
    pub rds_host: String,
…
```

### [CFG-34] Valeurs permises

Actions en cas de silence (alerte, titre suivant, secours) et vitesses du port série.

`app/src-tauri/src/config.rs` ligne 746

```rust
pub const SILENCE_ACTIONS: &[&str] = &["alert", "next", "file"];
```

### [CFG-35] Nettoyage Antenne FM

Borne seuil (−70 à −20 dBFS) et délai (2 à 300 s), retire les caractères de contrôle, raccourcit les textes, vide une sortie émetteur sans nom, refuse un réglage incomplet.

`app/src-tauri/src/config.rs` ligne 751

```rust
pub fn sanitize(&mut self) -> Result<(), String> {
    self.silence_db = if self.silence_db.is_finite() {
        self.silence_db.clamp(-70.0, -20.0)
    } else {
        -45.0
    };
    self.silence_secs = self.silence_secs.clamp(2, 300);
    if !SILENCE_ACTIONS.contains(&self.silence_action.as_str()) {
        self.silence_action = "alert".into();
    }
    if self.silence_enabled && self.silence_action == "file" && self.silence_file.is_none() {
        return Err("Choisis le fichier ou la playlist de secours.".into());
…
```

### [CFG-36] Cible RDS

Liaison au codeur quand le RDS est activé.

`app/src-tauri/src/config.rs` ligne 808

```rust
pub fn rds_target(&self) -> Option<blast_cast::rds::RdsTarget> {
    use blast_cast::rds::RdsTarget;
    if !self.rds_enabled {
        return None;
    }
    Some(if self.rds_link == "serial" {
        RdsTarget::Serial {
            path: self.rds_serial.clone(),
            baud: self.rds_baud,
        }
    } else {
        RdsTarget::Tcp {
…
```

### [CFG-37] Réglages MIDI

Entrée, sortie, voyants et liste des liaisons.

`app/src-tauri/src/config.rs` ligne 637

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MidiSettings {
    pub input: Option<String>,
    pub output: Option<String>,
    pub leds: bool,
    pub bindings: Vec<MidiBinding>,
}
```

### [CFG-38] Liaison MIDI

Action de BLAST liée à une note ou un CC sur un canal.

`app/src-tauri/src/config.rs` ligne 658

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiBinding {
    pub action: String,
    pub kind: crate::midi::MidiKind,
    pub channel: u8,
    pub number: u8,
}
```

### [CFG-39] Liaisons au plus

512 liaisons.

`app/src-tauri/src/config.rs` ligne 667

```rust
pub const MIDI_BINDINGS_MAX: usize = 512;
```

### [CFG-40] Nettoyage MIDI

Noms d'appareils sans caractère de contrôle, liaisons valides et sans doublon.

`app/src-tauri/src/config.rs` ligne 671

```rust
pub fn sanitize(&mut self) {
    let port = |p: &mut Option<String>| {
        *p = p
            .take()
            .map(|s| {
                s.chars()
                    .filter(|c| !c.is_control())
                    .take(200)
                    .collect::<String>()
            })
            .filter(|s| !s.trim().is_empty());
    };
…
```

### [CFG-41] Réglages du voice tracking

Avance de la voix sur la fin du titre, avance du titre suivant sur la fin de la voix, dossier des voix ; bornés de 0 à 30 s.

`app/src-tauri/src/config.rs` ligne 610

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceTrackSettings {
    pub lead_s: f32,
    pub next_s: f32,
    pub dir: Option<String>,
}
```

### [CFG-42] Type de base

SQLite locale ou MariaDB / MySQL.

`app/src-tauri/src/config.rs` ligne 531

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DbBackend {
    #[default]
    Sqlite,
    Mysql,
}
```

### [CFG-43] Réglages de la base

Type de base, serveur, port, base, utilisateur, TLS et certificat auto-signé ; le mot de passe est dans le trousseau.

`app/src-tauri/src/config.rs` ligne 540

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DatabaseSettings {
    pub backend: DbBackend,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub tls: bool,
    pub accept_invalid_certs: bool,
}
```

### [CFG-44] Vérification des réglages de la base

Exige serveur, port et utilisateur, et un nom de base fait de lettres, chiffres et _.

`app/src-tauri/src/config.rs` ligne 568

```rust
pub fn validate(&mut self) -> Result<(), String> {
    self.host = self.host.trim().to_string();
    self.database = self.database.trim().to_string();
    self.user = self.user.trim().to_string();
    if self.backend == DbBackend::Sqlite {
        return Ok(());
    }
    let ok = |s: &str| !s.is_empty() && s.len() <= 255 && !s.chars().any(char::is_control);
    if !ok(&self.host) || self.port == 0 {
        return Err("Indique l'adresse et le port du serveur MariaDB / MySQL.".into());
    }
    if !ok(&self.user) {
…
```

### [CFG-45] Réglages du son vers LENS

Envoi activé, mode réseau ou ce PC, port.

`app/src-tauri/src/config.rs` ligne 512

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuraAudioSettings {
    pub enabled: bool,
    pub network: bool,
    pub port: u16,
}
```

### [CFG-46] Réglages du blind test

Durée de l'extrait, texte de masque, délai de la réponse, jingle d'attente et enchaînement automatique (vide = à la main).

`app/src-tauri/src/config.rs` ligne 426

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlindTestSettings {
    pub extract_s: u32,
    pub mask: String,
    pub mask_title: String,
    pub reveal_delay_s: u32,
    pub wait_jingle: String,
    pub next_after_s: Option<u32>,
}
```

### [CFG-47] Vérification des réglages du blind test

Extrait de 20 à 30 s, délai de 60 s au plus, enchaînement de 2 à 60 s, masque de 64 caractères au plus sans caractères de contrôle.

`app/src-tauri/src/config.rs` ligne 452

```rust
pub fn sanitize(&mut self) {
    self.extract_s = self.extract_s.clamp(20, 30);
    self.reveal_delay_s = self.reveal_delay_s.min(60);
    self.next_after_s = self.next_after_s.map(|s| s.clamp(2, 60));
    self.mask = clean_mask(&self.mask, "Qui chante ?");
    self.mask_title = clean_mask(&self.mask_title, "Quel est ce titre ?");
    self.wait_jingle = self.wait_jingle.trim().to_string();
}
```

### [CFG-48] Adresse d'Eva par défaut

Point d'entrée de l'API d'Eva pour BLAST.

`app/src-tauri/src/config.rs` ligne 475

```rust
pub const EVA_URL: &str = "https://beta.black-lab.fr/api/eva/blast.php";
```

### [CFG-49] Réglages Eva

Envoi des manches activé ou non, et adresse de l'API. La clé n'est jamais dans la configuration.

`app/src-tauri/src/config.rs` ligne 478

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EvaSettings {
    pub enabled: bool,
    pub url: String,
}
```

### [CFG-50] Contrôle de l'adresse d'Eva

Adresse vide remplacée par celle par défaut ; seule une adresse https:// est acceptée.

`app/src-tauri/src/config.rs` ligne 496

```rust
pub fn validate(&mut self) -> Result<(), String> {
    self.url = self.url.trim().to_string();
    if self.url.is_empty() {
        self.url = EVA_URL.into();
    }
    if !self.url.starts_with("https://")
        || self.url.len() > 300
        || self.url.contains(char::is_whitespace)
    {
        return Err("L'adresse d'Eva doit commencer par https://.".into());
    }
    Ok(())
…
```


## SEC

Mots de passe dans le trousseau du système

### [SEC-01] Nom du service

Identifiant sous lequel les mots de passe sont rangés dans le trousseau.

`app/src-tauri/src/secrets.rs` ligne 4

```rust
const SERVICE: &str = "fr.black-lab.blast";
```

### [SEC-02] Lieu de rangement

Trousseau du système ou mémoire seule (avec la raison).

`app/src-tauri/src/secrets.rs` ligne 7

```rust
pub enum Stored {
    Keyring,
    Memory(String),
}
```

### [SEC-03] Trousseau

Lecture et écriture des mots de passe dans le trousseau, avec repli en mémoire.

`app/src-tauri/src/secrets.rs` ligne 13

```rust
#[derive(Default)]
pub struct Secrets {
    memory: Mutex<HashMap<String, String>>,
    last_error: Mutex<Option<String>>,
}
```

### [SEC-04] Clé d'une sortie

Nom de la clé du mot de passe d'une sortie de diffusion.

`app/src-tauri/src/secrets.rs` ligne 20

```rust
pub fn output_key(id: &str) -> String {
    format!("output:{id}")
}
```

### [SEC-05] Clé OBS

Nom de la clé du mot de passe OBS.

`app/src-tauri/src/secrets.rs` ligne 25

```rust
pub const AURA_KEY: &str = "aura";
```

### [SEC-06] Opérations du trousseau

Lire, tester, écrire, supprimer et décrire le lieu de rangement.

`app/src-tauri/src/secrets.rs` ligne 45

```rust
impl Secrets {
    pub fn get(&self, key: &str) -> Option<String> {
        if let Some(v) = self.memory.lock().ok()?.get(key) {
            return Some(v.clone());
        }
        keyring::Entry::new(SERVICE, key)
            .and_then(|e| e.get_password())
            .ok()
    }

    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some_and(|p| !p.is_empty())
…
```

### [SEC-07] Clé d'un serveur Icecast

Nom du mot de passe admin d'un serveur Icecast dans le trousseau.

`app/src-tauri/src/secrets.rs` ligne 40

```rust
pub fn ice_key(id: &str) -> String {
    format!("icecast:{id}")
}
```

### [SEC-08] Clé du jeton Twitch

Nom de l'entrée du trousseau qui garde le jeton du chat.

`app/src-tauri/src/secrets.rs` ligne 28

```rust
pub const CHAT_KEY: &str = "twitch";
```

### [SEC-09] Clé de la session Social Stream Ninja

Nom de l'entrée du trousseau qui garde l'identifiant de session : il permet d'écrire dans tes chats, il est donc traité comme un secret.

`app/src-tauri/src/secrets.rs` ligne 31

```rust
pub const SSN_KEY: &str = "ssn";
```

### [SEC-10] Clé du mot de passe MariaDB

Nom du mot de passe MariaDB dans le trousseau du système.

`app/src-tauri/src/secrets.rs` ligne 34

```rust
pub const DB_KEY: &str = "mysql";
```

### [SEC-11] Clé d'Eva

Nom de la clé d'Eva dans le trousseau du système.

`app/src-tauri/src/secrets.rs` ligne 37

```rust
pub const EVA_KEY: &str = "eva";
```


## ICM

Gestion des serveurs Icecast côté application

### [ICM-01] Sauvegardes gardées

Nombre de copies .bak gardées pour chaque icecast.xml modifié par BLAST.

`app/src-tauri/src/icecast.rs` ligne 18

```rust
const BACKUPS_KEPT: usize = 10;
```

### [ICM-02] Gestionnaire des serveurs

Processus Icecast suivis par BLAST, dossier de données (PID, console, journaux des copies) et dossier de réglages (copies de icecast.xml).

`app/src-tauri/src/icecast.rs` ligne 21

```rust
pub struct IceManager {
    running: Mutex<HashMap<String, Process>>,
    data_dir: PathBuf,
    config_dir: PathBuf,
}
```

### [ICM-03] Identifiant sûr

Lettres, chiffres, tirets et soulignés seulement : l'identifiant sert de nom de dossier.

`app/src-tauri/src/icecast.rs` ligne 28

```rust
fn safe_id(id: &str) -> Result<&str, String> {
    if id.is_empty()
        || id.len() > 64
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Identifiant de serveur invalide.".into());
    }
    Ok(id)
}
```

### [ICM-04] Dossier de travail

Dossier d'installation s'il existe, sinon le dossier de l'exécutable (son parent s'il s'appelle bin). Les chemins relatifs de icecast.xml en partent.

`app/src-tauri/src/icecast.rs` ligne 41

```rust
fn workdir(p: &IceServerProfile) -> Option<PathBuf> {
    if let Some(d) = p.install_dir.as_ref().filter(|d| d.is_dir()) {
        return Some(d.clone());
    }
    let parent = p.exe.as_ref()?.parent()?;
    let is_bin = parent
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("bin"));
    Some(if is_bin {
        parent.parent().unwrap_or(parent).to_path_buf()
    } else {
        parent.to_path_buf()
…
```

### [ICM-05] État d'un serveur local

En marche et lancé par BLAST ou non ; reprend le processus noté dans icecast.pid après un redémarrage de BLAST.

`app/src-tauri/src/icecast.rs` ligne 86

```rust
pub fn state(&self, id: &str) -> (bool, bool) {
    let Ok(mut map) = self.running.lock() else {
        return (false, false);
    };
    if let Some(p) = map.get_mut(id) {
        if p.alive() {
            return (true, p.owned());
        }
        map.remove(id);
        let _ = std::fs::remove_file(self.pid_file(id));
    }
    let pid = std::fs::read_to_string(self.pid_file(id))
…
```

### [ICM-06] Lancement

Vérifie l'exécutable et la configuration, la valide, crée le dossier des journaux, lance Icecast et note son PID. Un serveur distant se lance par SSH (commande ice_power).

`app/src-tauri/src/icecast.rs` ligne 108

```rust
pub fn start(&self, p: &IceServerProfile) -> Result<String, String> {
    if p.remote {
        return Err(
            "Le lancement d'un serveur distant demandera une connexion SSH (prochaine étape)."
                .into(),
        );
    }
    if self.state(&p.id).0 {
        return Ok("Icecast tourne déjà.".into());
    }
    let exe = p
        .exe
…
```

### [ICM-07] Arrêt

Arrête le processus lancé ou repris par BLAST ; un Icecast lancé comme service Windows n'est pas touché.

`app/src-tauri/src/icecast.rs` ligne 153

```rust
pub fn stop(&self, id: &str) -> Result<String, String> {
    let _ = self.state(id);
    let proc = self.running.lock().ok().and_then(|mut m| m.remove(id));
    let _ = std::fs::remove_file(self.pid_file(id));
    match proc {
        Some(mut p) => {
            p.stop()?;
            journal::info(format!("icecast {id} : arrêté"));
            Ok("Icecast arrêté.".into())
        }
        None => Err("BLAST ne trouve pas de processus Icecast lancé par lui. S'il tourne comme service Windows, arrête-le depuis les Services.".into()),
    }
…
```

### [ICM-08] Arrêt à la fermeture

À la fermeture de BLAST, arrête les serveurs locaux réglés ainsi et lancés par BLAST.

`app/src-tauri/src/icecast.rs` ligne 168

```rust
pub fn stop_on_exit(&self, profiles: &[IceServerProfile]) {
    for p in profiles.iter().filter(|p| p.stop_on_exit && !p.remote) {
        if self.state(&p.id) == (true, true) {
            let _ = self.stop(&p.id);
        }
    }
}
```

### [ICM-09] Vue d'un serveur

Profil, présence d'un mot de passe admin et indication d'une configuration copiée dans BLAST.

`app/src-tauri/src/icecast.rs` ligne 178

```rust
#[derive(Serialize)]
pub struct ServerView {
    #[serde(flatten)]
    profile: IceServerProfile,
    has_password: bool,
    managed: bool,
}
```

### [ICM-10] Vue de la fenêtre Icecast

Serveurs, installations détectées, emplacement des mots de passe et avertissement éventuel.

`app/src-tauri/src/icecast.rs` ligne 187

```rust
#[derive(Serialize)]
pub struct IceView {
    servers: Vec<ServerView>,
    detected: Vec<Install>,
    secret_store: String,
    warning: Option<String>,
}
```

### [ICM-11] État renvoyé à l'interface

Processus en marche, lancé par BLAST, serveur joignable, version, statistiques et message d'erreur.

`app/src-tauri/src/icecast.rs` ligne 196

```rust
#[derive(Serialize, Default)]
pub struct StatusView {
    running: bool,
    owned: bool,
    reachable: bool,
    server_id: Option<String>,
    stats: Option<ServerStats>,
    error: Option<String>,
    checked_at: u64,
}
```

### [ICM-12] Vue de la configuration

Configuration, chemin, droit d'écriture, copie gérée par BLAST, nombre de sauvegardes, avertissements et message.

`app/src-tauri/src/icecast.rs` ligne 208

```rust
#[derive(Serialize)]
pub struct ConfigView {
    config: IceConfig,
    path: String,
    writable: bool,
    managed: bool,
    backups: usize,
    warnings: Vec<String>,
    message: Option<String>,
}
```

### [ICM-13] Construction de la vue

Assemble la vue de la fenêtre Icecast à partir des réglages et du trousseau.

`app/src-tauri/src/icecast.rs` ligne 267

```rust
fn ice_view(&self, warning: Option<String>) -> IceView {
    let servers = self
        .config
        .lock()
        .map(|c| c.icecast.servers.clone())
        .unwrap_or_default();
    IceView {
        servers: servers
            .into_iter()
            .map(|p| ServerView {
                has_password: self.secrets.has(&ice_key(&p.id)),
                managed: p
…
```

### [ICM-14] Construction de la vue de configuration

Charge icecast.xml d'un serveur local, ou le lit par SSH sur un serveur distant.

`app/src-tauri/src/icecast.rs` ligne 292

```rust
fn ice_config_view(
    &self,
    p: &IceServerProfile,
    warnings: Vec<String>,
    message: Option<String>,
) -> Result<ConfigView, String> {
    if p.remote {
        if !p.ssh.enabled() {
            return Err("Pour modifier la configuration d'un serveur distant, renseigne la connexion SSH dans l'onglet CONNEXION. Le tableau de bord, les auditeurs et les actions admin fonctionnent sans.".into());
        }
        let doc = IceDocument::parse(&p.ssh.read_config()?)?;
        return Ok(ConfigView {
…
```

### [ICM-15] Commande ice_list

Renvoie la vue de la fenêtre Icecast.

`app/src-tauri/src/icecast.rs` ligne 357

```rust
#[tauri::command]
pub fn ice_list(state: tauri::State<'_, App>) -> IceView {
    state.ice_view(None)
}
```

### [ICM-16] Commande ice_detect

Cherche une installation dans un dossier donné, ou aux emplacements habituels.

`app/src-tauri/src/icecast.rs` ligne 363

```rust
#[tauri::command]
pub fn ice_detect(dir: Option<PathBuf>) -> Vec<Install> {
    match dir {
        Some(d) => blast_ice::find_in(&d).into_iter().collect(),
        None => blast_ice::detect(),
    }
}
```

### [ICM-17] Commande ice_save_server

Valide le profil et sa connexion SSH, crée son identifiant, cherche l'exécutable, reprend port, identifiant et mot de passe admin dans icecast.xml, range le mot de passe dans le trousseau, prévient si l'admin d'un hôte distant passe en HTTP.

`app/src-tauri/src/icecast.rs` ligne 372

```rust
#[tauri::command]
pub fn ice_save_server(
    state: tauri::State<'_, App>,
    server: IceServerProfile,
    password: Option<String>,
) -> Result<IceView, String> {
    let mut server = server;
    server.name = server.name.trim().to_string();
    server.host = server.host.trim().to_string();
    if server.name.is_empty() {
        return Err("Donne un nom à ce serveur.".into());
    }
…
```

### [ICM-18] Commande ice_delete_server

Arrête le serveur s'il a été lancé par BLAST, efface son mot de passe et son profil ; icecast.xml n'est pas supprimé.

`app/src-tauri/src/icecast.rs` ligne 446

```rust
#[tauri::command]
pub fn ice_delete_server(state: tauri::State<'_, App>, id: String) -> Result<IceView, String> {
    safe_id(&id)?;
    if state.ice.state(&id) == (true, true) {
        let _ = state.ice.stop(&id);
    }
    state.secrets.delete(&ice_key(&id));
    state.commit(|cfg| cfg.icecast.servers.retain(|s| s.id != id))?;
    Ok(state.ice_view(None))
}
```

### [ICM-19] Commande ice_status

Statistiques admin, sinon sonde publique, avec un message adapté (arrêté, en démarrage, mot de passe manquant ou refusé).

`app/src-tauri/src/icecast.rs` ligne 458

```rust
#[tauri::command]
pub async fn ice_status(app: tauri::AppHandle, id: String) -> Result<StatusView, String> {
    let state = app.state::<App>();
    let p = state.ice_profile(&id)?;
    let ep = state.ice_endpoint(&p);
    let has_password = !ep.password.is_empty();
    let app2 = app.clone();
    blocking(move || {
        let state = app2.state::<App>();
        let (running, owned) = if p.remote {
            (false, false)
        } else {
…
```

### [ICM-20] Commande ice_power

Démarre, arrête ou redémarre un serveur local, ou le service systemd d'un serveur distant par SSH.

`app/src-tauri/src/icecast.rs` ligne 522

```rust
#[tauri::command]
pub async fn ice_power(
    app: tauri::AppHandle,
    id: String,
    action: String,
) -> Result<String, String> {
    let p = app.state::<App>().ice_profile(&id)?;
    blocking(move || {
        let state = app.state::<App>();
        if p.remote {
            let r = p.ssh.power(&action);
            if r.is_ok() {
…
```

### [ICM-21] Commande ice_get_config

Renvoie la vue de la configuration d'un serveur, hors du fil de l'interface (lecture SSH possible).

`app/src-tauri/src/icecast.rs` ligne 555

```rust
#[tauri::command]
pub async fn ice_get_config(app: tauri::AppHandle, id: String) -> Result<ConfigView, String> {
    blocking(move || {
        let state = app.state::<App>();
        let p = state.ice_profile(&id)?;
        state.ice_config_view(&p, Vec::new(), None)
    })
    .await
}
```

### [ICM-22] Commande ice_save_config

Valide, vérifie le droit d'écriture, applique au document, relit le résultat, écrit avec sauvegarde (ou l'envoie par SSH), recopie identifiant, mot de passe admin et port dans le profil, puis redémarre si demandé.

`app/src-tauri/src/icecast.rs` ligne 566

```rust
#[tauri::command]
pub async fn ice_save_config(
    app: tauri::AppHandle,
    id: String,
    config: IceConfig,
    restart: bool,
) -> Result<ConfigView, String> {
    blocking(move || {
        let state = app.state::<App>();
        let p = state.ice_profile(&id)?;
        if p.remote {
            return save_remote_config(&state, &p, &config, restart);
…
```

### [ICM-23] Commande ice_adopt_config

Copie icecast.xml dans le dossier de réglages de BLAST avec des chemins absolus, pour le modifier sans droits administrateur ; l'original n'est pas touché.

`app/src-tauri/src/icecast.rs` ligne 661

```rust
#[tauri::command]
pub fn ice_adopt_config(state: tauri::State<'_, App>, id: String) -> Result<ConfigView, String> {
    let p = state.ice_profile(&id)?;
    let src = p
        .config_path
        .clone()
        .ok_or("Aucun fichier de configuration à copier.")?;
    let target = state.ice.managed_config(&p.id);
    if src == target {
        return state.ice_config_view(&p, Vec::new(), None);
    }
    let wd = workdir(&p).ok_or("Dossier d'installation introuvable.")?;
…
```

### [ICM-24] Commande ice_new_config

Crée une configuration neuve à mots de passe aléatoires dans le dossier de réglages de BLAST, avec les pages web et admin de l'installation.

`app/src-tauri/src/icecast.rs` ligne 694

```rust
#[tauri::command]
pub fn ice_new_config(state: tauri::State<'_, App>, id: String) -> Result<ConfigView, String> {
    let p = state.ice_profile(&id)?;
    if p.remote {
        return Err("Disponible pour un serveur local seulement.".into());
    }
    let target = state.ice.managed_config(&p.id);
    if target.exists() {
        return Err(format!(
            "Une configuration créée par BLAST existe déjà : {}",
            target.display()
        ));
…
```

### [ICM-25] Commande ice_listeners

Liste les auditeurs d'un mountpoint.

`app/src-tauri/src/icecast.rs` ligne 749

```rust
#[tauri::command]
pub async fn ice_listeners(
    app: tauri::AppHandle,
    id: String,
    mount: String,
) -> Result<Vec<Listener>, String> {
    let state = app.state::<App>();
    let ep = state.ice_endpoint(&state.ice_profile(&id)?);
    blocking(move || ep.listeners(&mount).map_err(|e| e.to_string())).await
}
```

### [ICM-26] Commande ice_admin

Exécute une action admin et la note dans le journal de BLAST.

`app/src-tauri/src/icecast.rs` ligne 761

```rust
#[tauri::command]
pub async fn ice_admin(
    app: tauri::AppHandle,
    id: String,
    action: AdminAction,
) -> Result<String, String> {
    let state = app.state::<App>();
    let p = state.ice_profile(&id)?;
    let ep = state.ice_endpoint(&p);
    let name = p.name.clone();
    blocking(move || {
        let r = ep.run(&action).map_err(|e| e.to_string());
…
```

### [ICM-27] Commande ice_log

Fin du journal d'erreurs, d'accès ou de la console d'Icecast ; par SSH pour un serveur distant (console : journal systemd).

`app/src-tauri/src/icecast.rs` ligne 782

```rust
#[tauri::command]
pub async fn ice_log(
    app: tauri::AppHandle,
    id: String,
    which: String,
    lines: Option<usize>,
) -> Result<String, String> {
    let p = app.state::<App>().ice_profile(&id)?;
    let lines = lines.unwrap_or(300).clamp(10, 5000);
    if p.remote {
        return blocking(move || p.ssh.log(&which, lines)).await;
    }
…
```

### [ICM-28] Commande ice_link_output

Ajoute dans Diffusion une sortie Icecast vers un mountpoint, avec son mot de passe (propre ou celui des sources) et sa présentation.

`app/src-tauri/src/icecast.rs` ligne 817

```rust
#[tauri::command]
pub fn ice_link_output(
    state: tauri::State<'_, App>,
    id: String,
    mount: String,
) -> Result<String, String> {
    let p = state.ice_profile(&id)?;
    let cfg = p
        .config_path
        .as_ref()
        .and_then(|c| IceDocument::load(c).ok())
        .map(|d| d.read());
…
```

### [ICM-29] Lancement automatique

Au démarrage de BLAST, lance dans un fil séparé les serveurs locaux réglés ainsi.

`app/src-tauri/src/icecast.rs` ligne 917

```rust
pub fn autostart(app: &tauri::AppHandle) {
    let state = app.state::<App>();
    let servers: Vec<IceServerProfile> = state
        .config
        .lock()
        .map(|c| c.icecast.servers.clone())
        .unwrap_or_default();
    let todo: Vec<IceServerProfile> = servers
        .into_iter()
        .filter(|s| s.autostart && !s.remote)
        .collect();
    if todo.is_empty() {
…
```

### [ICM-30] Commande ice_open_web

Ouvre la page d'état du serveur dans le navigateur.

`app/src-tauri/src/icecast.rs` ligne 900

```rust
#[tauri::command]
pub fn ice_open_web(state: tauri::State<'_, App>, id: String) -> Result<(), String> {
    let p = state.ice_profile(&id)?;
    let host = if matches!(p.host.as_str(), "0.0.0.0" | "::") {
        "localhost".to_string()
    } else {
        p.host.clone()
    };
    let url = Endpoint {
        host,
        ..state.ice_endpoint(&p)
    }
…
```

### [ICM-31] Envoi de configuration par SSH

Lit le fichier distant, applique les changements, vérifie le XML, l'envoie (avec sauvegarde), recopie les identifiants, redémarre si demandé.

`app/src-tauri/src/icecast.rs` ligne 620

```rust
fn save_remote_config(
    state: &App,
    p: &IceServerProfile,
    config: &IceConfig,
    restart: bool,
) -> Result<ConfigView, String> {
    let mut warnings = config.validate()?;
    let mut doc = IceDocument::parse(&p.ssh.read_config()?)?;
    doc.apply(config);
    let xml = doc.to_xml();
    IceDocument::parse(&xml)?;
    p.ssh.write_config(&xml)?;
…
```

### [ICM-32] Commande ice_test_ssh

Teste la connexion SSH d'un profil, hors du fil de l'interface.

`app/src-tauri/src/icecast.rs` ligne 650

```rust
#[tauri::command]
pub async fn ice_test_ssh(ssh: crate::ssh::SshSettings) -> Result<String, String> {
    let mut ssh = ssh;
    ssh.normalize()?;
    if !ssh.enabled() {
        return Err("Indique l'adresse SSH du serveur.".into());
    }
    blocking(move || ssh.test()).await
}
```


## JRN

Journal de diagnostic (blast.log)

### [JRN-01] Taille maximale

Au-delà de 1 Mo, le journal est renommé en blast.log.1 au démarrage.

`app/src-tauri/src/journal.rs` ligne 6

```rust
const MAX_BYTES: u64 = 1024 * 1024;
```

### [JRN-02] Journal

Fichier ouvert en ajout et son chemin.

`app/src-tauri/src/journal.rs` ligne 9

```rust
struct Journal {
    file: Mutex<File>,
    path: PathBuf,
}
```

### [JRN-03] Ouverture du journal

Crée le dossier, fait tourner le fichier trop gros et note le démarrage.

`app/src-tauri/src/journal.rs` ligne 17

```rust
pub fn init(path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if std::fs::metadata(path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(path, path.with_extension("log.1"));
    }
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
…
```

### [JRN-04] Chemin du journal

Chemin du fichier, pour l'onglet À propos.

`app/src-tauri/src/journal.rs` ligne 41

```rust
pub fn path() -> Option<PathBuf> {
    JOURNAL.get().map(|j| j.path.clone())
}
```

### [JRN-05] Écriture

Ajoute une ligne horodatée avec son niveau ; sans journal ouvert, écrit sur la sortie d'erreur.

`app/src-tauri/src/journal.rs` ligne 46

```rust
pub fn log(level: &str, message: &str) {
    let line = format!(
        "{} [{}] {}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        level.to_uppercase(),
        message
    );
    match JOURNAL.get().and_then(|j| j.file.lock().ok()) {
        Some(mut f) => {
            let _ = f.write_all(line.as_bytes());
        }
        None => eprint!("{line}"),
…
```

### [JRN-06] Niveau info

Raccourci pour une information.

`app/src-tauri/src/journal.rs` ligne 62

```rust
pub fn info(message: impl AsRef<str>) {
    log("info", message.as_ref());
}
```

### [JRN-07] Niveau avertissement

Raccourci pour un avertissement.

`app/src-tauri/src/journal.rs` ligne 67

```rust
pub fn warn(message: impl AsRef<str>) {
    log("warn", message.as_ref());
}
```

### [JRN-08] Niveau erreur

Raccourci pour une erreur.

`app/src-tauri/src/journal.rs` ligne 72

```rust
pub fn error(message: impl AsRef<str>) {
    log("error", message.as_ref());
}
```


## UPD

Vérification et installation des mises à jour

### [UPD-01] Dépôt

Dépôt GitHub interrogé.

`app/src-tauri/src/update.rs` ligne 5

```rust
pub const REPO: &str = "D-Goth/BLAST-Broadcaster";
```

### [UPD-02] Version installée

Version de l'application, issue du workspace.

`app/src-tauri/src/update.rs` ligne 7

```rust
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
```

### [UPD-03] Version publiée

Champs utiles de la réponse de l'API GitHub Releases.

`app/src-tauri/src/update.rs` ligne 10

```rust
#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    body: Option<String>,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}
```

### [UPD-04] Résultat de vérification

Version installée, dernière version publiée, nouveauté, lien et notes.

`app/src-tauri/src/update.rs` ligne 24

```rust
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: Option<String>,
    pub newer: bool,
    pub name: String,
    pub url: String,
    pub notes: String,
    pub published: Option<String>,
    pub installable: bool,
}
```

### [UPD-05] Page des versions

Adresse de la page des versions sur GitHub.

`app/src-tauri/src/update.rs` ligne 52

```rust
pub fn releases_page() -> String {
    format!("https://github.com/{REPO}/releases")
}
```

### [UPD-06] Numéro de version

Majeur, mineur, correctif et stabilité, comparables entre eux.

`app/src-tauri/src/update.rs` ligne 57

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    stable: bool,
}
```

### [UPD-07] Lecture d'un numéro

Lit « v1.2.3 », « 1.2 » ou « 1.2.3-rc.1 ».

`app/src-tauri/src/update.rs` ligne 66

```rust
pub fn parse_version(text: &str) -> Option<Version> {
    let text = text.trim().trim_start_matches(['v', 'V']);
    let text = text.split('+').next().unwrap_or_default();
    let (core, pre) = match text.split_once('-') {
        Some((c, _)) => (c, true),
        None => (text, false),
    };
    let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
    let major = parts.next()??;
    let minor = parts.next().unwrap_or(Some(0))?;
    let patch = parts.next().unwrap_or(Some(0))?;
    if parts.next().is_some() {
…
```

### [UPD-08] Comparaison

Indique si une version est plus récente que la version installée.

`app/src-tauri/src/update.rs` ligne 89

```rust
pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (parse_version(candidate), parse_version(current)) {
        (Some(c), Some(cur)) => c > cur,
        _ => false,
    }
}
```

### [UPD-09] Évaluation d'une version

Ignore brouillons et préversions, puis compare à la version installée.

`app/src-tauri/src/update.rs` ligne 97

```rust
fn evaluate(release: Release) -> UpdateInfo {
    if release.draft || release.prerelease {
        return UpdateInfo::none();
    }
    let latest = release.tag_name.trim_start_matches(['v', 'V']).to_string();
    let newer = is_newer(&latest, CURRENT);
    UpdateInfo {
        current: CURRENT.into(),
        newer,
        installable: newer && installer().is_some(),
        name: release
            .name
…
```

### [UPD-10] Vérification

Interroge l'API GitHub avec le magasin de certificats du système ; aucune version publiée n'est pas une erreur.

`app/src-tauri/src/update.rs` ligne 132

```rust
pub fn check() -> Result<UpdateInfo, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
…
```

### [UPD-11] Type d'installation

Paquet d'où vient la copie en cours (nsis, msi, appimage, deb, rpm) ; aucun pour une copie compilée depuis les sources, qui ne peut pas s'auto-mettre à jour.

`app/src-tauri/src/update.rs` ligne 119

```rust
pub fn installer() -> Option<&'static str> {
    use tauri::utils::{config::BundleType, platform::bundle_type};
    match bundle_type()? {
        BundleType::Nsis => Some("nsis"),
        BundleType::Msi => Some("msi"),
        BundleType::AppImage => Some("appimage"),
        BundleType::Deb => Some("deb"),
        BundleType::Rpm => Some("rpm"),
        _ => None,
    }
}
```


## PL

Playlist côté application

### [PL-01] Entrée de playlist

Fichier, tags, durée, erreur de lecture éventuelle et motif d'attente des règles.

`app/src-tauri/src/playlist.rs` ligne 9

```rust
#[derive(Debug, Clone, Default, Serialize)]
pub struct Entry {
    pub id: u64,
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    #[serde(skip_serializing)]
    pub album: String,
    #[serde(skip_serializing)]
    pub genre: String,
    #[serde(skip_serializing)]
    pub year: Option<i32>,
…
```

### [PL-02] Playlist

Liste ordonnée d'entrées avec identifiants uniques.

`app/src-tauri/src/playlist.rs` ligne 57

```rust
#[derive(Debug, Default)]
pub struct Playlist {
    entries: Vec<Entry>,
    next_id: u64,
}
```

### [PL-03] Opérations de playlist

Insérer à une position, retirer, déplacer, vider et totaliser la durée.

`app/src-tauri/src/playlist.rs` ligne 67

```rust
impl Playlist {
    pub fn starting_at(first_id: u64) -> Self {
        Self {
            entries: Vec::new(),
            next_id: first_id,
        }
    }

    pub fn contains(&self, id: u64) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }
```

### [PL-04] Parcours de dossier

Parcourt un dossier récursivement, dans l'ordre alphabétique.

`app/src-tauri/src/playlist.rs` ligne 197

```rust
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<PathBuf> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
    items.sort_by_key(|p| p.to_string_lossy().to_lowercase());
    for p in items {
        if p.is_dir() {
            walk(&p, out);
        } else if is_audio_path(&p) {
            out.push(p);
        }
…
```

### [PL-05] Développement des chemins

Remplace les dossiers par les fichiers audio qu'ils contiennent et les playlists M3U par leurs titres existants.

`app/src-tauri/src/playlist.rs` ligne 213

```rust
pub fn expand(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            walk(p, &mut out);
        } else if is_m3u(p) {
            out.extend(read_m3u(p).into_iter().filter(|t| t.is_file()));
        } else if is_audio_path(p) {
            out.push(p.clone());
        }
    }
    out
…
```

### [PL-06] Création d'entrée

Sonde un fichier ; un fichier illisible devient une entrée signalée en erreur.

`app/src-tauri/src/playlist.rs` ligne 369

```rust
pub fn make_entry(path: &Path, cats: &CategorySettings) -> Entry {
    let kind = classify(path, cats);
    match probe_file(path) {
        Ok(info) => Entry {
            id: 0,
            path: path.to_path_buf(),
            title: info.display_title(),
            artist: info.artist.unwrap_or_default(),
            album: info.album.unwrap_or_default(),
            genre: info.genre.unwrap_or_default(),
            year: info.year,
            duration: info.duration_secs,
…
```

### [PL-07] Normalisation d'un mot

Minuscules et accents retirés, pour comparer les noms de dossiers.

`app/src-tauri/src/playlist.rs` ligne 283

```rust
fn fold(word: &str) -> String {
    word.chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'î' | 'ï' | 'Î' | 'Ï' => 'i',
            'ô' | 'ö' | 'Ô' | 'Ö' => 'o',
            'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            c => c.to_ascii_lowercase(),
        })
        .collect()
…
```

### [PL-08] Mot-clé dans un dossier

Le nom de dossier contient-il un des mots-clés, au singulier ou au pluriel ?

`app/src-tauri/src/playlist.rs` ligne 298

```rust
fn folder_matches(folder: &str, keywords: &[String]) -> bool {
    let words: Vec<String> = folder
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(fold)
        .collect();
    keywords.iter().map(|k| fold(k.trim())).any(|k| {
        !k.is_empty()
            && words
                .iter()
                .any(|w| *w == k || w.strip_suffix('s') == Some(k.as_str()))
    })
…
```

### [PL-09] Classement d'un fichier

Jingle, pub ou morceau d'après le dossier le plus proche qui porte un mot-clé.

`app/src-tauri/src/playlist.rs` ligne 313

```rust
pub fn classify(path: &Path, cats: &CategorySettings) -> Kind {
    if let Some(k) = cats.overrides.get(path.to_string_lossy().as_ref()) {
        return *k;
    }
    let folders: Vec<String> = path
        .parent()
        .into_iter()
        .flat_map(|p| p.components())
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    for folder in folders.iter().rev() {
        if folder_matches(folder, &cats.jingle_keywords) {
…
```

### [PL-10] Étiquette de grille

Nom et couleur de la catégorie ou de l'émission qui a ajouté un titre ; « fixed » marque un titre d'émission, joué dans l'ordre et exempté des règles de séparation.

`app/src-tauri/src/playlist.rs` ligne 31

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlotTag {
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub fixed: bool,
}
```

### [PL-11] Date de modification d'un fichier

Date de modification en secondes, pour le scan incrémental.

`app/src-tauri/src/playlist.rs` ligne 335

```rust
pub fn file_mtime(path: &Path) -> Option<i64> {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
}
```

### [PL-12] Entrée depuis la bibliothèque

Construit une entrée de playlist à partir d'un titre de la bibliothèque, sans relire le fichier.

`app/src-tauri/src/playlist.rs` ligne 344

```rust
pub fn from_library(t: &blast_library::LibraryTrack, slot: SlotTag) -> Entry {
    let path = PathBuf::from(&t.path);
    let title = if t.title.trim().is_empty() {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        t.title.clone()
    };
    Entry {
        id: 0,
        path,
…
```

### [PL-13] Mélange

Mélange de Fisher-Yates de toute la playlist.

`app/src-tauri/src/playlist.rs` ligne 126

```rust
pub fn shuffle(&mut self, roll: &mut impl FnMut() -> f64) {
    let n = self.entries.len();
    for i in (1..n).rev() {
        let j = ((roll() * (i + 1) as f64) as usize).min(i);
        self.entries.swap(i, j);
    }
}
```

### [PL-14] Mélange en espaçant les artistes

Mélange puis regroupe par artiste et pioche à chaque fois dans le plus gros groupe qui n'est pas celui du titre précédent : les titres d'un même artiste sont répartis au plus loin ; les titres sans artiste ne sont pas contraints.

`app/src-tauri/src/playlist.rs` ligne 135

```rust
pub fn shuffle_spread(&mut self, roll: &mut impl FnMut() -> f64) {
    self.shuffle(roll);
    let mut groups: Vec<(String, Vec<Entry>)> = Vec::new();
    for (i, e) in std::mem::take(&mut self.entries).into_iter().enumerate() {
        let artist = e.artist.trim().to_lowercase();
        let key = if artist.is_empty() {
            format!("\u{0}{i}")
        } else {
            artist
        };
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, list)) => list.push(e),
…
```

### [PL-15] Retrait des doublons

Retire les entrées dont le fichier, ou le titre et l'artiste (majuscules ignorées), sont déjà présents plus haut ; seules les entrées conservées comptent comme déjà vues.

`app/src-tauri/src/playlist.rs` ligne 171

```rust
pub fn dedupe(&mut self) -> usize {
    let before = self.entries.len();
    let mut seen_paths = std::collections::HashSet::new();
    let mut seen_tracks = std::collections::HashSet::new();
    self.entries.retain(|e| {
        let title = e.title.trim().to_lowercase();
        let track = (!title.is_empty()).then(|| (title, e.artist.trim().to_lowercase()));
        let keep = !seen_paths.contains(&e.path)
            && track.as_ref().is_none_or(|t| !seen_tracks.contains(t));
        if keep {
            seen_paths.insert(e.path.clone());
            seen_tracks.extend(track);
…
```

### [PL-16] Entrée sauvegardée

Forme d'une entrée dans playlist.json : chemin, tags, durée, type et étiquette de grille.

`app/src-tauri/src/playlist.rs` ligne 402

```rust
#[derive(Serialize, Deserialize)]
struct SavedEntry {
    path: PathBuf,
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    album: String,
    #[serde(default)]
    genre: String,
    #[serde(default)]
    year: Option<i32>,
…
```

### [PL-17] Playlist sauvegardée

Contenu de playlist.json : version du format, titres des platines en cours, entrées de la playlist et de la file À suivre dans l'ordre.

`app/src-tauri/src/playlist.rs` ligne 427

```rust
#[derive(Serialize, Deserialize, Default)]
struct SavedQueue {
    version: u32,
    #[serde(default)]
    decks: Vec<PathBuf>,
    entries: Vec<SavedEntry>,
    #[serde(default)]
    upnext: Vec<SavedEntry>,
}
```

### [PL-18] Écriture de la playlist

Écrit playlist.json dans un fichier temporaire, force l'écriture sur disque puis le renomme.

`app/src-tauri/src/playlist.rs` ligne 480

```rust
pub fn save_queue(
    path: &Path,
    entries: &[Entry],
    upnext: &[Entry],
    decks: &[PathBuf],
) -> Result<(), String> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let queue = SavedQueue {
        version: 1,
…
```

### [PL-19] Lecture de la playlist

Relit playlist.json (playlist, file À suivre, platines) sans relire les tags des fichiers.

`app/src-tauri/src/playlist.rs` ligne 507

```rust
pub fn load_queue(path: &Path) -> Result<Restored, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let queue: SavedQueue =
        serde_json::from_reader(std::io::BufReader::new(file)).map_err(|e| e.to_string())?;
    Ok(Restored {
        entries: queue.entries.into_iter().map(from_saved).collect(),
        upnext: queue.upnext.into_iter().map(from_saved).collect(),
        decks: queue.decks,
    })
}
```

### [PL-20] Fichier M3U

Reconnaît une playlist .m3u ou .m3u8 à son extension.

`app/src-tauri/src/playlist.rs` ligne 228

```rust
pub fn is_m3u(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("m3u") || e.eq_ignore_ascii_case("m3u8"))
}
```

### [PL-21] Lecture d'un M3U

Lit les chemins d'une playlist M3U (UTF-8 ou Latin-1, chemins relatifs au fichier, préfixe file://), en ignorant les commentaires et les fichiers non audio.

`app/src-tauri/src/playlist.rs` ligne 235

```rust
pub fn read_m3u(path: &Path) -> Vec<PathBuf> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t.to_string(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    };
    let base = path.parent().unwrap_or(Path::new(""));
    text.lines()
        .map(str::trim)
…
```

### [PL-22] Écriture d'un M3U

Écrit la playlist en M3U étendu (#EXTINF : durée, artiste - titre), avec des fins de ligne Windows sous Windows.

`app/src-tauri/src/playlist.rs` ligne 262

```rust
pub fn write_m3u(path: &Path, entries: &[Entry]) -> Result<(), String> {
    let nl = if cfg!(windows) { "\r\n" } else { "\n" };
    let mut text = format!("#EXTM3U{nl}");
    for e in entries {
        let secs = e.duration.map_or(-1, |d| d.round() as i64);
        let label = if e.artist.trim().is_empty() {
            e.title.clone()
        } else {
            format!("{} - {}", e.artist, e.title)
        };
        text.push_str(&format!(
            "#EXTINF:{secs},{label}{nl}{}{nl}",
…
```

### [PL-23] Identifiants de la file

Les titres de la file À suivre sont numérotés à partir de 2^40 pour ne jamais se confondre avec ceux de la playlist.

`app/src-tauri/src/playlist.rs` ligne 64

```rust
pub const UPNEXT_FIRST_ID: u64 = 1 << 40;
```

### [PL-24] Contenu relu

Playlist, file À suivre et titres des platines relus depuis playlist.json.

`app/src-tauri/src/playlist.rs` ligne 438

```rust
#[derive(Debug, Default)]
pub struct Restored {
    pub entries: Vec<Entry>,
    pub upnext: Vec<Entry>,
    pub decks: Vec<PathBuf>,
}
```


## HOT

Raccourcis clavier globaux (fonctionnent hors de la fenêtre de BLAST)

### [HOT-01] Évènement de raccourci global

Nom de l'évènement envoyé à l'interface quand un raccourci global est pressé ou relâché.

`app/src-tauri/src/hotkeys.rs` ligne 9

```rust
pub const EV_HOTKEY: &str = "blast://hotkey";
```

### [HOT-02] Raccourcis globaux actifs

Correspondance raccourci → action et erreurs d'enregistrement.

`app/src-tauri/src/hotkeys.rs` ligne 12

```rust
#[derive(Default)]
pub struct Hotkeys {
    actions: Mutex<HashMap<u32, String>>,
    errors: Mutex<Vec<String>>,
}
```

### [HOT-03] Raccourci déclenché

Action et état (pressé ou relâché) transmis à l'interface.

`app/src-tauri/src/hotkeys.rs` ligne 19

```rust
#[derive(serde::Serialize, Clone)]
struct Fired<'a> {
    action: &'a str,
    pressed: bool,
}
```

### [HOT-04] Réception d'un raccourci global

Retrouve l'action du raccourci pressé ou relâché et la transmet à l'interface.

`app/src-tauri/src/hotkeys.rs` ligne 26

```rust
pub fn on_shortcut<R: Runtime>(app: &AppHandle<R>, shortcut: &Shortcut, event: ShortcutEvent) {
    let Some(state) = app.try_state::<Hotkeys>() else {
        return;
    };
    let Ok(actions) = state.actions.lock() else {
        return;
    };
    if let Some(action) = actions.get(&shortcut.id()) {
        let _ = app.emit(
            EV_HOTKEY,
            Fired {
                action,
…
```

### [HOT-05] Session Wayland

Détecte une session Wayland, où les raccourcis globaux peuvent ne pas répondre quand une autre application a le focus.

`app/src-tauri/src/hotkeys.rs` ligne 45

```rust
pub fn wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
}
```

### [HOT-06] Enregistrement des raccourcis globaux

Retire les anciens, enregistre ceux marqués « global » auprès du système et note ceux refusés (déjà pris).

`app/src-tauri/src/hotkeys.rs` ligne 51

```rust
pub fn apply<R: Runtime>(app: &AppHandle<R>, bindings: &[Binding]) {
    let Some(state) = app.try_state::<Hotkeys>() else {
        return;
    };
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut actions = HashMap::new();
    let mut errors = Vec::new();
    for b in bindings.iter().filter(|b| b.global && !b.code.is_empty()) {
        match b.code.parse::<Shortcut>() {
            Ok(sc) => match gs.register(sc) {
                Ok(()) => {
…
```

### [HOT-07] Raccourcis refusés

Liste des raccourcis globaux que le système a refusés.

`app/src-tauri/src/hotkeys.rs` ligne 79

```rust
pub fn errors<R: Runtime>(app: &AppHandle<R>) -> Vec<String> {
    app.try_state::<Hotkeys>()
        .and_then(|s| s.errors.lock().ok().map(|e| e.clone()))
        .unwrap_or_default()
}
```


## THM

Thèmes de couleurs

### [THM-01] Thèmes intégrés

Black-Lab, Dark et Light, compilés dans l'application.

`app/src-tauri/src/themes.rs` ligne 5

```rust
const BUILTIN: &[(&str, &str)] = &[
    ("black-lab", include_str!("../../../themes/black-lab.toml")),
    ("dark", include_str!("../../../themes/dark.toml")),
    ("light", include_str!("../../../themes/light.toml")),
];
```

### [THM-02] Lecture d'un thème

Convertit un fichier TOML de thème en données pour l'interface.

`app/src-tauri/src/themes.rs` ligne 12

```rust
fn parse(id: &str, src: &str, builtin: bool) -> Option<Value> {
    let mut v: Value = toml::from_str(src).ok()?;
    let obj = v.as_object_mut()?;
    obj.insert("id".into(), Value::String(id.into()));
    obj.insert("builtin".into(), Value::Bool(builtin));
    Some(v)
}
```

### [THM-03] Liste des thèmes

Thèmes intégrés puis thèmes du dossier de l'utilisateur.

`app/src-tauri/src/themes.rs` ligne 21

```rust
pub fn list(user_dir: Option<&Path>) -> Vec<Value> {
    let mut out: Vec<Value> = BUILTIN
        .iter()
        .filter_map(|(id, src)| parse(id, src, true))
        .collect();
    if let Some(dir) = user_dir {
        if let Ok(read) = std::fs::read_dir(dir) {
            let mut files: Vec<_> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
            files.sort();
            for f in files {
                if f.extension().and_then(|e| e.to_str()) != Some("toml") {
                    continue;
…
```


## CTL

Contrôleur : fil central qui relie interface, moteur, diffusion, OBS et bibliothèque

### [CTL-01] Interface du contrôleur

Ce dont le contrôleur a besoin côté interface : émettre un événement et connaître le dossier des images. Remplaçable dans les tests.

`app/src-tauri/src/controller/mod.rs` ligne 62

```rust
pub trait Ui: Send + 'static {
    fn emit(&self, event: &'static str, payload: serde_json::Value);
    fn pictures_dir(&self) -> PathBuf;
    fn voice_dir(&self) -> PathBuf {
        std::env::temp_dir().join("BLAST").join("VOIX")
    }
}
```

### [CTL-02] Interface Tauri

Implémentation réelle : émet vers la fenêtre, journalise les échecs.

`app/src-tauri/src/controller/mod.rs` ligne 71

```rust
struct TauriUi(AppHandle);
```

### [CTL-03] Démarrage audio

Moteur démarré (ou erreur), nom de la sortie et fréquence.

`app/src-tauri/src/controller/mod.rs` ligne 99

```rust
pub struct Audio {
    engine: Option<Engine>,
    error: Option<String>,
    device: String,
    sample_rate: u32,
    virtual_mic: Result<Option<crate::virtual_mic::VirtualMic>, String>,
    aura_audio: Result<Option<blast_cast::aura_audio::AuraAudioServer>, String>,
}
```

### [CTL-04] Ouverture de l'audio

Démarre le moteur sur la sortie choisie, se replie sur la sortie par défaut et journalise l'échec.

`app/src-tauri/src/controller/mod.rs` ligne 149

```rust
impl Audio {
    pub fn start(config: &AppConfig, aura_password: Option<String>) -> Self {
        let wanted = config.audio.device.clone();
        let mic = voice::mic_input(&config.voice);
        let cue = cue_device(config);
        let air_owned = air_outputs(config);
        let air: Vec<(&'static str, &str)> =
            air_owned.iter().map(|(l, d)| (*l, d.as_str())).collect();
        let (mut engine, error) =
            match Engine::start_with(wanted.as_deref(), mic.clone(), cue.as_deref(), &air) {
                Ok(e) => (Some(e), None),
                Err(first) => match wanted {
…
```

### [CTL-05] Travaux de fond

Résultats rendus par les fils de fond : scan, décodage d'un titre ou d'un pad, relevé d'auditeurs.

`app/src-tauri/src/controller/mod.rs` ligne 231

```rust
enum Work {
    Scanned {
        entries: Vec<Entry>,
        index: Option<usize>,
        to_deck: Option<Deck>,
        upnext: bool,
    },
    Decoded {
        deck: Deck,
        job: u64,
        result: Result<Track, String>,
        play: bool,
…
```

### [CTL-06] Heure en millisecondes

Horodatage Unix en millisecondes.

`app/src-tauri/src/controller/mod.rs` ligne 293

```rust
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
```

### [CTL-07] Heure en secondes

Horodatage Unix en secondes.

`app/src-tauri/src/controller/mod.rs` ligne 301

```rust
pub fn now_secs() -> i64 {
    (now_ms() / 1000) as i64
}
```

### [CTL-08] Lancement du contrôleur

Démarre le fil du contrôleur avec audio et bibliothèque, renvoie le canal de commandes.

`app/src-tauri/src/controller/mod.rs` ligne 306

```rust
pub fn spawn(
    app: AppHandle,
    secrets: Arc<Secrets>,
    config: AppConfig,
    warning: Option<String>,
    db_path: PathBuf,
    lib_info: crate::database::SharedLibInfo,
) -> Result<Sender<UiCommand>, String> {
    let (tx, rx) = unbounded();
    thread::Builder::new()
        .name("blast-controller".into())
        .spawn(move || {
…
```

### [CTL-09] Ouverture de la bibliothèque

Ouvre la base ; en cas d'échec, désactive historique et règles et prévient l'utilisateur.

`app/src-tauri/src/controller/mod.rs` ligne 350

```rust
fn open_library(
    db_path: &Path,
    database: &crate::config::DatabaseSettings,
    secrets: &Secrets,
    memory_size: u32,
    warning: Option<String>,
) -> (Option<History>, Option<String>) {
    let opened = crate::database::open_store(db_path, database, secrets, now_secs())
        .and_then(|store| History::new(store, memory_size as usize));
    match opened {
        Ok(h) => (Some(h), warning),
        Err(e) => {
…
```

### [CTL-10] Contrôleur

État central : platines, playlist, diffusion, pads, micro, OBS et automation.

`app/src-tauri/src/controller/mod.rs` ligne 375

```rust
struct Controller {
    ui: Box<dyn Ui>,
    rx: Receiver<UiCommand>,
    work_tx: Sender<Work>,
    work_rx: Receiver<Work>,
    secrets: Arc<Secrets>,
    engine: Option<Engine>,
    virtual_mic: Result<Option<crate::virtual_mic::VirtualMic>, String>,
    aura_audio: Result<Option<blast_cast::aura_audio::AuraAudioServer>, String>,
    audio_error: Option<String>,
    device: String,
    sample_rate: u32,
…
```

### [CTL-11] Initialisation

Applique les réglages au moteur, connecte OBS si demandé, charge les pads.

`app/src-tauri/src/controller/mod.rs` ligne 422

```rust
fn new(
    ui: Box<dyn Ui>,
    rx: Receiver<UiCommand>,
    secrets: Arc<Secrets>,
    config: AppConfig,
    startup_warning: Option<String>,
    audio: Audio,
    library: Option<History>,
) -> Self {
    let (work_tx, work_rx) = unbounded();
    let mic = MicState::from_engine(audio.engine.as_ref());
    let voice_dir = ui.voice_dir();
…
```

### [CTL-12] Boucle principale

Toutes les 15 ms : commandes de l'interface, travaux de fond, événements du moteur, prise antenne, OBS, sorties, statistiques et entretien.

`app/src-tauri/src/controller/mod.rs` ligne 496

```rust
fn run(mut self) {
    loop {
        match self.rx.recv_timeout(Duration::from_millis(15)) {
            Ok(cmd) => {
                self.handle(cmd);
                while let Ok(cmd) = self.rx.try_recv() {
                    self.handle(cmd);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
…
```

### [CTL-13] Réception des travaux

Applique les résultats des fils de fond.

`app/src-tauri/src/controller/mod.rs` ligne 522

```rust
fn drain_work(&mut self) {
    while let Ok(w) = self.work_rx.try_recv() {
        self.on_work(w);
    }
}
```

### [CTL-14] Événements du moteur

Lit jusqu'à 64 événements par tour et ne garde que le dernier tick.

`app/src-tauri/src/controller/mod.rs` ligne 529

```rust
fn pump_engine(&mut self) {
    let mut events = Vec::new();
    if let Some(engine) = &self.engine {
        let mut tick = None;
        for _ in 0..64 {
            match engine.try_event() {
                Some(e @ Event::Tick { .. }) => tick = Some(e),
                Some(e) => events.push(e),
                None => break,
            }
        }
        events.extend(tick);
…
```

### [CTL-15] Envoi au moteur

Transmet une commande au mixeur si le moteur tourne.

`app/src-tauri/src/controller/mod.rs` ligne 549

```rust
fn send(&self, cmd: Command) {
    if let Some(e) = &self.engine {
        e.send(cmd);
    }
}
```

### [CTL-16] Émission

Sérialise une vue et l'envoie à l'interface.

`app/src-tauri/src/controller/mod.rs` ligne 556

```rust
fn emit<T: Serialize>(&self, event: &'static str, payload: &T) {
    match serde_json::to_value(payload) {
        Ok(v) => self.ui.emit(event, v),
        Err(e) => journal::error(format!("sérialisation {event} : {e}")),
    }
}
```

### [CTL-17] Notification

Affiche un message à l'utilisateur et journalise avertissements et erreurs.

`app/src-tauri/src/controller/mod.rs` ligne 564

```rust
fn notice(&self, level: &'static str, message: impl Into<String>) {
    let message = message.into();
    if level != "info" {
        journal::log(level, &message);
    }
    self.emit(EV_NOTICE, &Notice { level, message });
}
```

### [CTL-18] Aiguillage des commandes

Dirige chaque commande de l'interface vers son traitement, puis publie l'état.

`app/src-tauri/src/controller/mod.rs` ligne 573

```rust
fn handle(&mut self, cmd: UiCommand) {
    match cmd {
        UiCommand::Refresh => self.refresh(),
        UiCommand::Busy { reply } => {
            let _ = reply.send(self.busy_reason());
        }
        UiCommand::Cover { deck, reply } => {
            let cover = self.decks[deck.index()].meta.cover.as_ref();
            let _ = reply.send(cover.map(|(_, c)| c.clone()));
        }
        UiCommand::Wave { deck, reply } => {
            let track = self.decks[deck.index()].meta.track.as_ref();
…
```

### [CTL-19] Rafraîchissement

Republie toutes les vues et l'avertissement de démarrage éventuel.

`app/src-tauri/src/controller/mod.rs` ligne 753

```rust
fn refresh(&mut self) {
    self.emit_playlist();
    self.emit_cast();
    self.emit_pads();
    self.emit_jingles();
    self.emit_library();
    self.emit_obs();
    self.emit_history();
    self.emit_chat_state();
    self.emit_chat_history();
    self.emit_antenna();
    self.emit_blind();
…
```

### [CTL-20] Nouveaux réglages

Applique traitement antenne, automation, OBS, voix, pads et sorties modifiés.

`app/src-tauri/src/controller/mod.rs` ligne 771

```rust
fn apply_config(&mut self, cfg: AppConfig) {
    if cfg.audio.master_preset != self.master_preset {
        self.master_preset = cfg.audio.master_preset.clone();
        self.send(Command::SetMasterParams(master_preset(&self.master_preset)));
    }
    self.apply_automation(cfg.automation.clone());
    self.apply_aura(cfg.aura.clone());
    self.apply_voice(&cfg.voice);
    self.apply_deck_gains(cfg.audio.deck_gain_db);
    self.normalize = cfg.audio.normalize_target();
    self.sync_pads(&cfg.soundboard);
    self.sync_jingles(&cfg.jingles);
…
```

### [CTL-21] Aiguillage des travaux

Dirige chaque résultat de fond vers son traitement.

`app/src-tauri/src/controller/mod.rs` ligne 806

```rust
fn on_work(&mut self, w: Work) {
    match w {
        Work::Scanned {
            entries,
            index,
            to_deck,
            upnext,
        } => {
            self.on_scanned(entries, index, to_deck, upnext);
            self.rescue_if_pending();
        }
        Work::Rds(s) => self.on_rds_status(s),
…
```

### [CTL-22] Événements du mixeur

Met à jour platines, vumètres et micro à chaque tick ; gère fin de titre, fondus et fin des sons de pads.

`app/src-tauri/src/controller/mod.rs` ligne 857

```rust
fn on_event(&mut self, e: Event) {
    match e {
        Event::Tick {
            decks,
            crossfader,
            peak,
            deck_peak,
            sfx,
            mic_peak,
            mic_open,
            duck,
            reduction,
…
```

### [CTL-23] Platine à l'antenne

Platine désignée par la position du crossfader.

`app/src-tauri/src/controller/mod.rs` ligne 908

```rust
fn on_air_side(&self) -> usize {
    if self.crossfader < 0.5 {
        0
    } else {
        1
    }
}
```

### [CTL-24] Platine côté interface

A ou B, tel que l'envoie l'interface.

`app/src-tauri/src/controller/commands.rs` ligne 11

```rust
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum Deck {
    A,
    B,
}
```

### [CTL-25] Actions OBS de l'interface

Connexion, scène, stream, enregistrement, replay, capture, volume et muet.

`app/src-tauri/src/controller/commands.rs` ligne 46

```rust
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ObsAction {
    Connect,
    Disconnect,
    Scene { name: String },
    Stream,
    Record,
    RecordPause,
    Replay,
    Snap,
    Volume { input: String, mul: f32 },
…
```

### [CTL-26] Commandes de l'interface

Tout ce que l'interface peut demander au contrôleur ; les réglages passent par la variante Config.

`app/src-tauri/src/controller/commands.rs` ligne 62

```rust
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UiCommand {
    Refresh,
    #[serde(skip)]
    Shutdown {
        done: crossbeam_channel::Sender<()>,
    },
    #[serde(skip)]
    Busy {
        reply: crossbeam_channel::Sender<Option<String>>,
    },
…
```

### [CTL-27] Noms des événements

Canaux blast:// écoutés par l'interface : état, playlist, notifications, diffusion, pads, OBS, historique.

`app/src-tauri/src/controller/views.rs` ligne 11

```rust
pub const EV_STATE: &str = "blast://state";
```

### [CTL-28] Vue d'une notification

Niveau et message.

`app/src-tauri/src/controller/views.rs` ligne 29

```rust
#[derive(Serialize, Clone)]
pub struct Notice {
    pub level: &'static str,
    pub message: String,
}
```

### [CTL-29] Vue d'une source OBS

Nom, type, muet et volume.

`app/src-tauri/src/controller/views.rs` ligne 36

```rust
#[derive(Serialize, Clone)]
pub struct ObsInputView {
    pub name: String,
    pub kind: String,
    pub muted: bool,
    pub volume: f32,
}
```

### [CTL-30] Vue OBS / LENS

Logiciel connecté ou visé, état de connexion, scènes, stream, enregistrement et sources audio.

`app/src-tauri/src/controller/views.rs` ligne 45

```rust
#[derive(Serialize, Clone, Default)]
pub struct ObsView {
    pub status: &'static str,
    pub detail: String,
    pub app: String,
    pub obs_version: String,
    pub scenes: Vec<String>,
    pub current: Option<String>,
    pub stream: bool,
    pub stream_since: Option<u64>,
    pub record: bool,
    pub record_paused: bool,
…
```

### [CTL-31] Vue d'un pad

Nom, couleur, fichier, prêt ou en erreur.

`app/src-tauri/src/controller/views.rs` ligne 73

```rust
#[derive(Serialize, Clone)]
pub struct PadView {
    pub index: u16,
    pub name: String,
    pub color: String,
    pub mode: String,
    pub path: PathBuf,
    pub ready: bool,
    pub error: Option<String>,
}
```

### [CTL-32] Vue de la Sound FX

Pads affectés et nombre total.

`app/src-tauri/src/controller/views.rs` ligne 85

```rust
#[derive(Serialize, Clone)]
pub struct PadsView {
    pub pads: Vec<PadView>,
    pub count: u16,
}
```

### [CTL-33] Vue du micro

Disponibilité, ouverture, niveau, nom et erreur.

`app/src-tauri/src/controller/views.rs` ligne 92

```rust
#[derive(Serialize, Clone)]
pub struct MicView {
    pub available: bool,
    pub open: bool,
    pub peak: f32,
    pub name: Option<String>,
    pub error: Option<String>,
}
```

### [CTL-34] Vue d'une platine

État, position, durée, titre, artiste et fichier.

`app/src-tauri/src/controller/views.rs` ligne 102

```rust
#[derive(Serialize, Clone)]
pub struct DeckView {
    pub state: &'static str,
    pub position: f64,
    pub duration: f64,
    pub title: String,
    pub artist: String,
    pub path: Option<PathBuf>,
    pub format: Option<String>,
    pub cover: Option<u64>,
    pub wave: Option<u64>,
    pub end: Option<f64>,
…
```

### [CTL-35] Vue d'état

Platines, crossfader, vumètres, auto-mix, platine à l'antenne, sortie audio, micro, pads en cours, ducking et réduction.

`app/src-tauri/src/controller/views.rs` ligne 140

```rust

```

### [CTL-36] Vue de playlist

Entrées avec motif d'attente et durée totale.

`app/src-tauri/src/controller/views.rs` ligne 191

```rust
#[derive(Serialize, Clone)]
pub struct PlaylistView<'a> {
    pub entries: &'a [Entry],
    pub total: f64,
}
```

### [CTL-37] Vue d'une sortie

État, cible, auditeurs, pic et heure de passage en direct.

`app/src-tauri/src/controller/views.rs` ligne 198

```rust
#[derive(Serialize, Clone)]
pub struct CastOutputView {
    pub id: String,
    pub name: String,
    pub kind: &'static str,
    pub target: String,
    pub enabled: bool,
    pub status: OutputStatus,
    pub listeners: Option<u32>,
    pub peak: Option<u32>,
    pub live_since: Option<u64>,
}
```

### [CTL-38] Vue de diffusion

Diffusion en cours, titre, sorties, auditeurs, pic de session et début.

`app/src-tauri/src/controller/views.rs` ligne 212

```rust
#[derive(Serialize, Clone)]
pub struct CastView {
    pub casting: bool,
    pub song: String,
    pub outputs: Vec<CastOutputView>,
    pub listeners: Option<u32>,
    pub session_peak: u32,
    pub since: Option<u64>,
}
```

### [CTL-39] Vue d'historique

Tampons mémoire envoyés à l'interface : flux global, morceaux, jingles et pubs, avec statistiques, passage en cours et taille des tampons.

`app/src-tauri/src/controller/views.rs` ligne 223

```rust
#[derive(Serialize, Clone, Default)]
pub struct HistoryView {
    pub all: Vec<HistoryRow>,
    pub morceau: Vec<HistoryRow>,
    pub jingle: Vec<HistoryRow>,
    #[serde(rename = "pub")]
    pub pub_: Vec<HistoryRow>,
    pub stats: Option<LibraryStats>,
    pub current: Option<i64>,
    pub capacity: u32,
}
```

### [CTL-40] Platine vide

État publié d'une platine sans titre.

`app/src-tauri/src/controller/decks.rs` ligne 13

```rust
pub const EMPTY_STATUS: DeckStatus = DeckStatus {
    state: DeckState::Empty,
    position: 0,
    frames: 0,
};
```

### [CTL-41] Titre d'une platine

Titre, artiste, fichier, chargement en cours et fin de lecture.

`app/src-tauri/src/controller/decks.rs` ligne 20

```rust
#[derive(Debug, Default, Clone)]
pub struct DeckMeta {
    pub title: String,
    pub artist: String,
    pub path: Option<PathBuf>,
    pub loading: Option<u64>,
    pub finished: bool,
    pub kind: Kind,
    pub format: Option<AudioFormat>,
    pub cover: Option<(u64, Arc<Cover>)>,
    pub track: Option<(u64, Arc<Track>)>,
    pub slot: Option<playlist::SlotTag>,
…
```

### [CTL-42] Platine

Titre et dernier état publié par le mixeur.

`app/src-tauri/src/controller/decks.rs` ligne 35

```rust
#[derive(Debug, Clone)]
pub struct DeckSide {
    pub meta: DeckMeta,
    pub status: DeckStatus,
}
```

### [CTL-43] État d'une platine

En lecture, prête, active (chargement, lecture ou en attente), libellé et remise à zéro.

`app/src-tauri/src/controller/decks.rs` ligne 51

```rust
impl DeckSide {
    pub fn is_playing(&self) -> bool {
        self.status.state == DeckState::Playing && !self.meta.finished
    }

    pub fn is_cued(&self) -> bool {
        self.meta.path.is_some() && !self.meta.finished
    }

    pub fn is_active(&self) -> bool {
        self.meta.loading.is_some() || self.is_playing() || self.is_cued()
    }
…
```

### [CTL-44] Chargement d'un titre

Décode un titre en arrière-plan ; seul le dernier chargement demandé est retenu.

`app/src-tauri/src/controller/decks.rs` ligne 92

```rust
pub(super) fn request_load(&mut self, deck: Deck, entry: Entry, play: bool) {
    self.next_job += 1;
    let job = self.next_job;
    self.decks[deck.index()].meta = DeckMeta {
        title: entry.title.clone(),
        artist: entry.artist.clone(),
        path: Some(entry.path.clone()),
        loading: Some(job),
        finished: false,
        kind: entry.kind,
        format: None,
        cover: None,
…
```

### [CTL-45] Titre décodé

Charge le titre dans le mixeur, le lance si demandé, déclenche un fondu en attente ou signale l'erreur.

`app/src-tauri/src/controller/decks.rs` ligne 122

```rust
pub(super) fn on_decoded(
    &mut self,
    deck: Deck,
    job: u64,
    result: Result<Track, String>,
    play: bool,
) {
    let i = deck.index();
    if self.decks[i].meta.loading != Some(job) {
        return;
    }
    self.decks[i].meta.loading = None;
…
```

### [CTL-46] Fin de titre

Marque la platine comme terminée.

`app/src-tauri/src/controller/decks.rs` ligne 185

```rust
pub(super) fn on_ended(&mut self, i: usize) {
    let side = &mut self.decks[i];
    side.meta.finished = true;
    side.status.state = DeckState::Finished;
    side.status.position = side.status.frames;
}
```

### [CTL-47] Retour au début

Remet au début une platine terminée avant de la relancer.

`app/src-tauri/src/controller/decks.rs` ligne 193

```rust
fn rewind_if_finished(&mut self, deck: Deck) {
    let side = &mut self.decks[deck.index()];
    if side.meta.finished {
        side.meta.finished = false;
        self.send(Command::Stop(deck.id()));
    }
}
```

### [CTL-48] Fondu

Lance la platine cible et le fondu du crossfader vers elle.

`app/src-tauri/src/controller/decks.rs` ligne 202

```rust
pub(super) fn crossfade_to(&mut self, to: Deck) {
    if !self.decks[to.index()].is_ready() {
        return;
    }
    self.rewind_if_finished(to);
    self.send(Command::Play(to.id()));
    self.send(Command::StartCrossfade {
        to: to.id(),
        frames: (self.fade.max(0.1) * self.sample_rate as f32) as usize,
    });
}
```

### [CTL-49] Fondu ou chargement

Fait le fondu si la platine cible a un titre, sinon charge le suivant de la playlist puis fait le fondu.

`app/src-tauri/src/controller/decks.rs` ligne 215

```rust
pub(super) fn fade_or_fetch(&mut self, to: Deck) {
    let side = &self.decks[to.index()];
    if side.meta.loading.is_some() {
        self.pending_fade = Some(to);
    } else if side.is_playing() || side.is_cued() {
        self.crossfade_to(to);
    } else if let Some(e) = self.take_next_auto() {
        self.request_load(to, e, false);
        self.pending_fade = Some(to);
        self.emit_playlist();
    } else {
        self.notice("warn", "Plus aucun titre dans la playlist.");
…
```

### [CTL-50] Bouton suivant

Sur une platine en lecture : fondu vers l'autre. Sur une platine arrêtée : charge le titre suivant.

`app/src-tauri/src/controller/decks.rs` ligne 231

```rust
pub(super) fn next(&mut self, deck: Deck) {
    let i = deck.index();
    if self.is_playing(i) {
        self.fade_or_fetch(Deck::from_index(1 - i));
    } else if self.decks[i].meta.loading.is_none() {
        match self.take_next_auto() {
            Some(e) => {
                self.request_load(deck, e, false);
                self.emit_playlist();
            }
            None => self.notice("warn", "Plus aucun titre dans la playlist."),
        }
…
```

### [CTL-51] Retour en playlist

Remet en tête de la file À suivre un titre chargé mais jamais lu qu'on remplace.

`app/src-tauri/src/controller/decks.rs` ligne 247

```rust
pub(super) fn return_cued(&mut self, deck: Deck) {
    let side = &self.decks[deck.index()];
    if side.meta.loading.is_some() || side.meta.finished || side.status.position != 0 {
        return;
    }
    if let Some(path) = side.meta.path.clone() {
        self.upnext
            .insert(vec![playlist::make_entry(&path, &self.categories)], Some(0));
    }
}
```

### [CTL-52] Auto-mix

Garde les deux platines garnies : démarre la première, prépare la suivante.

`app/src-tauri/src/controller/decks.rs` ligne 259

```rust
pub(super) fn fill_automix(&mut self) {
    if !self.automix {
        return;
    }
    let mut changed = self.rotation_fill();
    if !self.decks[0].is_active() && !self.decks[1].is_active() {
        if let Some(e) = self.take_next_auto() {
            let start = Deck::from_index(self.on_air_side());
            self.request_load(start, e, true);
            changed = true;
        }
    }
…
```

### [CTL-53] Chargement depuis la playlist

Charge une entrée sur une platine, sauf si celle-ci est à l'antenne ou le fichier illisible.

`app/src-tauri/src/controller/decks.rs` ligne 286

```rust
pub(super) fn load_entry(&mut self, id: u64, deck: Deck) {
    if self.is_playing(deck.index()) {
        self.notice(
            "warn",
            format!(
                "La platine {} est à l'antenne : arrête-la avant d'y charger un titre.",
                deck.label()
            ),
        );
    } else if let Some(bad) = self
        .playlist
        .entries()
…
```

### [CTL-54] Lecture

Lance une platine prête.

`app/src-tauri/src/controller/decks.rs` ligne 311

```rust
pub(super) fn play(&mut self, deck: Deck) {
    if self.decks[deck.index()].is_ready() {
        self.rewind_if_finished(deck);
        self.send(Command::Play(deck.id()));
    }
}
```

### [CTL-55] Arrêt

Arrête une platine et la remet au début.

`app/src-tauri/src/controller/decks.rs` ligne 319

```rust
pub(super) fn stop(&mut self, deck: Deck) {
    self.send(Command::Stop(deck.id()));
    self.decks[deck.index()].meta.finished = false;
}
```

### [CTL-56] Éjection

Vide une platine qui n'est pas en lecture.

`app/src-tauri/src/controller/decks.rs` ligne 325

```rust
pub(super) fn eject(&mut self, deck: Deck) {
    if !self.is_playing(deck.index()) {
        self.send(Command::Eject(deck.id()));
        self.decks[deck.index()].reset();
        self.fill_automix();
    }
}
```

### [CTL-57] Déplacement

Place la lecture à une fraction du titre.

`app/src-tauri/src/controller/decks.rs` ligne 334

```rust
pub(super) fn seek(&mut self, deck: Deck, fraction: f32) {
    let side = &mut self.decks[deck.index()];
    let frames = side.status.frames;
    if frames == 0 {
        return;
    }
    let target = (fraction.clamp(0.0, 1.0) as f64 * frames as f64) as usize;
    side.meta.finished = false;
    self.send(Command::Seek(
        deck.id(),
        target.min(frames.saturating_sub(1)),
    ));
…
```

### [CTL-58] Réglage de l'auto-mix

Transmet l'activation et la durée de fondu au mixeur.

`app/src-tauri/src/controller/decks.rs` ligne 349

```rust
pub(super) fn send_automix(&self) {
    self.send(Command::SetAutoMix {
        enabled: self.automix,
        fade_frames: (self.fade * self.sample_rate as f32) as usize,
    });
}
```

### [CTL-59] Vue d'une platine

Convertit trames en secondes pour l'interface.

`app/src-tauri/src/controller/decks.rs` ligne 357

```rust
fn deck_view(&self, i: usize) -> DeckView {
    let side = &self.decks[i];
    let rate = self.sample_rate as f64;
    DeckView {
        state: side.state_label(),
        position: side.status.position as f64 / rate,
        duration: side.status.frames as f64 / rate,
        title: side.meta.title.clone(),
        artist: side.meta.artist.clone(),
        path: side.meta.path.clone(),
        format: side.meta.format.as_ref().map(format_label),
        cover: side.meta.cover.as_ref().map(|(id, _)| *id),
…
```

### [CTL-60] Publication de l'état

Envoie la vue d'état à l'interface.

`app/src-tauri/src/controller/decks.rs` ligne 385

```rust
pub(super) fn emit_state(&self) {
    let side = self.on_air_side();
    let view = StateView {
        decks: [self.deck_view(0), self.deck_view(1)],
        crossfader: self.crossfader,
        peak: self.peak,
        deck_peak: self.deck_peak,
        deck_gain_db: self.deck_gain_db,
        deck_pitch: self.deck_pitch,
        cue: CueView {
            decks: self.deck_cue,
            device: self
…
```

### [CTL-61] Fréquence de purge

Purge de l'historique au plus une fois par heure.

`app/src-tauri/src/controller/automation.rs` ligne 13

```rust
const PURGE_EVERY: Duration = Duration::from_secs(3600);
```

### [CTL-62] Rafraîchissement des règles

Toutes les 30 s, seuls les motifs d'attente sont republiés (événement blast://blocked).

`app/src-tauri/src/controller/automation.rs` ligne 15

```rust
const RULES_REFRESH_EVERY: Duration = Duration::from_secs(30);
```

### [CTL-63] Taille de l'historique affiché *(retiré)*

Nombre de passages envoyés à l'interface ; remplacé par la taille des tampons mémoire [CFG-06].

### [CTL-64] Passage en cours

Platine, fichier, ligne d'historique et heure de début.

`app/src-tauri/src/controller/automation.rs` ligne 18

```rust
pub struct CurrentPlay {
    pub deck: usize,
    pub path: PathBuf,
    pub hist_id: Option<i64>,
    pub started: Instant,
}
```

### [CTL-65] État d'automation

Historique (base et tampons mémoire), réglages, passage en cours et horloges d'entretien.

`app/src-tauri/src/controller/automation.rs` ligne 26

```rust
pub struct AutoState {
    pub history: Option<History>,
    pub settings: AutomationSettings,
    pub current: Option<CurrentPlay>,
    pub last_purge: Option<Instant>,
    pub last_rules_refresh: Instant,
}
```

### [CTL-66] Choix du titre suivant

Titre conforme, titre forcé faute de mieux, ou playlist vide.

`app/src-tauri/src/controller/automation.rs` ligne 51

```rust
pub enum NextPick {
    Clean(u64),
    Forced { id: u64, title: String, why: String },
    Empty,
}
```

### [CTL-67] Sélection du titre suivant

Premier titre lisible conforme aux règles ; sinon le premier titre lisible, avec le motif.

`app/src-tauri/src/controller/automation.rs` ligne 58

```rust
pub fn pick_next<'a>(
    entries: impl IntoIterator<Item = &'a Entry>,
    mut violation: impl FnMut(&Entry) -> Option<String>,
) -> NextPick {
    let mut fallback = None;
    for e in entries.into_iter().filter(|e| e.error.is_none()) {
        match violation(e) {
            None => return NextPick::Clean(e.id),
            Some(why) => {
                fallback.get_or_insert_with(|| (e.id, e.title.clone(), why));
            }
        }
…
```

### [CTL-68] Motif d'attente

Même artiste déjà sur une platine, ou règle enfreinte selon l'historique ; jingles, pubs et titres d'émission en sont exemptés.

`app/src-tauri/src/controller/automation.rs` ligne 79

```rust
pub(super) fn violation_for(&self, e: &Entry, now: i64) -> Option<String> {
    if e.error.is_some() || e.slot.as_ref().is_some_and(|s| s.fixed) {
        return None;
    }
    self.violation_of(&e.path.to_string_lossy(), &e.title, &e.artist, e.kind, now)
}
```

### [CTL-69] Titre suivant

Prend d'abord le premier titre lisible de la file À suivre ; sinon retire de la playlist le titre choisi et prévient si les règles n'ont pas pu être respectées.

`app/src-tauri/src/controller/automation.rs` ligne 126

```rust
pub(super) fn take_next_auto(&mut self) -> Option<Entry> {
    if let Some(id) = self
        .upnext
        .entries()
        .iter()
        .find(|e| e.error.is_none() && !super::voicetrack::is_voice(&e.path))
        .map(|e| e.id)
    {
        return self.upnext.remove(id);
    }
    let now = now_secs();
    let pick = pick_next(self.playlist.entries(), |e| self.violation_for(e, now));
…
```

### [CTL-70] Suivi des passages

Ouvre un passage typé quand un titre passe à l'antenne, le clôt avec sa durée quand il en sort.

`app/src-tauri/src/controller/automation.rs` ligne 153

```rust
pub(super) fn track_history(&mut self) {
    let side = self.on_air_side();
    let d = &self.decks[side];
    let on_air = matches!(d.status.state, DeckState::Playing | DeckState::Paused)
        && !d.meta.finished
        && !self.blind.hides_history();
    let now_path = if on_air { d.meta.path.clone() } else { None };
    let unchanged = matches!(
        (&self.auto.current, &now_path),
        (Some(cp), Some(p)) if cp.deck == side && &cp.path == p
    );
    if unchanged {
…
```

### [CTL-71] Effacement de l'historique

Vide l'historique et détache le passage en cours.

`app/src-tauri/src/controller/automation.rs` ligne 225

```rust
pub(super) fn history_clear(&mut self) {
    if let Some(history) = self.auto.history.as_mut() {
        if let Err(e) = history.clear() {
            self.notice("error", format!("Impossible de vider l'historique : {e}"));
        }
    }
    if let Some(cp) = self.auto.current.as_mut() {
        cp.hist_id = None;
    }
    self.emit_history();
    self.emit_playlist();
}
```

### [CTL-72] Nouveaux réglages d'automation

Applique les règles, redimensionne les tampons mémoire et relance la purge.

`app/src-tauri/src/controller/automation.rs` ligne 239

```rust
pub(super) fn apply_automation(&mut self, settings: AutomationSettings) {
    if settings != self.auto.settings {
        if let Some(history) = self.auto.history.as_mut() {
            if let Err(e) = history.set_capacity(settings.memory_size as usize) {
                journal::warn(format!("historique (rechargement) : {e}"));
            }
        }
        self.auto.settings = settings;
        self.auto.last_purge = None;
        self.emit_playlist();
    }
}
```

### [CTL-73] Entretien

Purge horaire et rafraîchissement des motifs d'attente.

`app/src-tauri/src/controller/automation.rs` ligne 253

```rust
pub(super) fn housekeeping(&mut self) {
    let purge_due = self
        .auto
        .last_purge
        .is_none_or(|t| t.elapsed() > PURGE_EVERY);
    if purge_due {
        self.auto.last_purge = Some(Instant::now());
        self.purge_history();
    }
    self.library_poll();
    if self.auto.last_rules_refresh.elapsed() > RULES_REFRESH_EVERY {
        self.auto.last_rules_refresh = Instant::now();
…
```

### [CTL-74] Purge de l'historique

Supprime les passages plus anciens que la durée de conservation.

`app/src-tauri/src/controller/automation.rs` ligne 270

```rust
fn purge_history(&mut self) {
    let days = self.auto.settings.history_days;
    let Some(history) = self.auto.history.as_mut().filter(|_| days > 0) else {
        return;
    };
    let cutoff = now_secs() - days as i64 * 86_400;
    match history.purge_older_than(cutoff) {
        Ok(0) => {}
        Ok(n) => {
            journal::info(format!(
                "historique : {n} passage(s) de plus de {days} jours purgé(s)"
            ));
…
```

### [CTL-75] Publication de l'historique

Envoie les tampons mémoire (global et par catégorie) sans interroger la base.

`app/src-tauri/src/controller/automation.rs` ligne 289

```rust
pub(super) fn emit_history(&self) {
    let view = match &self.auto.history {
        Some(h) => {
            let rows = |k| h.rows(k).iter().cloned().collect();
            HistoryView {
                all: rows(None),
                morceau: rows(Some(Kind::Morceau)),
                jingle: rows(Some(Kind::Jingle)),
                pub_: rows(Some(Kind::Pub)),
                stats: h.stats().ok(),
                current: self.auto.current.as_ref().and_then(|c| c.hist_id),
                capacity: self.auto.settings.memory_size,
…
```

### [CTL-76] Fréquence des statistiques

Relevé des auditeurs toutes les 10 s.

`app/src-tauri/src/controller/cast.rs` ligne 12

```rust
const STATS_EVERY: Duration = Duration::from_secs(10);
```

### [CTL-77] État de diffusion

Sorties, fils d'envoi, états, statistiques, titre en cours et prise antenne.

`app/src-tauri/src/controller/cast.rs` ligne 15

```rust
pub struct CastState {
    pub outputs: Vec<OutputConfig>,
    pub caster: Caster,
    pub casting: bool,
    pub status: HashMap<String, OutputStatus>,
    pub stats: HashMap<String, (Option<Listeners>, u32)>,
    pub live_since: HashMap<String, u64>,
    pub session_peak: u32,
    pub last_stats: Instant,
    pub master: Vec<f32>,
    pub song: String,
}
```

### [CTL-78] Calculs de diffusion

Total des auditeurs en direct et vues des sorties.

`app/src-tauri/src/controller/cast.rs` ligne 29

```rust
impl CastState {
    pub fn new(outputs: Vec<OutputConfig>, sample_rate: u32) -> Self {
        Self {
            outputs,
            caster: Caster::new(sample_rate),
            casting: false,
            status: HashMap::new(),
            stats: HashMap::new(),
            live_since: HashMap::new(),
            session_peak: 0,
            last_stats: Instant::now(),
            master: Vec::with_capacity(sample_rate as usize),
…
```

### [CTL-79] Envoi du son

Transmet la prise antenne aux fils d'envoi pendant la diffusion.

`app/src-tauri/src/controller/cast.rs` ligne 91

```rust
pub(super) fn pump_master(&mut self) {
    let Some(engine) = self.engine.as_mut() else {
        return;
    };
    let cast = &mut self.cast;
    cast.master.clear();
    engine.read_master(&mut cast.master);
    if cast.casting && cast.caster.is_active() && !cast.master.is_empty() {
        cast.caster.push(Arc::from(&cast.master[..]));
    }
}
```

### [CTL-80] États des sorties

Relève les changements d'état et l'heure de passage en direct.

`app/src-tauri/src/controller/cast.rs` ligne 104

```rust
pub(super) fn pump_caster(&mut self) {
    let updates = self.cast.caster.poll();
    if updates.is_empty() {
        return;
    }
    for u in updates {
        if u.status == OutputStatus::Live {
            self.cast
                .live_since
                .entry(u.id.clone())
                .or_insert_with(now_ms);
            self.cast.last_stats = Instant::now() - Duration::from_secs(8);
…
```

### [CTL-81] Titre à l'antenne

« Artiste - Titre » de la platine à l'antenne.

`app/src-tauri/src/controller/cast.rs` ligne 128

```rust
pub(super) fn now_playing(&self) -> String {
    if let Some(text) = self.blind.output_text() {
        return text;
    }
    let side = self.on_air_side();
    if !self.is_playing(side) {
        return String::new();
    }
    let m = &self.decks[side].meta;
    if m.kind != blast_library::Kind::Morceau {
        return String::new();
    }
…
```

### [CTL-82] Changement de titre

Met à jour le titre envoyé aux serveurs et à OBS.

`app/src-tauri/src/controller/cast.rs` ligne 147

```rust
pub(super) fn update_song(&mut self) {
    let song = self.now_playing();
    if !song.is_empty() && song != self.cast.song {
        self.cast.song = song;
        self.cast.caster.set_metadata(&self.cast.song);
        self.obs_now_playing();
        self.emit_cast();
        let song = self.cast.song.clone();
        self.chat_announce(&song);
    }
}
```

### [CTL-83] Début de diffusion

Démarre chaque sortie active qui a un mot de passe.

`app/src-tauri/src/controller/cast.rs` ligne 160

```rust
pub(super) fn start_casting(&mut self) {
    self.cast.session_peak = 0;
    let enabled: Vec<OutputConfig> = self
        .cast
        .outputs
        .iter()
        .filter(|o| o.enabled)
        .cloned()
        .collect();
    if enabled.is_empty() {
        self.notice(
            "warn",
…
```

### [CTL-84] Fin de diffusion

Arrête toutes les sorties.

`app/src-tauri/src/controller/cast.rs` ligne 206

```rust
pub(super) fn stop_casting(&mut self) {
    let cast = &mut self.cast;
    cast.casting = false;
    cast.live_since.clear();
    cast.stats.clear();
    cast.caster.stop_all();
    for s in cast.status.values_mut() {
        *s = OutputStatus::Off;
    }
    self.emit_cast();
}
```

### [CTL-85] Nouvelles sorties

Applique les sorties modifiées ; relance la diffusion en cours, y compris après une erreur.

`app/src-tauri/src/controller/cast.rs` ligne 219

```rust
pub(super) fn apply_outputs(&mut self, outputs: Vec<OutputConfig>) {
    let errored = self
        .cast
        .status
        .values()
        .any(|s| matches!(s, OutputStatus::Error(_)));
    if outputs == self.cast.outputs && !(self.cast.casting && errored) {
        return;
    }
    let cast = &mut self.cast;
    cast.outputs = outputs;
    let ids: Vec<String> = cast.outputs.iter().map(|o| o.id.clone()).collect();
…
```

### [CTL-86] Relevé des auditeurs

Interroge les serveurs en direct en arrière-plan.

`app/src-tauri/src/controller/cast.rs` ligne 242

```rust
pub(super) fn poll_listeners(&mut self) {
    if !self.cast.casting || self.cast.last_stats.elapsed() < STATS_EVERY {
        return;
    }
    self.cast.last_stats = Instant::now();
    for o in self
        .cast
        .outputs
        .iter()
        .filter(|o| self.cast.is_live(&o.id))
    {
        let cfg = o.clone();
…
```

### [CTL-87] Auditeurs reçus

Met à jour compteurs et pics ; les échecs vont au journal.

`app/src-tauri/src/controller/cast.rs` ligne 263

```rust
pub(super) fn on_listeners(&mut self, id: String, result: Result<Listeners, String>) {
    let l = match result {
        Ok(l) => l,
        Err(e) => {
            crate::journal::warn(format!("statistiques {id} : {e}"));
            return;
        }
    };
    let entry = self.cast.stats.entry(id).or_insert((None, 0));
    entry.0 = Some(l);
    entry.1 = entry.1.max(l.current);
    if let Some(total) = self.cast.total_listeners() {
…
```

### [CTL-88] Publication de la diffusion

Envoie la vue de diffusion.

`app/src-tauri/src/controller/cast.rs` ligne 281

```rust
pub(super) fn emit_cast(&self) {
    self.emit(EV_CAST, &self.cast.view());
}
```

### [CTL-89] État OBS

Client, réglages et vue.

`app/src-tauri/src/controller/obs.rs` ligne 8

```rust
pub struct ObsState {
    pub client: Option<AuraClient>,
    pub settings: AuraSettings,
    pub view: ObsView,
}
```

### [CTL-90] Mise à jour de l'état OBS

Transforme les événements OBS en vue et en messages.

`app/src-tauri/src/controller/obs.rs` ligne 15

```rust
impl ObsState {
    pub fn new(settings: AuraSettings) -> Self {
        Self {
            client: None,
            view: ObsView {
                app: settings.app().into(),
                ..ObsView::idle("off", settings.now_playing_source.clone())
            },
            settings,
        }
    }
```

### [CTL-91] Connexion à OBS

Démarre le client OBS avec le mot de passe du trousseau.

`app/src-tauri/src/controller/obs.rs` ligne 116

```rust
pub(super) fn obs_connect(&mut self) {
    self.obs.client = None;
    let pw = self.secrets.get(AURA_KEY);
    self.obs.client = Some(AuraClient::start(self.obs.settings.clone(), pw));
    self.obs.view.status = "connecting";
    self.obs.view.detail.clear();
    self.emit_obs();
}
```

### [CTL-92] Déconnexion d'OBS

Arrête le client et remet la vue à zéro.

`app/src-tauri/src/controller/obs.rs` ligne 126

```rust
fn obs_disconnect(&mut self) {
    self.obs.client = None;
    self.obs.view = ObsView::idle("off", self.obs.settings.now_playing_source.clone());
    self.emit_obs();
}
```

### [CTL-93] Commande OBS

Envoie une commande si OBS est connecté, sinon prévient.

`app/src-tauri/src/controller/obs.rs` ligne 133

```rust
fn obs_send(&self, cmd: ObsCommand) {
    match &self.obs.client {
        Some(a) if self.obs.connected() => a.send(cmd),
        _ => self.notice(
            "warn",
            "OBS n'est pas connecté (panneau AURA OBS → Connecter).",
        ),
    }
}
```

### [CTL-94] Titre dans OBS

Écrit le titre en cours dans la source texte choisie.

`app/src-tauri/src/controller/obs.rs` ligne 144

```rust
pub(super) fn obs_now_playing(&self) {
    if let Ok(Some(a)) = &self.aura_audio {
        a.set_title(&self.cast.song);
    }
    let src = self.obs.settings.now_playing_source.trim();
    if src.is_empty() || !self.obs.connected() || self.cast.song.is_empty() {
        return;
    }
    if let Some(a) = &self.obs.client {
        a.send(ObsCommand::SetText {
            source: src.to_string(),
            text: self.cast.song.clone(),
…
```

### [CTL-95] Actions OBS

Exécute les actions du panneau AURA · OBS.

`app/src-tauri/src/controller/obs.rs` ligne 161

```rust
pub(super) fn handle_obs(&mut self, action: ObsAction) {
    match action {
        ObsAction::Connect => self.obs_connect(),
        ObsAction::Disconnect => self.obs_disconnect(),
        ObsAction::Scene { name } => self.obs_send(ObsCommand::SetScene(name)),
        ObsAction::Stream => self.obs_send(ObsCommand::ToggleStream),
        ObsAction::Record => self.obs_send(ObsCommand::ToggleRecord),
        ObsAction::RecordPause => {
            if self.obs.view.record {
                self.obs_send(ObsCommand::ToggleRecordPause)
            } else {
                self.notice("warn", "Aucun enregistrement en cours dans OBS.")
…
```

### [CTL-96] Événements OBS

Applique les événements reçus et publie la vue.

`app/src-tauri/src/controller/obs.rs` ligne 188

```rust
pub(super) fn pump_obs(&mut self) {
    let Some(a) = &self.obs.client else {
        return;
    };
    let events = a.poll();
    if events.is_empty() {
        return;
    }
    let mut send_song = false;
    for e in events {
        send_song |= matches!(e, ObsEvent::Connected { .. });
        let level = if matches!(e, ObsEvent::Error(_)) {
…
```

### [CTL-97] Nouveaux réglages OBS

Reconnecte si les réglages changent ou après une erreur.

`app/src-tauri/src/controller/obs.rs` ligne 215

```rust
pub(super) fn apply_aura(&mut self, settings: AuraSettings) {
    let errored = self.obs.client.is_some() && self.obs.view.status == "error";
    if settings == self.obs.settings && !errored {
        return;
    }
    let reconnect = self.obs.client.is_some();
    self.obs.view.now_playing_source = settings.now_playing_source.clone();
    self.obs.view.app = settings.app().into();
    self.obs.settings = settings;
    if reconnect {
        self.obs_connect();
    } else {
…
```

### [CTL-98] Publication OBS

Envoie la vue OBS.

`app/src-tauri/src/controller/obs.rs` ligne 232

```rust
pub(super) fn emit_obs(&self) {
    self.emit(EV_OBS, &self.obs.view);
}
```

### [CTL-99] Pad chargé

Nom, couleur, fichier, son décodé ou erreur.

`app/src-tauri/src/controller/pads.rs` ligne 13

```rust
pub struct Pad {
    pub name: String,
    pub color: String,
    pub mode: String,
    pub path: PathBuf,
    pub track: Option<Arc<Track>>,
    pub error: Option<String>,
}
```

### [CTL-100] État de la Sound FX

Pads et masque des pads en cours de lecture.

`app/src-tauri/src/controller/pads.rs` ligne 23

```rust
#[derive(Default)]
pub struct PadState {
    pub pads: HashMap<u16, Pad>,
    pub mask: u64,
}
```

### [CTL-101] Synchronisation des pads

Décode les pads ajoutés ou modifiés, arrête et retire les pads supprimés.

`app/src-tauri/src/controller/pads.rs` ligne 43

```rust
pub(super) fn sync_pads(&mut self, sb: &SoundboardSettings) {
    self.send(Command::SetSfxGain(db_to_gain(sb.volume_db)));
    let wanted: Vec<_> = sb
        .pads
        .iter()
        .filter(|p| p.index < PAD_COUNT && !p.path.as_os_str().is_empty())
        .collect();
    let gone: Vec<u16> = self
        .pads
        .pads
        .keys()
        .copied()
…
```

### [CTL-102] Pad décodé

Range le son décodé ou l'erreur.

`app/src-tauri/src/controller/pads.rs` ligne 109

```rust
pub(super) fn on_pad_decoded(
    &mut self,
    index: u16,
    path: PathBuf,
    result: Result<Track, String>,
) {
    let Some(p) = self.pads.pads.get_mut(&index).filter(|p| p.path == path) else {
        return;
    };
    match result {
        Ok(t) => {
            p.track = Some(Arc::new(t));
…
```

### [CTL-103] Pad pressé

Joue le son selon le mode du pad (normal : arrête s'il joue déjà ; boucle : relance en continu ; maintenu : repart du début), ou explique pourquoi il n'est pas prêt.

`app/src-tauri/src/controller/pads.rs` ligne 129

```rust
pub(super) fn pad_play(&mut self, index: u16) {
    let hold = self.pads.pads.get(&index).is_some_and(|p| p.mode == "hold");
    if self.pads.is_playing(index) && !hold {
        self.send(Command::StopSfx(index));
        return;
    }
    let Some(p) = self.pads.pads.get(&index) else {
        return;
    };
    match (&p.track, &p.error) {
        (Some(t), _) => self.send(Command::PlaySfx {
            pad: index,
…
```

### [CTL-104] Publication des pads

Envoie la vue de la Sound FX.

`app/src-tauri/src/controller/pads.rs` ligne 150

```rust
pub(super) fn emit_pads(&self) {
    let mut pads: Vec<PadView> = self
        .pads
        .pads
        .iter()
        .map(|(i, p)| PadView {
            index: *i,
            name: p.name.clone(),
            color: p.color.clone(),
            mode: p.mode.clone(),
            path: p.path.clone(),
            ready: p.track.is_some(),
…
```

### [CTL-105] Scan de fichiers

Développe dossiers et fichiers en entrées, en arrière-plan.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 11

```rust
pub(super) fn scan(
    &self,
    paths: Vec<PathBuf>,
    index: Option<usize>,
    to_deck: Option<Deck>,
    upnext: bool,
) {
    let tx = self.work_tx.clone();
    let cats = self.categories.clone();
    thread::spawn(move || {
        let files = playlist::expand(&paths);
        let entries = files
…
```

### [CTL-106] Fichiers scannés

Enregistre en bibliothèque, charge le premier titre sur la platine visée, ajoute le reste à la playlist ou à la file À suivre.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 36

```rust
pub(super) fn on_scanned(
    &mut self,
    mut entries: Vec<Entry>,
    index: Option<usize>,
    to_deck: Option<Deck>,
    upnext: bool,
) {
    if entries.is_empty() {
        self.notice("warn", "Aucun fichier audio trouvé.");
        return;
    }
    let errors = entries.iter().filter(|e| e.error.is_some()).count();
…
```

### [CTL-107] Publication de la playlist

Envoie la playlist avec le motif d'attente de chaque titre.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 92

```rust

```

### [CTL-108] État du micro

Disponibilité, ouverture, niveau, ducking, nom et erreur.

`app/src-tauri/src/controller/voice.rs` ligne 8

```rust
pub struct MicState {
    pub available: bool,
    pub open: bool,
    pub peak: f32,
    pub duck: f32,
    pub name: Option<String>,
    pub error: Option<String>,
}
```

### [CTL-109] Micro demandé

Traduit les réglages en choix de micro pour le moteur.

`app/src-tauri/src/controller/voice.rs` ligne 32

```rust
pub fn mic_input(v: &VoiceSettings) -> MicInput {
    if !v.enabled {
        return MicInput::Off;
    }
    match v.input_device.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => MicInput::Named(name.to_string()),
        _ => MicInput::Default,
    }
}
```

### [CTL-110] Réglages de voix

Transmet gains, égaliseur, ducking, retour et préréglage au mixeur.

`app/src-tauri/src/controller/voice.rs` ligne 44

```rust
pub(super) fn apply_voice(&self, v: &VoiceSettings) {
    self.send(Command::SetMicParams(MicParams {
        gain_db: v.mic_gain_db,
        low_db: v.low_db,
        mid_db: v.mid_db,
        high_db: v.high_db,
        highpass: v.highpass,
    }));
    self.send(Command::SetMusicGain(db_to_gain(v.music_gain_db)));
    self.send(Command::SetDuck {
        enabled: v.duck,
        level_db: v.duck_db,
…
```

### [CTL-111] Ouverture du micro

Ouvre ou ferme le micro, ou prévient s'il n'y en a pas.

`app/src-tauri/src/controller/voice.rs` ligne 64

```rust
pub(super) fn mic_open(&mut self, open: bool) {
    if self.mic.available {
        self.mic.open = open;
        self.send(Command::SetMicOpen(open));
    } else if open {
        self.notice(
            "warn",
            "Aucun micro disponible : vérifie Réglages → Audio, puis redémarre BLAST.",
        );
    }
}
```

### [CTL-121] Enregistrement d'un passage

Point d'entrée unique des passages : base et tampons mémoire en même temps ; si la base échoue, le passage reste en mémoire et l'erreur va au journal.

`app/src-tauri/src/controller/automation.rs` ligne 204

```rust
pub(super) fn record_play(&mut self, play: NewPlay) -> Option<i64> {
    let history = self.auto.history.as_mut()?;
    let (id, error) = history.record(play);
    if let Some(e) = error {
        journal::warn(format!(
            "historique (passage gardé en mémoire seulement) : {e}"
        ));
    }
    Some(id)
}
```

### [CTL-122] Fin d'un passage

Enregistre la durée réellement diffusée, en base et en mémoire.

`app/src-tauri/src/controller/automation.rs` ligne 216

```rust
pub(super) fn finish_play(&mut self, id: i64, duration: f64) {
    if let Some(history) = self.auto.history.as_mut() {
        if let Err(e) = history.finish(id, duration) {
            journal::warn(format!("historique (fin de passage) : {e}"));
        }
    }
}
```

### [CTL-123] Vue d'un jingle

Nom, fichier, durée, prêt, en erreur ou en cours de lecture.

`app/src-tauri/src/controller/views.rs` ligne 236

```rust
#[derive(Serialize, Clone)]
pub struct JingleView {
    pub index: usize,
    pub name: String,
    pub path: PathBuf,
    pub duration: Option<f64>,
    pub ready: bool,
    pub error: Option<String>,
    pub playing: bool,
}
```

### [CTL-124] Vue de la box à jingles

Jingles du dossier, dossier choisi et lecture en cours du dossier.

`app/src-tauri/src/controller/views.rs` ligne 248

```rust
#[derive(Serialize, Clone)]
pub struct JinglesView {
    pub items: Vec<JingleView>,
    pub dirs: Vec<PathBuf>,
    pub scanning: bool,
}
```

### [CTL-125] Nombre maximal de jingles

Au-delà de 500 fichiers, le reste du dossier est ignoré.

`app/src-tauri/src/controller/jingles.rs` ligne 16

```rust
const MAX_JINGLES: usize = 500;
```

### [CTL-126] Jingle chargé

Entrée du dossier, son décodé ou erreur.

`app/src-tauri/src/controller/jingles.rs` ligne 19

```rust
pub struct Jingle {
    pub entry: Entry,
    pub track: Option<Arc<Track>>,
    pub error: Option<String>,
}
```

### [CTL-127] Jingle en cours

Ligne d'historique et heure de départ d'un jingle lancé depuis la box.

`app/src-tauri/src/controller/jingles.rs` ligne 26

```rust
pub struct Cart {
    pub hist_id: Option<i64>,
    pub started: Instant,
}
```

### [CTL-128] État de la box à jingles

Dossier, jingles, génération du dernier scan et jingles en cours.

`app/src-tauri/src/controller/jingles.rs` ligne 32

```rust
#[derive(Default)]
pub struct JingleState {
    pub dirs: Vec<PathBuf>,
    pub items: Vec<Jingle>,
    pub generation: u64,
    pub scanning: bool,
    pub playing: HashMap<usize, Cart>,
}
```

### [CTL-129] Synchronisation des jingles

Applique le volume des jingles et relit le dossier s'il a changé.

`app/src-tauri/src/controller/jingles.rs` ligne 47

```rust
pub(super) fn sync_jingles(&mut self, settings: &JingleSettings) {
    self.send(Command::SetCartGain(db_to_gain(settings.volume_db)));
    if settings.dirs != self.jingles.dirs {
        self.jingles.dirs = settings.dirs.clone();
        self.rescan_jingles();
    }
}
```

### [CTL-130] Lecture du dossier de jingles

Arrête les jingles en cours, liste le dossier puis décode chaque jingle en arrière-plan ; un scan plus récent annule le précédent.

`app/src-tauri/src/controller/jingles.rs` ligne 56

```rust
pub(super) fn rescan_jingles(&mut self) {
    self.jingle_stop_all();
    self.jingles.generation += 1;
    self.jingles.items.clear();
    self.jingles.scanning = !self.jingles.dirs.is_empty();
    self.emit_jingles();
    if self.jingles.dirs.is_empty() {
        return;
    }
    let generation = self.jingles.generation;
    let dirs = self.jingles.dirs.clone();
    let cats = CategorySettings {
…
```

### [CTL-131] Lancement d'un jingle

Joue le jingle à l'antenne par-dessus la musique, avec son propre volume, et l'inscrit dans l'historique ; un second clic l'arrête.

`app/src-tauri/src/controller/jingles.rs` ligne 145

```rust
pub(super) fn jingle_play(&mut self, index: usize) {
    if self.jingles.playing.contains_key(&index) {
        self.send(Command::StopSfx(voice(index)));
        self.on_cart_ended(index);
        return;
    }
    let Some(j) = self.jingles.items.get(index) else {
        return;
    };
    let track = match (&j.track, &j.error) {
        (Some(t), _) => t.clone(),
        (None, Some(e)) => {
…
```

### [CTL-132] Arrêt des jingles

Coupe tous les jingles en cours et clôt leurs passages.

`app/src-tauri/src/controller/jingles.rs` ligne 194

```rust
pub(super) fn jingle_stop_all(&mut self) {
    self.send(Command::StopAllCarts);
    let playing: Vec<usize> = self.jingles.playing.keys().copied().collect();
    for index in playing {
        self.on_cart_ended(index);
    }
}
```

### [CTL-133] Fin d'un jingle

Clôt le passage du jingle avec sa durée réelle ; les fins de sons de pads restent hors historique.

`app/src-tauri/src/controller/jingles.rs` ligne 203

```rust
pub(super) fn on_cart_ended(&mut self, index: usize) {
    let Some(cart) = self.jingles.playing.remove(&index) else {
        return;
    };
    if let Some(id) = cart.hist_id {
        self.finish_play(id, cart.started.elapsed().as_secs_f64());
    }
    self.emit_jingles();
    self.emit_history();
}
```

### [CTL-134] Publication de la box à jingles

Envoie la vue de la box à jingles.

`app/src-tauri/src/controller/jingles.rs` ligne 226

```rust
pub(super) fn emit_jingles(&self) {
    let items = self
        .jingles
        .items
        .iter()
        .enumerate()
        .map(|(index, j)| JingleView {
            index,
            name: j.entry.title.clone(),
            path: j.entry.path.clone(),
            duration: j.entry.duration,
            ready: j.track.is_some(),
…
```

### [CTL-135] Avance de la playlist

Avec une grille active, l'auto-mix garde au moins 3 titres d'avance dans la playlist.

`app/src-tauri/src/controller/rotation.rs` ligne 17

```rust
const LOOKAHEAD: usize = 3;
```

### [CTL-136] Lot de scan

Les titres lus sont enregistrés en base par lots de 200.

`app/src-tauri/src/controller/rotation.rs` ligne 19

```rust
const SCAN_BATCH: usize = 200;
```

### [CTL-137] Tentatives de tirage

Nombre de tirages tentés si le fichier choisi a disparu du disque.

`app/src-tauri/src/controller/rotation.rs` ligne 21

```rust
const PICK_ATTEMPTS: usize = 8;
```

### [CTL-138] État des grilles

Grilles, dossiers et titres de la bibliothèque en mémoire, scan en cours, grille et case courantes, tirage aléatoire et avertissements déjà donnés.

`app/src-tauri/src/controller/rotation.rs` ligne 24

```rust
pub struct RotationState {
    pub rotation: Rotation,
    pub library_dirs: Vec<PathBuf>,
    pub tracks: Vec<LibraryTrack>,
    pub index: HashMap<String, usize>,
    pub scanning: bool,
    pub scanned: usize,
    pub clock_id: Option<String>,
    pub cursor: usize,
    pub fb_cursor: usize,
    pub rng: u64,
    pub warned: HashSet<String>,
…
```

### [CTL-139] Passage d'un titre

Met à jour en mémoire la date du dernier passage, pour que la pondération en tienne compte aussitôt.

`app/src-tauri/src/controller/rotation.rs` ligne 108

```rust
pub fn mark_played(&mut self, path: &str, at: i64) {
    if let Some(&i) = self.index.get(path) {
        self.tracks[i].last_played = Some(at);
        self.tracks[i].play_count += 1;
    }
}
```

### [CTL-140] Scan de la bibliothèque

Parcourt les dossiers en arrière-plan et ne relit que les fichiers nouveaux ou modifiés (date de modification).

`app/src-tauri/src/controller/rotation.rs` ligne 117

```rust
fn scan_library(
    dirs: Vec<PathBuf>,
    cats: CategorySettings,
    known: HashMap<String, i64>,
    tx: crossbeam_channel::Sender<Work>,
) {
    let files = playlist::expand(&dirs);
    let mut batch: Vec<TrackMeta> = Vec::with_capacity(SCAN_BATCH);
    for f in &files {
        let mtime = playlist::file_mtime(f);
        if mtime.is_some() && known.get(&*f.to_string_lossy()) == mtime.as_ref() {
            continue;
…
```

### [CTL-141] Chargement de la bibliothèque

Charge en mémoire les titres connus de la base.

`app/src-tauri/src/controller/rotation.rs` ligne 148

```rust
pub(super) fn load_library_tracks(&mut self) {
    let Some(history) = self.auto.history.as_ref() else {
        return;
    };
    match history.tracks() {
        Ok(t) => self.rot.set_tracks(t),
        Err(e) => journal::warn(format!("bibliothèque (lecture) : {e}")),
    }
    self.blind_refresh_warnings();
}
```

### [CTL-142] Relecture de la bibliothèque

Lance un scan des dossiers de la bibliothèque et des playlists M3U des catégories et émissions, sauf s'il en tourne déjà un.

`app/src-tauri/src/controller/rotation.rs` ligne 160

```rust
pub(super) fn library_rescan(&mut self) {
    if self.rot.scanning {
        self.notice("info", "Scan de la bibliothèque déjà en cours…");
        return;
    }
    let targets = self.rot.scan_targets();
    if targets.is_empty() {
        self.emit_library();
        return;
    }
    let known = self
        .auto
…
```

### [CTL-143] Nouveaux réglages de grilles

Applique les grilles (la case courante repart du début) et relit la bibliothèque si ses dossiers changent.

`app/src-tauri/src/controller/rotation.rs` ligne 206

```rust
pub(super) fn apply_rotation(&mut self, rotation: Rotation, library: &LibrarySettings) {
    let mut rescan = false;
    if rotation != self.rot.rotation {
        rescan = rotation.playlist_paths() != self.rot.rotation.playlist_paths();
        self.rot.rotation = rotation;
        self.rot.clock_id = None;
        self.rot.warned.clear();
        self.rot.refresh_lists();
        self.emit_state();
    }
    if library.dirs != self.rot.library_dirs {
        self.rot.library_dirs = library.dirs.clone();
…
```

### [CTL-144] Grille de l'heure

Grille du planning pour le jour et l'heure locaux, ou grille hors planning.

`app/src-tauri/src/controller/rotation.rs` ligne 226

```rust
pub(super) fn current_clock(&self) -> Option<ClockView> {
    let now = chrono::Local::now();
    let wd = now.weekday().num_days_from_monday() as usize;
    scheduled(&self.rot.rotation, wd, now.hour() as usize).map(|s| match s {
        Scheduled::Clock(c) => ClockView {
            id: c.id.clone(),
            name: c.name.clone(),
            color: c.color.clone(),
            program: false,
        },
        Scheduled::Program(p) => ClockView {
            id: p.id.clone(),
…
```

### [CTL-145] Remplissage par la grille

Ajoute à la playlist les titres de la grille ou de l'émission de l'heure jusqu'à avoir 3 titres d'avance ; tout repart du début quand l'heure change de contenu.

`app/src-tauri/src/controller/rotation.rs` ligne 246

```rust
pub(super) fn rotation_fill(&mut self) -> bool {
    let Some(clock) = self.current_clock() else {
        self.rot.clock_id = None;
        return false;
    };
    if self.rot.clock_id.as_deref() != Some(clock.id.as_str()) {
        self.rot.clock_id = Some(clock.id.clone());
        self.rot.cursor = 0;
        self.rot.fb_cursor = 0;
        self.rot.program_done = false;
        self.rot.program = Vec::new();
        if clock.program {
…
```

### [CTL-146] Tirage dans une catégorie

Titres de la catégorie absents de la playlist, de la file À suivre et des platines, conformes aux règles de séparation (et pas du même artiste qu'un titre déjà prévu), tirés avec pondération ; si aucun n'est conforme, les règles sont assouplies avec un avertissement.

`app/src-tauri/src/controller/rotation.rs` ligne 383

```rust
fn pick_from(&mut self, cat: &RotationCategory, pending: &[Entry]) -> Option<Entry> {
    let busy: HashSet<PathBuf> = self
        .playlist
        .entries()
        .iter()
        .chain(self.upnext.entries())
        .chain(pending)
        .map(|e| e.path.clone())
        .chain(self.decks.iter().filter_map(|d| d.meta.path.clone()))
        .collect();
    let queued_artists: HashSet<String> = self
        .playlist
…
```

### [CTL-147] Publication de la bibliothèque

Envoie dossiers, nombre de titres et état du scan.

`app/src-tauri/src/controller/rotation.rs` ligne 472

```rust
pub(super) fn emit_library(&self) {
    self.emit(
        EV_LIBRARY,
        &LibraryView {
            dirs: self.rot.library_dirs.clone(),
            tracks: self.rot.tracks.len(),
            scanning: self.rot.scanning,
            scanned: self.rot.scanned,
        },
    );
}
```

### [CTL-148] Vue de la grille active

Identifiant, nom, couleur de la grille ou de l'émission de l'heure, et s'il s'agit d'une émission.

`app/src-tauri/src/controller/views.rs` ligne 147

```rust
#[derive(Serialize, Clone)]
pub struct ClockView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub program: bool,
}
```

### [CTL-149] Vue de la bibliothèque

Dossiers, nombre de titres, scan en cours et titres lus.

`app/src-tauri/src/controller/views.rs` ligne 156

```rust
#[derive(Serialize, Clone)]
pub struct LibraryView {
    pub dirs: Vec<PathBuf>,
    pub tracks: usize,
    pub scanning: bool,
    pub scanned: usize,
}
```

### [CTL-150] Règles pour un titre

Vérifie un titre décrit par son fichier, son titre, son artiste et son type : platines puis historique ; commun à la playlist et aux grilles.

`app/src-tauri/src/controller/automation.rs` ligne 87

```rust
pub(super) fn violation_of(
    &self,
    path: &str,
    title: &str,
    artist: &str,
    kind: Kind,
    now: i64,
) -> Option<String> {
    if kind != Kind::Morceau {
        return None;
    }
    let rules = self.auto.rules();
…
```

### [CTL-151] Mélange de la playlist

Mélange simple ou en espaçant les artistes, avec le tirage aléatoire du contrôleur.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 93

```rust
pub(super) fn shuffle(&mut self, spread: bool) {
    let rot = &mut self.rot;
    let mut roll = || rot.roll();
    if spread {
        self.playlist.shuffle_spread(&mut roll);
    } else {
        self.playlist.shuffle(&mut roll);
    }
    self.emit_playlist();
}
```

### [CTL-152] Doublons de la playlist

Retire les doublons et indique combien ont été retirés.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 105

```rust
pub(super) fn dedupe(&mut self) {
    let n = self.playlist.dedupe();
    let msg = match n {
        0 => "Aucun doublon dans la playlist.".to_string(),
        1 => "1 doublon retiré de la playlist.".to_string(),
        n => format!("{n} doublons retirés de la playlist."),
    };
    self.notice("info", msg);
    self.emit_playlist();
}
```

### [CTL-153] Vue des motifs d'attente

Liste compacte (id, motif) des entrées bloquées par les règles de rotation.

`app/src-tauri/src/controller/views.rs` ligne 141

```rust
#[derive(Serialize, Clone)]
pub struct BlockedView {
    pub blocked: Vec<(u64, String)>,
}
```

### [CTL-154] Publication des motifs d'attente

Émet blast://blocked sans renvoyer toute la playlist.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 135

```rust
pub(super) fn emit_blocked(&self) {
    let now = now_secs();
    let blocked = self
        .playlist
        .entries()
        .iter()
        .filter_map(|e| self.violation_for(e, now).map(|why| (e.id, why)))
        .collect();
    self.emit(EV_BLOCKED, &BlockedView { blocked });
}
```

### [CTL-155] Délai de sauvegarde

Temps maximal entre une modification de la playlist et son écriture sur disque.

`app/src-tauri/src/controller/queue.rs` ligne 12

```rust
const SAVE_AFTER: Duration = Duration::from_secs(2);
```

### [CTL-156] Instantané de la playlist

Copie des entrées et des titres des platines envoyée au fil de sauvegarde.

`app/src-tauri/src/controller/queue.rs` ligne 15

```rust
struct Snapshot {
    entries: Vec<Entry>,
    upnext: Vec<Entry>,
    decks: Vec<PathBuf>,
}
```

### [CTL-157] État de la sauvegarde

Chemin de playlist.json, canal du fil de sauvegarde et heure de la première modification non écrite.

`app/src-tauri/src/controller/queue.rs` ligne 22

```rust
#[derive(Default)]
pub struct QueueState {
    path: Option<PathBuf>,
    tx: Option<Sender<Snapshot>>,
    dirty: Cell<Option<Instant>>,
}
```

### [CTL-158] Fil de sauvegarde

Écrit le dernier instantané reçu, hors du fil du contrôleur.

`app/src-tauri/src/controller/queue.rs` ligne 38

```rust
fn saver(path: PathBuf, rx: Receiver<Snapshot>) {
    while let Ok(mut snap) = rx.recv() {
        while let Ok(newer) = rx.try_recv() {
            snap = newer;
        }
        if let Err(e) = save_queue(&path, &snap.entries, &snap.upnext, &snap.decks) {
            journal::warn(format!(
                "sauvegarde de la playlist {} : {e}",
                path.display()
            ));
        }
    }
…
```

### [CTL-159] Reprise de la playlist

Au démarrage, recharge playlist.json : titres des platines puis file À suivre dans la file, la playlist à part, reclassées selon les catégories.

`app/src-tauri/src/controller/queue.rs` ligne 54

```rust
pub(super) fn restore_queue(&mut self, path: PathBuf) {
    if path.exists() {
        match load_queue(&path) {
            Ok(saved) => {
                let mut first: Vec<Entry> = saved
                    .decks
                    .iter()
                    .filter(|p| p.exists())
                    .map(|p| make_entry(p, &self.categories))
                    .collect();
                first.extend(saved.upnext);
                let n = first.len() + saved.entries.len();
…
```

### [CTL-160] Prise d'instantané

Copie la playlist, la file À suivre et les titres en cours sur les platines.

`app/src-tauri/src/controller/queue.rs` ligne 90

```rust
fn snapshot(&self) -> Snapshot {
    Snapshot {
        entries: self.playlist.entries().to_vec(),
        upnext: self.upnext.entries().to_vec(),
        decks: self
            .decks
            .iter()
            .filter(|d| !d.meta.finished)
            .filter_map(|d| d.meta.path.clone())
            .collect(),
    }
}
```

### [CTL-161] Sauvegarde différée

Envoie un instantané au fil de sauvegarde quand le délai est écoulé.

`app/src-tauri/src/controller/queue.rs` ligne 104

```rust
pub(super) fn save_queue_if_due(&mut self) {
    let due = self
        .queue
        .dirty
        .get()
        .is_some_and(|t| t.elapsed() >= SAVE_AFTER);
    if !due {
        return;
    }
    self.queue.dirty.set(None);
    let snap = self.snapshot();
    if let Some(tx) = &self.queue.tx {
…
```

### [CTL-162] Sauvegarde immédiate

Écrit la playlist tout de suite, à la fermeture de l'application.

`app/src-tauri/src/controller/queue.rs` ligne 121

```rust
pub(super) fn flush_queue(&mut self) {
    if self.queue.dirty.take().is_none() {
        return;
    }
    let Some(path) = self.queue.path.clone() else {
        return;
    };
    let snap = self.snapshot();
    if let Err(e) = save_queue(&path, &snap.entries, &snap.upnext, &snap.decks) {
        journal::warn(format!(
            "sauvegarde de la playlist {} : {e}",
            path.display()
…
```

### [CTL-163] Enregistrement en M3U

Écrit la playlist dans le fichier M3U choisi et indique le nombre de titres.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 117

```rust
pub(super) fn save_m3u(&mut self, path: PathBuf) {
    let entries = self.playlist.entries();
    match playlist::write_m3u(&path, entries) {
        Ok(()) => {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.notice(
                "info",
                format!("Playlist enregistrée : {name} ({} titres).", entries.len()),
            );
…
```

### [CTL-164] Lecture des playlists de catégories

Relit les M3U des catégories pour savoir quels titres de la bibliothèque y figurent.

`app/src-tauri/src/controller/rotation.rs` ligne 78

```rust
pub fn refresh_lists(&mut self) {
    self.lists = self
        .rotation
        .categories
        .iter()
        .flat_map(|c| c.rule.playlists.iter())
        .map(|p| {
            let set = playlist::read_m3u(Path::new(p))
                .iter()
                .map(|t| path_key(&t.to_string_lossy()))
                .collect();
            (path_key(p), set)
…
```

### [CTL-165] Début d'émission

Lit le M3U de l'émission quand son heure commence ; prévient s'il est vide ou introuvable.

`app/src-tauri/src/controller/rotation.rs` ligne 290

```rust
fn start_program(&mut self, id: &str) {
    let Some(p) = self.rot.rotation.program(id).cloned() else {
        return;
    };
    self.rot.program = playlist::read_m3u(Path::new(&p.path));
    if self.rot.program.is_empty() {
        self.notice(
            "warn",
            format!(
                "Émission « {} » : playlist {} vide ou introuvable.",
                p.name, p.path
            ),
…
```

### [CTL-166] Titre suivant de l'émission

Prend le titre suivant du M3U dans l'ordre, en sautant les fichiers absents ; tags de la bibliothèque s'il y est connu.

`app/src-tauri/src/controller/rotation.rs` ligne 313

```rust
fn program_next(&mut self, tag: SlotTag) -> Option<Entry> {
    while self.rot.cursor < self.rot.program.len() {
        let path = self.rot.program[self.rot.cursor].clone();
        self.rot.cursor += 1;
        if !path.is_file() {
            continue;
        }
        let known = self.rot.index.get(&*path.to_string_lossy()).copied();
        let entry = match known {
            Some(i) => playlist::from_library(&self.rot.tracks[i], tag),
            None => Entry {
                slot: Some(tag),
…
```

### [CTL-167] Fin d'émission

Quand le M3U est épuisé, annonce la fin une fois et continue avec la grille hors planning.

`app/src-tauri/src/controller/rotation.rs` ligne 334

```rust
fn fallback_next(&mut self, program: &str, pending: &[Entry]) -> Option<Entry> {
    if !self.rot.program_done {
        self.rot.program_done = true;
        if !self.rot.program.is_empty() {
            self.notice(
                "info",
                format!("Émission « {program} » terminée : retour à la grille par défaut."),
            );
        }
    }
    let id = default_clock(&self.rot.rotation)?.id.clone();
    self.rotation_next(&id, pending, true)
…
```

### [CTL-168] Limites du chat

Messages gardés en mémoire, délais entre deux !np et deux !sfx, étiquette et couleur des demandes acceptées.

`app/src-tauri/src/controller/chat.rs` ligne 18

```rust
const KEEP: usize = 300;
```

### [CTL-169] Demande de titre

Viewer, plateforme et source par laquelle répondre, recherche tapée, titre trouvé dans la bibliothèque (ou rien) et heure.

`app/src-tauri/src/controller/chat.rs` ligne 42

```rust
#[derive(Debug, Clone, Serialize)]
pub struct SongRequest {
    pub id: u64,
    pub user: String,
    pub login: String,
    pub platform: String,
    pub via: ChatSource,
    pub query: String,
    pub path: Option<PathBuf>,
    pub artist: String,
    pub title: String,
    pub at_ms: u64,
…
```

### [CTL-170] Vue du chat

Chaîne Twitch, connexion demandée, état de chaque source (Twitch direct, Social Stream Ninja) et demandes en attente.

`app/src-tauri/src/controller/chat.rs` ligne 67

```rust
#[derive(Debug, Clone, Default, Serialize)]
pub struct ChatView {
    pub channel: String,
    pub active: bool,
    pub twitch: SourceView,
    pub ssn: SourceView,
    pub requests: Vec<SongRequest>,
}
```

### [CTL-171] État du chat

Réglages, clients des deux sources, vue, derniers messages, plateformes vues par Social Stream Ninja, numéros de connexion pour ignorer les événements d'une connexion fermée, délais des commandes.

`app/src-tauri/src/controller/chat.rs` ligne 77

```rust
pub struct ChatState {
    pub settings: ChatSettings,
    pub twitch: Option<TwitchClient>,
    pub ssn: Option<SsnClient>,
    pub view: ChatView,
    pub history: VecDeque<ChatEvent>,
    seen: BTreeSet<String>,
    next_request: u64,
    generation: [u64; 2],
    last_np: Option<Instant>,
    last_sfx: Option<Instant>,
    #[cfg(test)]
…
```

### [CTL-172] Texte comparable

Minuscules sans accents ni ponctuation, pour comparer une demande aux titres de la bibliothèque.

`app/src-tauri/src/controller/chat.rs` ligne 128

```rust
fn fold(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ÿ' => 'y',
            c if c.is_alphanumeric() => c,
…
```

### [CTL-173] Recherche d'un titre

Chaque mot de la demande doit commencer un mot de « artiste titre » ; un titre ou un artiste exact donne des points ; seuls les morceaux comptent.

`app/src-tauri/src/controller/chat.rs` ligne 149

```rust
pub fn find_track(tracks: &[LibraryTrack], query: &str) -> Option<usize> {
    let wanted = fold(&query.to_lowercase());
    let words: Vec<&str> = wanted.split(' ').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return None;
    }
    let (artist_part, title_part) = match query.split_once(" - ") {
        Some((a, t)) => (fold(&a.to_lowercase()), fold(&t.to_lowercase())),
        None => (String::new(), wanted.clone()),
    };
    tracks
        .iter()
…
```

### [CTL-174] Application des réglages du chat

Garde les nouveaux réglages et reconnecte si la chaîne, le compte ou les sources actives ont changé.

`app/src-tauri/src/controller/chat.rs` ligne 194

```rust
pub(super) fn apply_chat(&mut self, settings: ChatSettings) {
    if settings == self.chat.settings {
        return;
    }
    let reconnect = self.chat.view.active
        && (settings.channel != self.chat.settings.channel
            || settings.bot_login != self.chat.settings.bot_login
            || settings.twitch_enabled != self.chat.settings.twitch_enabled
            || settings.ssn_enabled != self.chat.settings.ssn_enabled);
    self.chat.settings = settings;
    self.chat.sync_view();
    if reconnect {
…
```

### [CTL-175] Connexion au chat

Ferme les connexions précédentes et lance chaque source activée : Twitch direct (avec le jeton du trousseau si un compte est indiqué) et Social Stream Ninja (avec l'identifiant de session du trousseau).

`app/src-tauri/src/controller/chat.rs` ligne 213

```rust
pub(super) fn chat_connect(&mut self) {
    self.chat_stop_clients();
    let mut started = false;
    if self.chat.settings.twitch_enabled {
        let token = if self.chat.settings.bot_login.trim().is_empty() {
            String::new()
        } else {
            self.secrets.get(CHAT_KEY).unwrap_or_default()
        };
        let cfg = TwitchConfig::new(
            &self.chat.settings.channel,
            &self.chat.settings.bot_login,
…
```

### [CTL-176] Déconnexion du chat

Arrête les sources et publie l'état déconnecté.

`app/src-tauri/src/controller/chat.rs` ligne 300

```rust
pub(super) fn chat_disconnect(&mut self) {
    self.chat_stop_clients();
    self.chat.sync_view();
    self.emit_chat_state();
}
```

### [CTL-177] Réponse à un viewer

Répond par la source d'où vient le message, sur la plateforme du viewer ; si Twitch direct ne peut pas écrire, passe par Social Stream Ninja.

`app/src-tauri/src/controller/chat.rs` ligne 321

```rust
fn chat_reply(&mut self, via: ChatSource, platform: &str, text: &str) {
    let via =
        if via == ChatSource::Twitch && !self.twitch_writable() && self.chat.view.ssn.running {
            ChatSource::Ssn
        } else {
            via
        };
    if !self.source_ready(via) {
        return;
    }
    match via {
        ChatSource::Twitch => {
…
```

### [CTL-178] Événement de chat reçu

Met à jour l'état de la source, ignore les messages Twitch relayés par Social Stream Ninja quand Twitch direct est actif, tient l'historique, relaie l'événement à l'interface et traite les commandes.

`app/src-tauri/src/controller/chat.rs` ligne 394

```rust
pub(super) fn on_chat(&mut self, from: ChatSource, generation: u64, e: ChatEvent) {
    if generation != self.chat.generation[from.slot()] {
        return;
    }
    match &e {
        ChatEvent::Status {
            connected,
            writable,
            detail,
        } => {
            let v = self.chat.source_mut(from);
            v.connected = *connected;
…
```

### [CTL-179] Commandes des viewers

!np répond avec le titre à l'antenne (une fois toutes les 15 s), !request crée une demande, !sfx lance le pad du même nom (une fois toutes les 10 s), chacune selon les réglages.

`app/src-tauri/src/controller/chat.rs` ligne 447

```rust
fn chat_command(&mut self, m: &ChatMessage, from: ChatSource) {
    let Some(cmd) = parse_command(&m.text) else {
        return;
    };
    match cmd {
        ChatCommand::NowPlaying if self.chat.settings.cmd_np => {
            if self.chat.last_np.is_some_and(|t| t.elapsed() < NP_COOLDOWN) {
                return;
            }
            self.chat.last_np = Some(Instant::now());
            let song = self.now_playing();
            let song = if song.is_empty() {
…
```

### [CTL-180] Nouvelle demande

Applique la limite de demandes par viewer, cherche le titre, ajoute la demande à la file et répond au viewer.

`app/src-tauri/src/controller/chat.rs` ligne 499

```rust
fn chat_request(&mut self, m: &ChatMessage, from: ChatSource, query: &str) {
    let pending = self
        .chat
        .view
        .requests
        .iter()
        .filter(|r| r.login == m.login && r.path.is_some())
        .count() as u32;
    let limit = self.chat.settings.request_limit.max(1);
    if pending >= limit {
        self.chat_reply(
            from,
…
```

### [CTL-181] Demande acceptée

Ajoute le titre en tête de playlist, étiqueté « Demande » et exempté des règles de séparation, puis prévient le viewer.

`app/src-tauri/src/controller/chat.rs` ligne 551

```rust
pub(super) fn request_accept(&mut self, id: u64) {
    let Some(pos) = self.chat.view.requests.iter().position(|r| r.id == id) else {
        return;
    };
    let r = self.chat.view.requests.remove(pos);
    let Some(path) = r.path.clone() else {
        self.emit_chat_state();
        return;
    };
    if !path.is_file() {
        self.notice(
            "warn",
…
```

### [CTL-182] Demande refusée

Retire la demande de la file.

`app/src-tauri/src/controller/chat.rs` ligne 600

```rust
pub(super) fn request_reject(&mut self, id: u64) {
    self.chat.view.requests.retain(|r| r.id != id);
    self.emit_chat_state();
}
```

### [CTL-183] Annonce du titre

Diffuse « En cours : … » sur toutes les plateformes à chaque nouveau morceau si l'option est active.

`app/src-tauri/src/controller/chat.rs` ligne 606

```rust
pub(super) fn chat_announce(&mut self, song: &str) {
    if self.chat.settings.announce && self.chat.view.active {
        self.chat_broadcast(&format!("🎵 En cours : {song}"));
    }
}
```

### [CTL-184] Publication du chat

Envoie à l'interface l'état du chat et, au démarrage de l'interface, les derniers messages.

`app/src-tauri/src/controller/chat.rs` ligne 613

```rust
pub(super) fn emit_chat_state(&self) {
    self.ui.emit(
        EV_CHAT_STATE,
        serde_json::to_value(&self.chat.view).unwrap_or_default(),
    );
}
```

### [CTL-185] Source de chat

Twitch direct ou Social Stream Ninja ; chaque événement reçu indique sa source.

`app/src-tauri/src/controller/chat.rs` ligne 25

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatSource {
    Twitch,
    Ssn,
}
```

### [CTL-186] État d'une source

Activée, lancée, connectée, écriture possible et détail.

`app/src-tauri/src/controller/chat.rs` ligne 57

```rust
#[derive(Debug, Clone, Default, Serialize)]
pub struct SourceView {
    pub enabled: bool,
    pub running: bool,
    pub connected: bool,
    pub writable: bool,
    pub detail: String,
}
```

### [CTL-187] Message à tout le chat

Envoie un message sur toutes les plateformes, une seule fois chacune : Twitch par Twitch direct s'il peut écrire, les autres plateformes vues par Social Stream Ninja une par une, ou toutes d'un coup sans Twitch direct.

`app/src-tauri/src/controller/chat.rs` ligne 350

```rust
pub(super) fn chat_broadcast(&mut self, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let twitch_direct = self.twitch_writable();
    if twitch_direct && self.source_ready(ChatSource::Twitch) {
        #[cfg(test)]
        self.chat.sent.push(text.to_string());
        if let Some(c) = &self.chat.twitch {
            c.say(text);
        }
…
```

### [CTL-188] Volume des platines

Applique le volume de chaque platine en dB (de -60, coupé, à +6) quand il change, à la reprise des réglages comme pendant un glissement du curseur.

`app/src-tauri/src/controller/mod.rs` ligne 699

```rust
fn apply_deck_gains(&mut self, gains: [f32; 2]) {
    for (i, (db, deck)) in gains.into_iter().zip([Deck::A, Deck::B]).enumerate() {
        let db = db.clamp(DECK_GAIN_MIN_DB, DECK_GAIN_MAX_DB);
        if self.deck_gain_db[i] == db {
            continue;
        }
        self.deck_gain_db[i] = db;
        let gain = if db <= DECK_GAIN_MIN_DB {
            0.0
        } else {
            blast_core::dsp::db_to_gain(db)
        };
…
```

### [CTL-189] Plage du volume des platines

Volume minimal (-60 dB, platine coupée) et maximal (+6 dB) d'une platine.

`app/src-tauri/src/controller/mod.rs` ligne 56

```rust
const DECK_GAIN_MIN_DB: f32 = -60.0;
```

### [CTL-190] Libellé du format

Texte affiché sous la platine : codec · bits · kHz · kbps · mono/stéréo.

`app/src-tauri/src/controller/decks.rs` ligne 473

```rust
pub fn format_label(f: &AudioFormat) -> String {
    let mut parts = vec![f.codec.clone()];
    if let Some(b) = f.bits {
        parts.push(format!("{b} bits"));
    }
    let khz = f.sample_rate as f64 / 1000.0;
    parts.push(if khz.fract() == 0.0 {
        format!("{khz:.0} kHz")
    } else {
        format!("{khz:.1} kHz").replace('.', ",")
    });
    if let Some(k) = f.kbps {
…
```

### [CTL-191] Pitch d'une platine

Borne le pitch à ±16 %, l'arrondit au dixième et envoie la vitesse au mixeur s'il a changé.

`app/src-tauri/src/controller/mod.rs` ligne 729

```rust
fn set_pitch(&mut self, deck: Deck, percent: f32) {
    let p = if percent.is_finite() {
        (percent.clamp(-DECK_PITCH_MAX, DECK_PITCH_MAX) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let i = deck.index();
    if self.deck_pitch[i] == p {
        return;
    }
    let old = self.deck_rate(i);
    self.deck_pitch[i] = p;
…
```

### [CTL-192] Pitch maximal

Écart maximal de vitesse autorisé depuis l'interface (±16 %).

`app/src-tauri/src/controller/mod.rs` ligne 59

```rust
const DECK_PITCH_MAX: f32 = 16.0;
```

### [CTL-193] Sortie de pré-écoute à ouvrir

Sortie casque des réglages, ignorée si vide ou identique à la sortie principale.

`app/src-tauri/src/controller/mod.rs` ligne 109

```rust
fn cue_device(config: &AppConfig) -> Option<String> {
    config
        .audio
        .cue_device
        .clone()
        .filter(|c| !c.is_empty() && Some(c) != config.audio.device.as_ref())
}
```

### [CTL-194] État de la pré-écoute

Platines en CUE, sortie casque ouverte et erreur éventuelle.

`app/src-tauri/src/controller/views.rs` ligne 117

```rust
#[derive(Serialize, Clone)]
pub struct CueView {
    pub decks: [bool; 2],
    pub device: Option<String>,
    pub error: Option<String>,
}
```

### [CTL-195] Raison de ne pas mettre à jour

Diffusion en cours, micro ouvert ou platine en lecture ; aucune sinon.

`app/src-tauri/src/controller/mod.rs` ligne 716

```rust
pub(super) fn busy_reason(&self) -> Option<String> {
    if self.cast.caster.is_active() {
        Some("la diffusion est en cours".into())
    } else if self.mic.open {
        Some("le micro est ouvert".into())
    } else if self.decks.iter().any(|d| d.is_playing()) {
        Some("une platine est en lecture".into())
    } else {
        None
    }
}
```

### [CTL-196] Passer d'une liste à l'autre

Déplace un titre de la playlist vers la file À suivre (ou l'inverse) à la position voulue, puis relance l'auto-mix.

`app/src-tauri/src/controller/playlist_ops.rs` ligne 147

```rust
pub(super) fn transfer(&mut self, id: u64, to_queue: bool, index: Option<usize>) {
    let (from, to) = if to_queue {
        (&mut self.playlist, &mut self.upnext)
    } else {
        (&mut self.upnext, &mut self.playlist)
    };
    if let Some(e) = from.remove(id) {
        to.insert(vec![e], index);
        self.emit_playlist();
        self.fill_automix();
    }
}
```

### [CTL-197] Évènement de la file

Nom de l'évènement qui envoie la file À suivre à l'interface.

`app/src-tauri/src/controller/views.rs` ligne 14

```rust
pub const EV_UPNEXT: &str = "blast://upnext";
```

### [CTL-198] Pad relâché

Arrête un pad en mode maintenu.

`app/src-tauri/src/controller/pads.rs` ligne 102

```rust
pub(super) fn pad_release(&mut self, index: u16) {
    if self.pads.pads.get(&index).is_some_and(|p| p.mode == "hold") {
        self.send(Command::StopSfx(index));
    }
}
```

### [CTL-199] Étape de surveillance

Son présent, silence en cours (secondes), alarme à déclencher, son revenu.

`app/src-tauri/src/controller/antenna.rs` ligne 13

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SilenceStep {
    Sound,
    Silent(u64),
    Fire,
    Recovered,
}
```

### [CTL-200] Surveillance du silence

Mesure depuis quand le niveau reste sous le seuil ; déclenche une seule fois par silence et signale le retour du son.

`app/src-tauri/src/controller/antenna.rs` ligne 22

```rust
#[derive(Debug, Default)]
pub struct SilenceWatch {
    since: Option<Instant>,
    fired: bool,
}
```

### [CTL-201] Vue Antenne FM

État de l'alarme de silence et du codeur RDS, dernier RadioText, sortie émetteur ouverte ou son erreur.

`app/src-tauri/src/controller/antenna.rs` ligne 59

```rust
#[derive(Debug, Clone, Serialize, Default)]
pub struct AntennaView {
    pub silence: &'static str,
    pub silent_secs: u64,
    pub rds: &'static str,
    pub rds_detail: String,
    pub rds_text: String,
    pub transmitter: Option<String>,
    pub transmitter_error: Option<String>,
}
```

### [CTL-202] État Antenne FM

Réglages, surveillance, fil RDS en cours et secours à lancer après lecture du fichier.

`app/src-tauri/src/controller/antenna.rs` ligne 71

```rust
#[derive(Default)]
pub struct AntennaState {
    pub settings: AntennaSettings,
    watch: SilenceWatch,
    rds: Option<RdsSender>,
    rds_key: Option<(blast_cast::rds::RdsTarget, blast_cast::rds::RdsProtocol)>,
    pub rescue_after_scan: bool,
    pub view: AntennaView,
}
```

### [CTL-203] Appliquer Antenne FM

Relance le fil RDS seulement si la liaison ou le protocole change, remet la surveillance à zéro quand elle est coupée.

`app/src-tauri/src/controller/antenna.rs` ligne 97

```rust
pub(super) fn apply_antenna(&mut self, settings: AntennaSettings) {
    let key = settings.rds_target().map(|t| (t, settings.rds_protocol));
    if key != self.antenna.rds_key {
        self.antenna.rds = None;
        self.antenna.view.rds = "off";
        self.antenna.view.rds_detail.clear();
        if let Some((target, protocol)) = key.clone() {
            let tx = self.work_tx.clone();
            self.antenna.rds = Some(RdsSender::start(target, protocol, move |s| {
                let _ = tx.send(Work::Rds(s));
            }));
            self.antenna.view.rds = "connecting";
…
```

### [CTL-204] Mettre à jour le RDS

Construit le RadioText du titre à l'antenne (morceau seulement) et l'envoie s'il a changé.

`app/src-tauri/src/controller/antenna.rs` ligne 122

```rust
pub(super) fn update_rds(&mut self) {
    let Some(rds) = &self.antenna.rds else {
        return;
    };
    let s = &self.antenna.settings;
    let side = self.on_air_side();
    let m = &self.decks[side].meta;
    let blind = self.blind.output_text();
    let (artist, title) = if let Some(t) = blind.as_deref() {
        ("", t)
    } else if self.is_playing(side) && m.kind == blast_library::Kind::Morceau {
        (m.artist.as_str(), m.title.as_str())
…
```

### [CTL-205] État du codeur RDS

Reçoit l'état du fil RDS ; une erreur n'est notée au journal qu'à son premier passage.

`app/src-tauri/src/controller/antenna.rs` ligne 150

```rust
pub(super) fn on_rds_status(&mut self, s: RdsStatus) {
    let v = &mut self.antenna.view;
    match s {
        RdsStatus::Connecting => v.rds = "connecting",
        RdsStatus::Connected => {
            v.rds = "connected";
            v.rds_detail.clear();
        }
        RdsStatus::Sent(_) => {
            v.rds = "connected";
            v.rds_detail.clear();
        }
…
```

### [CTL-206] Contrôle du silence

À chaque mesure du mélange antenne : surveille si l'alarme est active (et la diffusion lancée si demandé), met à jour la pastille.

`app/src-tauri/src/controller/antenna.rs` ligne 174

```rust
pub(super) fn check_silence(&mut self) {
    let s = &self.antenna.settings;
    if !s.silence_enabled || (s.silence_only_on_air && !self.cast.casting) {
        if self.antenna.view.silence != "off" {
            self.antenna.watch.reset();
            self.antenna.view.silence = "off";
            self.antenna.view.silent_secs = 0;
            self.emit_antenna();
        }
        return;
    }
    let peak = self.peak[0].max(self.peak[1]);
…
```

### [CTL-207] Alarme de silence

Alerte, puis lance le titre suivant ou le secours ; si le secours est introuvable, titre suivant.

`app/src-tauri/src/controller/antenna.rs` ligne 224

```rust
fn silence_alarm(&mut self) {
    let secs = self.antenna.settings.silence_secs;
    let action = self.antenna.settings.silence_action.clone();
    let what = match action.as_str() {
        "next" => "titre suivant lancé",
        "file" => "secours lancé",
        _ => "intervention nécessaire",
    };
    self.notice(
        "error",
        format!("Silence à l'antenne depuis {secs} s : {what}."),
    );
…
```

### [CTL-208] Lancer le secours

Une fois le fichier ou la playlist de secours ajouté en tête de « À suivre », le passe à l'antenne.

`app/src-tauri/src/controller/antenna.rs` ligne 255

```rust
pub(super) fn rescue_if_pending(&mut self) {
    if std::mem::take(&mut self.antenna.rescue_after_scan) {
        let off_air = Deck::from_index(1 - self.on_air_side());
        self.fade_or_fetch(off_air);
    }
}
```

### [CTL-209] Envoyer la vue Antenne FM

Événement blast://antenna.

`app/src-tauri/src/controller/antenna.rs` ligne 263

```rust
pub(super) fn emit_antenna(&self) {
    let mut v = self.antenna.view.clone();
    if let Some(e) = self.engine.as_ref() {
        let (name, error) = e.air_output(super::AIR_TRANSMITTER);
        v.transmitter = name.map(String::from);
        v.transmitter_error = error.map(String::from);
    }
    self.emit(EV_ANTENNA, &v);
}
```

### [CTL-210] Sorties du son antenne

Émetteur et OBS / LENS, chacune sur une sortie distincte de la principale, du casque et de l'autre.

`app/src-tauri/src/controller/mod.rs` ligne 118

```rust
pub const AIR_TRANSMITTER: &str = "émetteur";
```

### [CTL-211] Vue d'une sortie antenne

Sortie ouverte ou erreur, pour les réglages.

`app/src-tauri/src/controller/views.rs` ligne 133

```rust
#[derive(Debug, Clone, Serialize, Default)]
pub struct AirOutView {
    pub device: Option<String>,
    pub error: Option<String>,
}
```

### [CTL-212] Démarrage du son vers LENS

Au démarrage, si l'envoi est activé, lance le serveur audio Aura sur le tube du son antenne.

`app/src-tauri/src/controller/mod.rs` ligne 188

```rust
let aura_audio = match engine.as_mut().and_then(|e| e.take_air_pipe(AIR_AURA)) {
    Some(ring) => blast_cast::aura_audio::AuraAudioServer::start(
        ring,
        blast_cast::aura_audio::AuraAudioConfig {
            network: config.aura_audio.network,
            port: config.aura_audio.port,
            password: aura_password,
            rate,
        },
    )
    .map(Some),
    None => Ok(None),
…
```

### [CTL-213] Vue du son vers LENS

Adresse d'écoute, LENS connecté et erreur, envoyées à l'interface avec l'état.

`app/src-tauri/src/controller/views.rs` ligne 125

```rust
#[derive(Debug, Clone, Default, Serialize)]
pub struct AuraAudioView {
    pub listening: Option<String>,
    pub client: Option<String>,
    pub error: Option<String>,
}
```


## VTR

Voice tracking et départ à l'heure pile (contrôleur)

### [VTR-01] Fenêtre de l'heure pile

Délai laissé au titre qui déborde sur la nouvelle heure avant le fondu forcé (30 s).

`app/src-tauri/src/controller/voicetrack.rs` ligne 20

```rust
const HOUR_WINDOW: Duration = Duration::from_secs(30);
```

### [VTR-02] Approche de l'heure

Durée avant une heure pile (20 min) pendant laquelle l'auto-mix préfère les titres qui tiennent dans le temps restant.

`app/src-tauri/src/controller/voicetrack.rs` ligne 22

```rust
const HOUR_FIT_WINDOW: f64 = 1200.0;
```

### [VTR-03] Voix minimale

En dessous d'une demi-seconde, l'enregistrement est jeté.

`app/src-tauri/src/controller/voicetrack.rs` ligne 24

```rust
const MIN_VOICE_SECS: f64 = 0.5;
```

### [VTR-04] Pad du jingle de l'heure

Numéro de voix du jingle de l'heure pile, juste après celui des voix enregistrées.

`app/src-tauri/src/controller/voicetrack.rs` ligne 26

```rust
const HOUR_PAD: u16 = VOICE_BASE + 1;
```

### [VTR-05] Reconnaissance d'une voix

Un fichier est une voix s'il est rangé dans un dossier nommé VOIX (casse ignorée).

`app/src-tauri/src/controller/voicetrack.rs` ligne 29

```rust
pub fn is_voice(path: &Path) -> bool {
    path.parent()
        .and_then(|p| p.file_name())
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("VOIX"))
}
```

### [VTR-06] Enregistrement en cours

Drapeaux d'arrêt et de conservation partagés avec le fil d'écriture, heure de départ pour le compteur affiché.

`app/src-tauri/src/controller/voicetrack.rs` ligne 36

```rust
pub struct Recording {
    stop: Arc<AtomicBool>,
    keep: Arc<AtomicBool>,
    pub started: Instant,
}
```

### [VTR-07] Voix à l'antenne

Heure de départ et durée de la voix qui joue, et si le titre suivant est déjà lancé.

`app/src-tauri/src/controller/voicetrack.rs` ligne 43

```rust
pub struct ActiveVoice {
    started: Instant,
    secs: f64,
    next_started: bool,
}
```

### [VTR-08] État de l'heure pile

Heure courante vue par le contrôleur, échéance du fondu forcé, platine à l'antenne au changement d'heure, jingle décodé et jingle à jouer.

`app/src-tauri/src/controller/voicetrack.rs` ligne 50

```rust
#[derive(Default)]
pub struct HourState {
    key: Option<(u32, u32)>,
    deadline: Option<Instant>,
    air_at_cut: usize,
    jingle: Option<(String, Arc<Track>)>,
    jingle_wanted: Option<String>,
}
```

### [VTR-09] État du voice tracking

Réglages, dossier par défaut, enregistrement, voix décodée prête, voix à l'antenne, auto-mix retenu et heure pile.

`app/src-tauri/src/controller/voicetrack.rs` ligne 60

```rust
pub struct VoiceTrackState {
    pub settings: VoiceTrackSettings,
    pub default_dir: PathBuf,
    pub recording: Option<Recording>,
    armed: Option<(u64, Arc<Track>)>,
    decoding: Option<u64>,
    active: Option<ActiveVoice>,
    pub(super) held: bool,
    hour: HourState,
}
```

### [VTR-10] Écriture WAV

Écrit un WAV mono 16 bits au fil de l'eau et corrige les tailles de l'en-tête à la fin.

`app/src-tauri/src/controller/voicetrack.rs` ligne 99

```rust
struct Wav {
    out: BufWriter<File>,
    frames: u32,
}
```

### [VTR-11] Fil d'enregistrement

Vide l'anneau du micro toutes les 20 ms dans le fichier, attend la fin des derniers échantillons après l'arrêt, puis prévient le contrôleur.

`app/src-tauri/src/controller/voicetrack.rs` ligne 141

```rust
fn record(
    ring: Arc<Mutex<blast_core::rtrb::Consumer<f32>>>,
    path: PathBuf,
    rate: u32,
    stop: Arc<AtomicBool>,
    keep: Arc<AtomicBool>,
    tx: Sender<Work>,
) {
    let result = (|| -> Result<f64, String> {
        let mut rx = ring.lock().map_err(|_| "micro indisponible".to_string())?;
        let mut wav = Wav::create(&path, rate).map_err(|e| e.to_string())?;
        let drain =
…
```

### [VTR-12] Application des réglages

Prend en compte les nouveaux réglages du voice tracking.

`app/src-tauri/src/controller/voicetrack.rs` ligne 181

```rust
pub(super) fn apply_voicetrack(&mut self, settings: VoiceTrackSettings) {
    self.vt.settings = settings;
}
```

### [VTR-13] Début d'enregistrement

Crée le dossier des voix, lance le fil d'écriture puis demande au mixeur de copier le micro ; prévient s'il n'y a pas de micro.

`app/src-tauri/src/controller/voicetrack.rs` ligne 186

```rust
pub(super) fn voice_record_start(&mut self) {
    if self.vt.recording.is_some() {
        return;
    }
    let Some(ring) = self.engine.as_ref().and_then(|e| e.mic_recorder()) else {
        self.notice(
            "warn",
            "Aucun micro disponible : vérifie Réglages → Audio, puis redémarre BLAST.",
        );
        return;
    };
    let dir = self.vt.dir();
…
```

### [VTR-14] Fin d'enregistrement

Arrête la copie du micro, puis signale au fil s'il faut garder ou jeter le fichier.

`app/src-tauri/src/controller/voicetrack.rs` ligne 231

```rust
pub(super) fn voice_record_stop(&mut self, keep: bool) {
    let Some(rec) = self.vt.recording.take() else {
        return;
    };
    self.send(Command::SetMicRecord(false));
    rec.keep.store(keep, Ordering::Release);
    rec.stop.store(true, Ordering::Release);
    self.emit_state();
}
```

### [VTR-15] Voix enregistrée

Place la voix en tête de la file À suivre (type jingle, titre « Voix HH:MM »), ou supprime le fichier s'il est annulé, trop court ou raté.

`app/src-tauri/src/controller/voicetrack.rs` ligne 242

```rust
pub(super) fn on_voice_recorded(
    &mut self,
    path: PathBuf,
    keep: bool,
    result: Result<f64, String>,
) {
    match result {
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            self.notice("error", format!("Enregistrement de la voix raté : {e}"));
        }
        Ok(secs) if !keep || secs < MIN_VOICE_SECS => {
…
```

### [VTR-16] Voix décodée

Garde la voix décodée prête à partir ; si elle est illisible, la retire de la file.

`app/src-tauri/src/controller/voicetrack.rs` ligne 277

```rust
pub(super) fn on_voice_decoded(&mut self, id: u64, result: Result<Track, String>) {
    if self.vt.decoding == Some(id) {
        self.vt.decoding = None;
    }
    match result {
        Ok(t) => self.vt.armed = Some((id, Arc::new(t))),
        Err(e) => {
            self.upnext.remove(id);
            self.notice("error", format!("Voix illisible, retirée : {e}"));
            self.emit_playlist();
        }
    }
…
```

### [VTR-17] Fin audible restante

Secondes restantes avant la fin audible du titre à l'antenne, ou rien si aucun titre ne joue.

`app/src-tauri/src/controller/voicetrack.rs` ligne 292

```rust
fn air_remaining(&self) -> Option<f64> {
    let d = &self.decks[self.on_air_side()];
    if !d.is_playing() {
        return None;
    }
    let end = d
        .meta
        .track
        .as_ref()
        .filter(|(_, t)| t.frames() > 0)
        .map_or(1.0, |(_, t)| t.audible_end() as f64 / t.frames() as f64);
    let left = d.status.frames as f64 * end - d.status.position as f64;
…
```

### [VTR-18] Pilotage des voix

À chaque tick : retient l'auto-mix tant qu'une voix attend ou joue, décode la voix en tête de file, la lance quand la fin audible du titre approche, puis lance le titre suivant avant la fin de la voix.

`app/src-tauri/src/controller/voicetrack.rs` ligne 323

```rust
pub(super) fn voice_tick(&mut self) {
    let head = self
        .upnext
        .entries()
        .first()
        .filter(|e| e.error.is_none() && is_voice(&e.path))
        .map(|e| (e.id, e.path.clone()));
    if let Some(a) = self.vt.active.as_mut() {
        let el = a.started.elapsed().as_secs_f64();
        let start_next =
            !a.next_started && el >= (a.secs - self.vt.settings.next_s as f64).max(0.0);
        if start_next {
…
```

### [VTR-19] Titre après la voix

Fondu vers l'autre platine si le titre précédent joue encore, sinon départ direct.

`app/src-tauri/src/controller/voicetrack.rs` ligne 390

```rust
fn start_after_voice(&mut self) {
    let other = Deck::from_index(1 - self.on_air_side());
    if self.is_playing(self.on_air_side()) {
        self.fade_or_fetch(other);
    } else {
        self.play_now(other);
    }
}
```

### [VTR-20] Départ direct

Met à l'antenne la platine prête, ou y charge le titre suivant en lecture, ou attend la fin de son chargement.

`app/src-tauri/src/controller/voicetrack.rs` ligne 400

```rust
fn play_now(&mut self, deck: Deck) {
    let side = &self.decks[deck.index()];
    if side.is_ready() && !side.is_playing() {
        if side.meta.finished {
            self.decks[deck.index()].meta.finished = false;
            self.send(Command::Stop(deck.id()));
        }
        self.crossfader = deck.id().crossfader_side();
        self.send(Command::SetCrossfader(self.crossfader));
        self.send(Command::Play(deck.id()));
    } else if side.meta.loading.is_none() {
        if let Some(e) = self.take_next_auto() {
…
```

### [VTR-21] Surveillance de l'heure pile

Au changement d'heure, déclenche le départ de la nouvelle grille si elle démarre à l'heure pile ; joue le jingle quand le titre suivant part, ou force le fondu après 30 s.

`app/src-tauri/src/controller/voicetrack.rs` ligne 421

```rust
pub(super) fn hour_tick(&mut self) {
    let now = Local::now();
    let key = (now.weekday().num_days_from_monday(), now.hour());
    if self.vt.hour.key != Some(key) {
        let first = self.vt.hour.key.is_none();
        self.vt.hour.key = Some(key);
        let jingle = scheduled(&self.rot.rotation, key.0 as usize, key.1 as usize)
            .and_then(|s| s.on_hour().map(String::from));
        if let (false, true, Some(j)) = (first, self.automix, jingle) {
            self.start_hour_cut(j);
        }
    }
…
```

### [VTR-22] Départ de la nouvelle heure

Retire de la file les titres tirés par la grille précédente, éjecte la platine en attente si elle venait de la grille, décode le jingle et remplit la file avec la nouvelle grille.

`app/src-tauri/src/controller/voicetrack.rs` ligne 453

```rust
fn start_hour_cut(&mut self, jingle: String) {
    let stale: Vec<u64> = self
        .upnext
        .entries()
        .iter()
        .filter(|e| e.slot.is_some() && !is_voice(&e.path))
        .map(|e| e.id)
        .collect();
    for id in stale {
        self.upnext.remove(id);
    }
    let air = self.on_air_side();
…
```

### [VTR-23] Jingle de l'heure décodé

Garde le jingle décodé en mémoire pour les heures suivantes, ou prévient s'il est illisible.

`app/src-tauri/src/controller/voicetrack.rs` ligne 492

```rust
pub(super) fn on_hour_jingle_decoded(&mut self, path: String, result: Result<Track, String>) {
    match result {
        Ok(t) => self.vt.hour.jingle = Some((path, Arc::new(t))),
        Err(e) => self.notice(
            "warn",
            format!("Jingle de l'heure pile illisible ({path}) : {e}"),
        ),
    }
}
```

### [VTR-24] Jingle de l'heure

Joue le jingle de l'heure pile par-dessus la musique baissée, s'il est décodé.

`app/src-tauri/src/controller/voicetrack.rs` ligne 503

```rust
fn play_hour_jingle(&mut self) {
    let Some(wanted) = self.vt.hour.jingle_wanted.take() else {
        return;
    };
    if let Some((p, t)) = &self.vt.hour.jingle {
        if *p == wanted {
            let track = t.clone();
            self.send(Command::PlaySfx {
                pad: HOUR_PAD,
                track,
                looped: false,
            });
…
```

### [VTR-25] Temps avant l'heure pile

Dans les 20 min avant une heure pile, temps encore libre une fois joués le titre en cours, la platine en attente et la file, plus la fenêtre de 30 s.

`app/src-tauri/src/controller/voicetrack.rs` ligne 520

```rust
pub(super) fn hour_budget(&self, pending: &[Entry]) -> Option<f64> {
    let now = Local::now();
    let next = now + chrono::Duration::hours(1);
    let wd = next.weekday().num_days_from_monday() as usize;
    scheduled(&self.rot.rotation, wd, next.hour() as usize)?.on_hour()?;
    let to_hour = 3600.0 - (now.minute() * 60 + now.second()) as f64;
    if to_hour > HOUR_FIT_WINDOW {
        return None;
    }
    let rate = self.sample_rate as f64;
    let idle = &self.decks[1 - self.on_air_side()];
    let idle_secs = if idle.is_cued() && !idle.is_playing() {
…
```


## AUA

Canal audio Aura : envoi du son antenne de BLAST vers LENS

### [AUA-01] Signatures du protocole

Quatre octets d'en-tête du serveur (BLAU) et du client (BLAC), et version du protocole audio Aura.

`crates/blast-cast/src/aura_audio.rs` ligne 10

```rust
pub const MAGIC_SERVER: &[u8; 4] = b"BLAU";
```

### [AUA-02] Formats d'échantillons

Flottant 32 bits (sur ce PC, sans perte) ou entier 16 bits (en réseau, deux fois moins de débit).

`crates/blast-cast/src/aura_audio.rs` ligne 14

```rust
pub const FORMAT_F32: u8 = 1;
```

### [AUA-03] Types de trames

Trame audio (échantillons stéréo entrelacés) ou trame titre (texte UTF-8 du morceau en cours).

`crates/blast-cast/src/aura_audio.rs` ligne 17

```rust
pub const FRAME_AUDIO: u8 = 1;
```

### [AUA-04] Port par défaut

Port TCP 4460, à côté de ceux d'OBS (4455) et de LENS (4456).

`crates/blast-cast/src/aura_audio.rs` ligne 20

```rust
pub const DEFAULT_PORT: u16 = 4460;
```

### [AUA-05] Délais et limites

Trois secondes pour la poignée de main, une demi-seconde par écriture, retard ramené à 40 ms au-delà de 200 ms, titre limité à 512 octets.

`crates/blast-cast/src/aura_audio.rs` ligne 22

```rust
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(3);
```

### [AUA-06] Réglages du serveur

Mode réseau ou local, port, mot de passe Aura et fréquence du moteur.

`crates/blast-cast/src/aura_audio.rs` ligne 29

```rust
#[derive(Debug, Clone)]
pub struct AuraAudioConfig {
    pub network: bool,
    pub port: u16,
    pub password: Option<String>,
    pub rate: u32,
}
```

### [AUA-07] État du serveur

Adresse d'écoute, client connecté et dernière erreur, pour l'affichage.

`crates/blast-cast/src/aura_audio.rs` ligne 38

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuraAudioStatus {
    pub listening: Option<String>,
    pub client: Option<String>,
    pub error: Option<String>,
}
```

### [AUA-08] Preuve du mot de passe

SHA-256 du défi suivi du mot de passe : le mot de passe ne circule jamais.

`crates/blast-cast/src/aura_audio.rs` ligne 46

```rust
pub fn digest(nonce: &[u8], password: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(nonce);
    h.update(password.as_bytes());
    h.finalize().into()
}
```

### [AUA-09] Défi

Seize octets tirés de l'heure, du processus et d'une adresse mémoire, différents à chaque connexion.

`crates/blast-cast/src/aura_audio.rs` ligne 54

```rust
fn nonce() -> [u8; 16] {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut h = Sha256::new();
    h.update(t.to_le_bytes());
    h.update(std::process::id().to_le_bytes());
    let addr = &h as *const _ as usize;
    h.update(addr.to_le_bytes());
    let full: [u8; 32] = h.finalize().into();
    let mut out = [0u8; 16];
    out.copy_from_slice(&full[..16]);
…
```

### [AUA-10] Trame audio

Type, longueur puis échantillons au format choisi, en petit-boutiste.

`crates/blast-cast/src/aura_audio.rs` ligne 70

```rust
pub fn encode_audio(samples: &[f32], format: u8, out: &mut Vec<u8>) {
    let per = if format == FORMAT_S16 { 2 } else { 4 };
    out.clear();
    out.push(FRAME_AUDIO);
    out.extend_from_slice(&((samples.len() * per) as u32).to_le_bytes());
    for s in samples {
        if format == FORMAT_S16 {
            let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            out.extend_from_slice(&v.to_le_bytes());
        } else {
            out.extend_from_slice(&s.to_le_bytes());
        }
…
```

### [AUA-11] Trame titre

Type, longueur puis le titre en UTF-8, coupé proprement à 512 octets.

`crates/blast-cast/src/aura_audio.rs` ligne 86

```rust
pub fn encode_title(title: &str, out: &mut Vec<u8>) {
    let mut end = title.len().min(MAX_TITLE);
    while !title.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = &title.as_bytes()[..end];
    out.clear();
    out.push(FRAME_TITLE);
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}
```

### [AUA-12] Serveur audio Aura

Fil d'envoi, titre en cours avec son compteur de changements, et état partagé.

`crates/blast-cast/src/aura_audio.rs` ligne 99

```rust
pub struct AuraAudioServer {
    stop: Arc<AtomicBool>,
    title: Arc<Mutex<String>>,
    title_gen: Arc<AtomicU64>,
    status: Arc<Mutex<AuraAudioStatus>>,
    thread: Option<JoinHandle<()>>,
}
```

### [AUA-13] Démarrage du serveur

Écoute sur 127.0.0.1 (ce PC) ou sur toutes les interfaces (réseau, mot de passe obligatoire), puis lance le fil d'envoi.

`crates/blast-cast/src/aura_audio.rs` ligne 109

```rust
pub fn start(ring: rtrb::Consumer<f32>, cfg: AuraAudioConfig) -> Result<Self, String> {
    let password = cfg.password.clone().filter(|p| !p.is_empty());
    if cfg.network && password.is_none() {
        return Err("en réseau, un mot de passe Aura est obligatoire (Réglages → Aura)".into());
    }
    let ip = if cfg.network {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let listener = TcpListener::bind(SocketAddr::from((ip, cfg.port)))
        .map_err(|e| format!("port {} indisponible : {e}", cfg.port))?;
…
```

### [AUA-14] Poignée de main

Envoie signature, format, canaux, fréquence et défi ; vérifie la signature du client et la preuve du mot de passe ; répond 0 (accepté) ou 1 (refusé).

`crates/blast-cast/src/aura_audio.rs` ligne 205

```rust
fn handshake(&self, s: &mut TcpStream) -> Result<(), String> {
    s.set_nonblocking(false).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(HANDSHAKE_TIMEOUT))
        .map_err(|e| e.to_string())?;
    s.set_write_timeout(Some(WRITE_TIMEOUT))
        .map_err(|e| e.to_string())?;
    s.set_nodelay(true).map_err(|e| e.to_string())?;
    let n = nonce();
    let mut hello = Vec::with_capacity(28);
    hello.extend_from_slice(MAGIC_SERVER);
    hello.push(VERSION);
    hello.push(self.format);
…
```

### [AUA-15] Fil d'envoi

Accepte un client à la fois (le plus récent remplace l'ancien), envoie le titre à chaque changement et le son au fil de l'eau ; sans client, le son est jeté.

`crates/blast-cast/src/aura_audio.rs` ligne 243

```rust
fn run(mut self) {
    let mut client: Option<(TcpStream, String)> = None;
    let mut frame = Vec::with_capacity(16 * 1024);
    let mut sent_gen = u64::MAX;
    let max = self.rate as usize * 2 * MAX_BACKLOG_MS / 1000;
    let keep = self.rate as usize * 2 * KEEP_BACKLOG_MS / 1000;
    let mut last_accept = Instant::now() - Duration::from_secs(1);
    while !self.stop.load(Ordering::Relaxed) {
        if last_accept.elapsed() >= Duration::from_millis(100) {
            last_accept = Instant::now();
            match self.listener.accept() {
                Ok((mut s, peer)) => match self.handshake(&mut s) {
…
```

### [AUA-16] Client audio Aura

Côté réception (LENS, tests) : connexion établie avec le format, la fréquence et le nombre de canaux annoncés.

`crates/blast-cast/src/aura_audio.rs` ligne 310

```rust
pub struct AuraAudioClient {
    stream: TcpStream,
    pub format: u8,
    pub rate: u32,
    pub channels: u8,
}
```

### [AUA-17] Trame reçue

Échantillons en flottant ou titre, une fois la trame décodée.

`crates/blast-cast/src/aura_audio.rs` ligne 318

```rust
#[derive(Debug, PartialEq)]
pub enum AuraFrame {
    Audio(Vec<f32>),
    Title(String),
}
```

### [AUA-18] Connexion du client

Se connecte, lit l'accueil, répond avec la preuve du mot de passe et attend l'accord du serveur.

`crates/blast-cast/src/aura_audio.rs` ligne 326

```rust
pub fn connect(addr: &str, password: &str, timeout: Duration) -> Result<Self, String> {
    let sock: SocketAddr = std::net::ToSocketAddrs::to_socket_addrs(addr)
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("adresse introuvable")?;
    let mut stream = TcpStream::connect_timeout(&sock, timeout).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    let mut hello = [0u8; 28];
    stream.read_exact(&mut hello).map_err(|e| e.to_string())?;
    if &hello[..4] != MAGIC_SERVER || hello[4] != VERSION {
…
```

### [AUA-19] Lecture d'une trame

Lit une trame, refuse celles de plus de 4 Mo, convertit le son en flottant et retire les caractères de contrôle du titre.

`crates/blast-cast/src/aura_audio.rs` ligne 360

```rust
pub fn read_frame(&mut self) -> Result<AuraFrame, String> {
    let mut head = [0u8; 5];
    self.stream
        .read_exact(&mut head)
        .map_err(|e| e.to_string())?;
    let len = u32::from_le_bytes([head[1], head[2], head[3], head[4]]) as usize;
    if len > 4 * 1024 * 1024 {
        return Err("trame trop longue".into());
    }
    let mut body = vec![0u8; len];
    self.stream
        .read_exact(&mut body)
…
```


## BLT

Blind test : extraits masqués à l'antenne, puis réponse (contrôleur)

### [BLT-01] Pad du jingle d'attente

Numéro de voix du jingle joué en boucle entre la fin de l'extrait et la réponse ; il baisse la musique comme les autres pads de voix.

`app/src-tauri/src/controller/blindtest.rs` ligne 19

```rust
const JINGLE_PAD: u16 = VOICE_BASE + 10;
```

### [BLT-02] Fondu de fin d'extrait

Un fondu d'une seconde et demie termine chaque extrait.

`app/src-tauri/src/controller/blindtest.rs` ligne 21

```rust
const FADE_SECS: f64 = 1.5;
```

### [BLT-03] Taille de la liste

Deux cents extraits au plus dans la liste du blind test.

`app/src-tauri/src/controller/blindtest.rs` ligne 23

```rust
const MAX_ITEMS: usize = 200;
```

### [BLT-04] Extrait

Fichier, titre, artiste, durée et point de départ (vide = au hasard) d'un extrait ; la réponse est « Artiste - Titre ».

`app/src-tauri/src/controller/blindtest.rs` ligne 26

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlindItem {
    pub id: u64,
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
    pub start: Option<f64>,
    #[serde(default)]
    pub guess: Deviner,
}
```

### [BLT-05] Phases d'une manche

Chargement, extrait (jusqu'à une heure de fin), attente de la réponse, réponse donnée (avec l'heure de l'extrait suivant si l'enchaînement est automatique).

`app/src-tauri/src/controller/blindtest.rs` ligne 48

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Loading,
    Extract { ends: Instant },
    Waiting { reveal_at: Instant },
    Revealed { next_at: Option<Instant> },
}
```

### [BLT-06] Blind test en cours

Rang de l'extrait, phase, platine utilisée, chargement attendu et état de l'auto-mix au lancement, rétabli à l'arrêt.

`app/src-tauri/src/controller/blindtest.rs` ligne 57

```rust
struct Run {
    idx: usize,
    phase: Phase,
    deck: Deck,
    job: Option<u64>,
    automix_was: bool,
}
```

### [BLT-07] Commandes du blind test

Ajout, retrait, déplacement, départ d'un extrait, vidage, et les quatre commandes de jeu : lancer, révéler, extrait suivant, arrêter.

`app/src-tauri/src/controller/blindtest.rs` ligne 66

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "do")]
pub enum BlindCommand {
    Add { paths: Vec<PathBuf> },
    Remove { id: u64 },
    Move { id: u64, to: usize },
    SetStart { id: u64, start: Option<f64> },
    SetGuess { id: u64, guess: Deviner },
    Clear,
    Start,
    Reveal,
    Next,
…
```

### [BLT-08] Vue du blind test

Liste, manche en cours, phase, durée de l'extrait, temps écoulé et temps restant avant la réponse ou l'extrait suivant.

`app/src-tauri/src/controller/blindtest.rs` ligne 82

```rust
#[derive(Debug, Clone, Serialize)]
pub struct BlindView<'a> {
    pub items: &'a [BlindItem],
    pub running: bool,
    pub idx: Option<usize>,
    pub phase: &'static str,
    pub extract_s: u32,
    pub elapsed: f64,
    pub reveal_in: Option<f64>,
    pub next_in: Option<f64>,
    pub warnings: &'a [Option<String>],
    pub eva_on: bool,
…
```

### [BLT-09] État du blind test

Réglages, liste, partie en cours, jingle d'attente décodé, fichier de sauvegarde de la liste et rythme d'envoi de la vue.

`app/src-tauri/src/controller/blindtest.rs` ligne 112

```rust
pub struct BlindState {
    pub settings: BlindTestSettings,
    pub items: Vec<BlindItem>,
    next_id: u64,
    run: Option<Run>,
    jingle: Option<(String, Arc<Track>)>,
    file: Option<PathBuf>,
    started: Option<Instant>,
    last_emit: Option<Instant>,
    pub eva: EvaSettings,
    pub(super) eva_tx: Option<Sender<EvaJob>>,
    eva_status: Option<EvaStatus>,
…
```

### [BLT-10] Texte des sorties

Pendant une partie, texte envoyé à toutes les sorties (Icecast, titre dans le flux, OBS, LENS, RDS, chat) : le masque, puis la réponse une fois révélée.

`app/src-tauri/src/controller/blindtest.rs` ligne 150

```rust
pub fn output_text(&self) -> Option<String> {
    let run = self.run.as_ref()?;
    Some(match run.phase {
        Phase::Revealed { .. } => self.items.get(run.idx).map(BlindItem::answer)?,
        _ => match self.items.get(run.idx).map(|i| i.guess) {
            Some(Deviner::Titre) => self.settings.mask_title.clone(),
            _ => self.settings.mask.clone(),
        },
    })
}
```

### [BLT-11] Point de départ

Départ choisi, ou au hasard entre 15 % et 65 % du morceau ; l'extrait tient toujours avant la fin du titre.

`app/src-tauri/src/controller/blindtest.rs` ligne 179

```rust
pub fn start_frame(item: &BlindItem, extract: f64, rate: u32, seed: u64) -> usize {
    let total = item.duration.unwrap_or(0.0);
    let secs = match item.start {
        Some(s) => s.max(0.0),
        None if total > extract * 2.0 => {
            let lo = total * 0.15;
            let hi = (total * 0.65).min(total - extract - 5.0).max(lo);
            lo + (hi - lo) * ((seed % 1000) as f64 / 1000.0)
        }
        None => 0.0,
    };
    let secs = if total > 0.0 {
…
```

### [BLT-12] Reprise de la liste

Relit la liste du blind test (blindtest.json, à côté de la playlist) au démarrage.

`app/src-tauri/src/controller/blindtest.rs` ligne 206

```rust
pub(super) fn restore_blind(&mut self, path: PathBuf) {
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(items) = serde_json::from_str::<Vec<BlindItem>>(&text) {
            self.blind.next_id = items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
            self.blind.items = items.into_iter().take(MAX_ITEMS).collect();
        }
    }
    self.blind.file = Some(path);
    self.blind_refresh_warnings();
}
```

### [BLT-13] Envoi de la vue

Envoie la vue du blind test à l'interface, avec les temps restants.

`app/src-tauri/src/controller/blindtest.rs` ligne 223

```rust
pub(super) fn emit_blind(&self) {
    let b = &self.blind;
    let now = Instant::now();
    let left = |t: Instant| t.saturating_duration_since(now).as_secs_f64();
    let (phase, reveal_in, next_in) = match b.run.as_ref().map(|r| r.phase) {
        None => ("arret", None, None),
        Some(Phase::Loading) => ("chargement", None, None),
        Some(Phase::Extract { .. }) => ("extrait", None, None),
        Some(Phase::Waiting { reveal_at }) => ("attente", Some(left(reveal_at)), None),
        Some(Phase::Revealed { next_at }) => ("reponse", None, next_at.map(left)),
    };
    let elapsed = match (b.run.as_ref().map(|r| r.phase), b.started) {
…
```

### [BLT-14] Traitement des commandes

Ajoute des fichiers ou des dossiers, retire, déplace, règle le départ, vide la liste (pas pendant une partie), puis renvoie la vue.

`app/src-tauri/src/controller/blindtest.rs` ligne 257

```rust
pub(super) fn blind_command(&mut self, cmd: BlindCommand) {
    match cmd {
        BlindCommand::Add { paths } => {
            let mut files = Vec::new();
            for p in paths {
                collect_audio(&p, &mut files, 0);
            }
            for p in files {
                if self.blind.items.len() >= MAX_ITEMS {
                    self.notice("warn", format!("Blind test limité à {MAX_ITEMS} extraits."));
                    break;
                }
…
```

### [BLT-15] Lancement

Suspend l'auto-mix, prépare le jingle d'attente et charge le premier extrait sur la platine libre.

`app/src-tauri/src/controller/blindtest.rs` ligne 344

```rust
fn blind_start(&mut self) {
    if self.blind.active() {
        return;
    }
    self.blind_refresh_warnings();
    let flagged: Vec<u64> = self
        .blind
        .items
        .iter()
        .zip(&self.blind.warnings)
        .filter(|(_, w)| w.is_some())
        .map(|(i, _)| i.id)
…
```

### [BLT-16] Jingle d'attente

Décode le jingle d'attente une fois, en arrière-plan, et le garde pour les manches suivantes.

`app/src-tauri/src/controller/blindtest.rs` ligne 397

```rust
fn blind_prepare_jingle(&mut self) {
    let path = self.blind.settings.wait_jingle.trim().to_string();
    let cached = self.blind.jingle.as_ref().is_some_and(|(p, _)| *p == path);
    if path.is_empty() || cached {
        return;
    }
    let tx = self.work_tx.clone();
    let rate = self.sample_rate;
    std::thread::spawn(move || {
        let result = decode_file(Path::new(&path), rate).map_err(|e| e.to_string());
        let _ = tx.send(Work::BlindJingle { path, result });
    });
…
```

### [BLT-17] Chargement d'un extrait

Charge l'extrait sur sa platine sans le jouer ; les sorties passent au masque.

`app/src-tauri/src/controller/blindtest.rs` ligne 419

```rust
fn blind_load(&mut self) {
    let Some(run) = self.blind.run.as_ref() else {
        return;
    };
    let Some(item) = self.blind.items.get(run.idx).cloned() else {
        self.blind_stop();
        return;
    };
    let deck = run.deck;
    let mut entry = make_entry(&item.path, &self.categories);
    entry.title = item.title.clone();
    entry.artist = item.artist.clone();
…
```

### [BLT-18] Départ d'un extrait

Une fois l'extrait chargé, se place au point de départ, puis enchaîne en fondu ou démarre directement.

`app/src-tauri/src/controller/blindtest.rs` ligne 441

```rust
pub(super) fn blind_on_decoded(&mut self, deck: Deck, job: u64) -> bool {
    let Some(run) = self.blind.run.as_ref() else {
        return false;
    };
    if run.deck != deck || run.job != Some(job) {
        return false;
    }
    let Some(item) = self.blind.items.get(run.idx) else {
        return false;
    };
    let extract = self.blind.settings.extract_s as f64;
    let frame = start_frame(item, extract, self.sample_rate, seed());
…
```

### [BLT-19] Déroulement d'une manche

Fin de l'extrait en fondu puis jingle d'attente, réponse au bout du délai, extrait suivant si l'enchaînement est automatique ; vue renvoyée deux fois par seconde.

`app/src-tauri/src/controller/blindtest.rs` ligne 484

```rust
pub(super) fn blind_tick(&mut self) {
    let Some(run) = self.blind.run.as_ref() else {
        return;
    };
    let now = Instant::now();
    let deck = run.deck;
    if self
        .blind
        .last_emit
        .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(500))
    {
        self.blind.last_emit = Some(now);
…
```

### [BLT-20] Révéler maintenant

Arrête l'extrait ou l'attente et envoie tout de suite la réponse aux sorties.

`app/src-tauri/src/controller/blindtest.rs` ligne 545

```rust
fn blind_reveal(&mut self) {
    let Some(run) = self.blind.run.as_ref() else {
        return;
    };
    match run.phase {
        Phase::Extract { .. } => {
            let deck = run.deck;
            self.eva_send(EvaMessage::Reveler, None);
            self.blind_fade_out(deck);
            self.blind_set_revealed();
        }
        Phase::Waiting { .. } => {
…
```

### [BLT-21] Extrait suivant

Coupe le jingle, termine l'extrait en cours en fondu et charge le suivant sur l'autre platine ; à la fin de la liste, arrête la partie.

`app/src-tauri/src/controller/blindtest.rs` ligne 566

```rust
fn blind_next(&mut self) {
    let Some(run) = self.blind.run.as_ref() else {
        return;
    };
    let (idx, deck) = (run.idx + 1, run.deck);
    if idx >= self.blind.items.len() {
        self.blind_stop();
        return;
    }
    self.send(Command::StopSfx(JINGLE_PAD));
    if self.is_playing(deck.index()) {
        self.blind_fade_out(deck);
…
```

### [BLT-22] Arrêt

Coupe le jingle et l'extrait, oublie les fichiers des platines (rien ne part dans l'historique), rétablit l'auto-mix et les titres normaux.

`app/src-tauri/src/controller/blindtest.rs` ligne 589

```rust
fn blind_stop(&mut self) {
    let Some(run) = self.blind.run.take() else {
        return;
    };
    self.send(Command::StopSfx(JINGLE_PAD));
    self.blind_fade_out(run.deck);
    for d in &mut self.decks {
        d.meta.path = None;
    }
    self.blind.started = None;
    self.cast.song.clear();
    if run.automix_was {
…
```

### [BLT-23] État d'Eva

Dernier résultat d'envoi affiché dans le panneau (vert ou rouge).

`app/src-tauri/src/controller/blindtest.rs` ligne 98

```rust
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EvaStatus {
    pub ok: bool,
    pub text: String,
}
```

### [BLT-24] Envoi en attente

Signal, adresse et numéro de manche transmis au fil d'envoi.

`app/src-tauri/src/controller/blindtest.rs` ligne 105

```rust
pub(super) struct EvaJob {
    pub url: String,
    pub msg: EvaMessage,
    pub round: Option<usize>,
}
```

### [BLT-25] Candidat d'un extrait

Retrouve le genre et l'année de l'extrait dans la bibliothèque, par son chemin.

`app/src-tauri/src/controller/blindtest.rs` ligne 620

```rust
fn blind_candidate(&self, item: &BlindItem) -> Candidate {
    let key = item.path.to_string_lossy();
    let (genre, year) = self
        .rot
        .index
        .get(key.as_ref())
        .and_then(|&i| self.rot.tracks.get(i))
        .map_or((String::new(), None), |t| (t.genre.clone(), t.year));
    Candidate::new(&item.artist, &item.title, &genre, year)
}
```

### [BLT-26] Alertes de la liste

Signale les extraits sans artiste ni titre et, si Eva est active, sans artiste, sans titre ou sans trois mauvaises réponses. Ils sont retirés au lancement.

`app/src-tauri/src/controller/blindtest.rs` ligne 641

```rust
pub(super) fn blind_refresh_warnings(&mut self) {
    let eva_on = self.blind.eva.enabled;
    let pool = if eva_on {
        self.blind_pool()
    } else {
        Vec::new()
    };
    let warnings = self
        .blind
        .items
        .iter()
        .map(|item| {
…
```

### [BLT-27] Envoi d'une manche

Au démarrage du son de l'extrait : bonne réponse, trois mauvaises réponses tirées au hasard, durée de l'extrait. Rien n'est envoyé s'il manque des réponses.

`app/src-tauri/src/controller/blindtest.rs` ligne 673

```rust
fn blind_send_round(&mut self) {
    if !self.blind.eva.enabled {
        return;
    }
    let Some(run) = self.blind.run.as_ref() else {
        return;
    };
    let round = run.idx + 1;
    let Some(item) = self.blind.items.get(run.idx) else {
        return;
    };
    let target = self.blind_candidate(item);
…
```

### [BLT-28] Fil d'envoi vers Eva

Un seul fil avec une file d'attente garde l'ordre des signaux ; le son n'attend jamais le réseau et un échec n'est pas renvoyé.

`app/src-tauri/src/controller/blindtest.rs` ligne 707

```rust
fn eva_send(&mut self, msg: EvaMessage, round: Option<usize>) {
    if !self.blind.eva.enabled {
        return;
    }
    if self.blind.eva_tx.is_none() {
        let (tx, rx) = unbounded::<EvaJob>();
        let work = self.work_tx.clone();
        let secrets = self.secrets.clone();
        let spawned = std::thread::Builder::new()
            .name("blast-eva".into())
            .spawn(move || {
                let agent = eva::agent();
…
```

### [BLT-29] Résultat d'un envoi

Met à jour la pastille Eva ; une erreur s'affiche et va au journal sans arrêter la musique.

`app/src-tauri/src/controller/blindtest.rs` ligne 756

```rust
pub(super) fn on_eva_result(
    &mut self,
    label: &'static str,
    round: Option<usize>,
    result: Result<String, String>,
) {
    let status = match result {
        Ok(_) => EvaStatus {
            ok: true,
            text: match (label, round) {
                ("manche", Some(r)) => format!("manche {r} envoyée"),
                ("début", _) => "partie annoncée".into(),
…
```


## EVA

Envoi des manches du blind test à Eva (bot Discord) et choix des mauvaises réponses

### [EVA-01] Délai maximum

Un envoi à Eva abandonne après 8 secondes.

`app/src-tauri/src/eva.rs` ligne 6

```rust
const TIMEOUT: Duration = Duration::from_secs(8);
```

### [EVA-02] Taille maximum

Eva n'accepte pas de message de plus de 8 Ko.

`app/src-tauri/src/eva.rs` ligne 8

```rust
const MAX_BODY: usize = 8 * 1024;
```

### [EVA-03] Ce qu'on fait deviner

L'artiste ou le titre, choisi pour chaque extrait.

`app/src-tauri/src/eva.rs` ligne 11

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Deviner {
    #[default]
    Artiste,
    Titre,
}
```

### [EVA-04] Signaux envoyés à Eva

Début de partie, manche (bonne réponse, trois mauvaises, durée), révélation à la main et fin, au format JSON attendu par Eva.

`app/src-tauri/src/eva.rs` ligne 20

```rust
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
…
```

### [EVA-05] Erreurs d'Eva

Message refusé (400), clé refusée (401), refus d'Eva (409) ou Eva injoignable (503, réseau).

`app/src-tauri/src/eva.rs` ligne 47

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaError {
    Refused(String),
    BadKey,
    Rejected(String),
    Unreachable(String),
}
```

### [EVA-06] Client HTTP

Agent ureq avec le délai maximum et les certificats du système.

`app/src-tauri/src/eva.rs` ligne 75

```rust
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
```

### [EVA-07] Envoi d'un signal

POST JSON avec la clé dans l'en-tête X-Eva-Cle, puis lecture de la réponse.

`app/src-tauri/src/eva.rs` ligne 89

```rust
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
…
```

### [EVA-08] Lecture de la réponse

Traduit le code HTTP et le champ error de la réponse en résultat ou en erreur lisible.

`app/src-tauri/src/eva.rs` ligne 120

```rust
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
…
```

### [EVA-09] Test de la clé

Signal de fin hors partie : réponse 200 ou 409 = clé acceptée.

`app/src-tauri/src/eva.rs` ligne 141

```rust
pub fn test_key(url: &str, key: &str) -> Result<String, String> {
    match send(&agent(), url, key, &EvaMessage::Fin) {
        Ok(_) | Err(EvaError::Rejected(_)) => Ok("Clé acceptée par Eva".into()),
        Err(e) => Err(e.to_string()),
    }
}
```

### [EVA-10] Comparaison sans casse ni accents

Minuscules, accents retirés, ponctuation réduite à des espaces, pour repérer les doublons.

`app/src-tauri/src/eva.rs` ligne 149

```rust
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
…
```

### [EVA-11] Artiste principal

Coupe les artistes invités (feat., ft., featuring, with).

`app/src-tauri/src/eva.rs` ligne 184

```rust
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
…
```

### [EVA-12] Mentions parasites

Mots qui signalent une mention à retirer d'un titre : remaster, official video, lyrics, HD, feat…

`app/src-tauri/src/eva.rs` ligne 208

```rust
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
```

### [EVA-13] Nettoyage du titre

Retire les parenthèses et crochets parasites et un suffixe « - 2004 Remaster » ; garde les parenthèses qui font partie du titre.

`app/src-tauri/src/eva.rs` ligne 227

```rust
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
…
```

### [EVA-14] Morceau candidat

Artiste principal, titre nettoyé, genre et année, avec leurs formes comparables calculées une fois.

`app/src-tauri/src/eva.rs` ligne 262

```rust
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
```

### [EVA-15] Compte rapide des mauvaises réponses

S'arrête dès qu'il en trouve assez : sert aux alertes de la liste.

`app/src-tauri/src/eva.rs` ligne 315

```rust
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
…
```

### [EVA-16] Choix des mauvaises réponses

Pour un titre : même artiste d'abord ; puis même genre, même décennie, puis au hasard. Sans doublon ni la bonne réponse.

`app/src-tauri/src/eva.rs` ligne 339

```rust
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
…
```


## VMC

Entrée virtuelle « BLAST — antenne » sous Linux (PulseAudio / PipeWire)

### [VMC-01] Choix « entrée virtuelle »

Valeur enregistrée dans les réglages quand la sortie OBS / LENS est l'entrée virtuelle créée par BLAST.

`app/src-tauri/src/virtual_mic.rs` ligne 12

```rust
pub const VIRTUAL_DEVICE: &str = "@virtuel";
```

### [VMC-02] Nom de l'entrée

Nom affiché de l'entrée virtuelle dans OBS, LENS et les réglages du système.

`app/src-tauri/src/virtual_mic.rs` ligne 14

```rust
pub const SOURCE_LABEL: &str = "BLAST — antenne";
```

### [VMC-03] Noms techniques

Noms PulseAudio de la sortie fantôme et de l'entrée virtuelle.

`app/src-tauri/src/virtual_mic.rs` ligne 16

```rust
const SINK: &str = "blast_antenne";
```

### [VMC-04] Retard maximal

Au-delà de 250 ms de son en attente (horloges qui dérivent), l'excédent est jeté pour revenir à 100 ms.

`app/src-tauri/src/virtual_mic.rs` ligne 19

```rust
const MAX_BACKLOG_MS: usize = 250;
```

### [VMC-05] Disponibilité

Vrai sous Linux quand pactl et pacat répondent (paquet pulseaudio-utils, aussi utilisé avec PipeWire).

`app/src-tauri/src/virtual_mic.rs` ligne 23

```rust
pub fn available() -> bool {
    cfg!(target_os = "linux") && runs("pactl") && runs("pacat")
}
```

### [VMC-06] Ménage au démarrage

Retire les modules laissés par un BLAST qui se serait arrêté brutalement.

`app/src-tauri/src/virtual_mic.rs` ligne 50

```rust
fn unload_stale() {
    let Ok(list) = pactl(&["list", "short", "modules"]) else {
        return;
    };
    for line in list.lines() {
        let ours = line.contains(&format!("sink_name={SINK} "))
            || line.ends_with(&format!("sink_name={SINK}"))
            || line.contains(&format!("source_name={SOURCE}"));
        if let (true, Some(id)) = (ours, line.split_whitespace().next()) {
            let _ = pactl(&["unload-module", id]);
        }
    }
…
```

### [VMC-07] Entrée virtuelle

Modules PulseAudio chargés, processus pacat, drapeau d'arrêt et fil d'envoi du son.

`app/src-tauri/src/virtual_mic.rs` ligne 65

```rust
pub struct VirtualMic {
    modules: Vec<String>,
    child: Option<Child>,
    stop: Arc<AtomicBool>,
    feeder: Option<JoinHandle<()>>,
}
```

### [VMC-08] Création de l'entrée

Crée une sortie fantôme et une entrée « BLAST — antenne » branchée sur elle, lance pacat et lui envoie le son antenne en float 32 bits.

`app/src-tauri/src/virtual_mic.rs` ligne 74

```rust
pub fn start(mut ring: rtrb::Consumer<f32>, rate: u32) -> Result<Self, String> {
    if !available() {
        return Err(
            "entrée virtuelle indisponible : Linux avec pactl et pacat (paquet pulseaudio-utils) requis"
                .into(),
        );
    }
    unload_stale();
    let mut me = Self {
        modules: Vec::new(),
        child: None,
        stop: Arc::new(AtomicBool::new(false)),
…
```

### [VMC-09] Retrait de l'entrée

Arrête pacat et le fil d'envoi, puis décharge les modules : l'entrée disparaît du système.

`app/src-tauri/src/virtual_mic.rs` ligne 172

```rust
impl Drop for VirtualMic {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(f) = self.feeder.take() {
            let _ = f.join();
        }
        for id in self.modules.drain(..).rev() {
            let _ = pactl(&["unload-module", &id]);
…
```


## DBS

Base de données de l'application : ouverture, bascule MariaDB, type par titre (contrôleur)

### [DBS-01] État de la base

Nombre de titres et de diffusions, libellé de la base en service et si elle est partagée ; affiché dans les réglages.

`app/src-tauri/src/database.rs` ligne 10

```rust
#[derive(Debug, Clone, Default, Serialize)]
pub struct LibInfo {
    pub tracks: i64,
    pub plays: i64,
    pub backend: String,
    pub shared: bool,
}
```

### [DBS-02] État partagé

État de la base partagé entre le contrôleur, qui le met à jour, et les réglages, qui le lisent.

`app/src-tauri/src/database.rs` ligne 19

```rust
pub type SharedLibInfo = Arc<Mutex<LibInfo>>;
```

### [DBS-03] Ouverture de la base

SQLite du poste, ou MariaDB avec bascule sur le SQLite du poste ; le mot de passe vient du trousseau du système.

`app/src-tauri/src/database.rs` ligne 22

```rust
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
…
```

### [DBS-04] Rafraîchissement partagé

Toutes les 30 s, une base partagée recharge les derniers passages.

`app/src-tauri/src/controller/library_db.rs` ligne 13

```rust
const SHARED_REFRESH: Duration = Duration::from_secs(30);
```

### [DBS-05] État de la base (contrôleur)

Réglages de la base, chemin du fichier SQLite, état partagé et heure du dernier rafraîchissement.

`app/src-tauri/src/controller/library_db.rs` ligne 16

```rust
pub struct DbState {
    pub settings: DatabaseSettings,
    pub path: PathBuf,
    pub info: SharedLibInfo,
    last_refresh: Instant,
}
```

### [DBS-06] Mise à jour de l'état

Recalcule l'état de la base affiché dans les réglages.

`app/src-tauri/src/controller/library_db.rs` ligne 36

```rust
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
…
```

### [DBS-07] Chargement des types forcés

Lit les types forcés dans la base et reclasse la playlist et la file À suivre.

`app/src-tauri/src/controller/library_db.rs` ligne 58

```rust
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
…
```

### [DBS-08] Changement de base

Rouvre la base quand ses réglages changent.

`app/src-tauri/src/controller/library_db.rs` ligne 74

```rust
pub(super) fn apply_database(&mut self, settings: DatabaseSettings) {
    if settings == self.db.settings {
        return;
    }
    self.db.settings = settings;
    self.library_reload();
}
```

### [DBS-09] Réouverture de la base

Rouvre la base, recharge les types forcés, la bibliothèque de la rotation, l'état et l'historique affiché.

`app/src-tauri/src/controller/library_db.rs` ligne 83

```rust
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
…
```

### [DBS-10] Surveillance de la base

Transmet les messages de panne et de retour de MariaDB, et recharge l'historique d'une base partagée.

`app/src-tauri/src/controller/library_db.rs` ligne 108

```rust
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
…
```

### [DBS-11] Correction du type d'un titre

Applique le type choisi (ou le retour au classement par dossier) à la playlist, à la file, à la rotation et à la base.

`app/src-tauri/src/controller/library_db.rs` ligne 132

```rust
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
…
```

### [DBS-12] Lecture de l'historique pour l'export

Rend les diffusions d'une période depuis la base en service, pour l'export CSV.

`app/src-tauri/src/controller/library_db.rs` ligne 158

```rust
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
…
```


## SQL

Script SQL de création de la base MariaDB / MySQL

### [SQL-01] Création de la base

Base blast en utf8mb4.

`crates/blast-library/sql/mariadb.sql` ligne 1

```sql
CREATE DATABASE IF NOT EXISTS blast CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
```

### [SQL-02] Création de l'utilisateur

Utilisateur blast, joignable depuis le réseau ; CHANGE_MOI est à remplacer par un vrai mot de passe.

`crates/blast-library/sql/mariadb.sql` ligne 4

```sql
CREATE USER IF NOT EXISTS 'blast'@'%' IDENTIFIED BY 'CHANGE_MOI';
```

### [SQL-03] Droits de l'utilisateur

Lecture, écriture et création des tables sur la seule base blast.

`crates/blast-library/sql/mariadb.sql` ligne 7

```sql
GRANT SELECT, INSERT, UPDATE, DELETE, CREATE, ALTER, INDEX ON blast.* TO 'blast'@'%';
```


## UI

Interface : modules JavaScript

### [UI-01] Accès à Tauri

Objets Tauri, raccourcis $ et $$, icônes du sprite.

`app/ui/js/core.js` ligne 1

```js
export const T = window.__TAURI__;
```

### [UI-02] État partagé

Dernier état reçu, entrées de playlist et réglages ouverts.

`app/ui/js/core.js` ligne 12

```js
export const S = {
  state: null,
  entries: [],
  settings: null,
};
```

### [UI-03] Envoi d'une commande

Envoie une commande au contrôleur ; une erreur s'affiche en notification.

`app/ui/js/core.js` ligne 19

```js
export function send(cmd) {
  return invoke("blast", { cmd }).catch((e) => toast("error", String(e)));
}
```

### [UI-04] Notification

Affiche un message temporaire, avec boutons d'action éventuels.

`app/ui/js/core.js` ligne 31

```js
export function toast(level, message, actions = []) {
  const el = document.createElement("div");
  el.className = `toast ${level}`;
  const text = document.createElement("span");
  text.textContent = message;
  el.appendChild(text);
  for (const a of actions) {
    const b = document.createElement("button");
    b.className = "btn ghost";
    b.textContent = a.label;
    b.addEventListener("click", () => {
      a.run();
…
```

### [UI-05] Durée

Formate des secondes en mm:ss ou h:mm:ss.

`app/ui/js/core.js` ligne 54

```js
export function fmt(secs) {
  if (!isFinite(secs) || secs < 0) secs = 0;
  const s = Math.floor(secs);
  const h = Math.floor(s / 3600);
  const mm = String(Math.floor((s % 3600) / 60)).padStart(2, "0");
  const ss = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}
```

### [UI-06] Chronomètre

Formate des millisecondes en hh:mm:ss.

`app/ui/js/core.js` ligne 64

```js
export function hms(ms) {
  const s = Math.max(0, Math.floor(ms / 1000));
  return [Math.floor(s / 3600), Math.floor((s % 3600) / 60), s % 60].map((n) => String(n).padStart(2, "0")).join(":");
}
```

### [UI-07] Échelle des vumètres

Convertit une crête en largeur de vumètre sur 48 dB.

`app/ui/js/core.js` ligne 70

```js
export function dbWidth(peak) {
  if (peak <= 0.00001) return 0;
  const db = 20 * Math.log10(peak);
  return Math.max(0, Math.min(1, (db + 48) / 48));
}
```

### [UI-08] Préférences locales

Lecture et écriture protégées dans localStorage.

`app/ui/js/core.js` ligne 77

```js
export const store = {
  get(k) {
    try { return localStorage.getItem(k); } catch (_) { return null; }
  },
  set(k, v) {
    try { localStorage.setItem(k, v); } catch (_) {}
  },
};
```

### [UI-09] Lecture de formulaire

Valeurs d'un formulaire selon le type des champs.

`app/ui/js/core.js` ligne 87

```js
export function formValues(form) {
  const v = {};
  for (const el of form.elements) {
    if (!el.name) continue;
    if (el.type === "checkbox") v[el.name] = el.checked;
    else if (el.type === "number") v[el.name] = Number(el.value);
    else v[el.name] = el.value;
  }
  return v;
}
```

### [UI-10] Remplissage de formulaire

Remplit un formulaire à partir d'un objet.

`app/ui/js/core.js` ligne 99

```js
export function fillForm(form, data) {
  for (const el of form.elements) {
    if (!el.name || !(el.name in data)) continue;
    if (el.type === "checkbox") el.checked = !!data[el.name];
    else el.value = String(data[el.name]);
  }
}
```

### [UI-11] Résultat de formulaire

Affiche un message de réussite, d'attente ou d'erreur.

`app/ui/js/core.js` ligne 108

```js
export function setResult(id, kind, text) {
  const el = $(id);
  el.className = `form-result ${kind}`;
  el.textContent = text;
}
```

### [UI-12] Liste déroulante

Remplit une liste à partir de paires identifiant / libellé.

`app/ui/js/core.js` ligne 115

```js
export function fillSelect(sel, items, value) {
  sel.innerHTML = "";
  for (const [id, label] of items) {
    const o = document.createElement("option");
    o.value = id;
    o.textContent = label;
    sel.appendChild(o);
  }
  sel.value = value;
}
```

### [UI-13] Double confirmation

Demande un second clic dans les 4 secondes avant une action destructive.

`app/ui/js/core.js` ligne 127

```js
export function confirmClick(btn, label, confirmLabel, run) {
  if (btn.dataset.confirm !== "1") {
    btn.dataset.confirm = "1";
    btn.textContent = confirmLabel;
    setTimeout(() => {
      btn.dataset.confirm = "";
      btn.textContent = label;
    }, 4000);
    return;
  }
  btn.dataset.confirm = "";
  btn.textContent = label;
…
```

### [UI-14] Choix de fichiers

Ouvre le sélecteur de fichiers audio du système.

`app/ui/js/core.js` ligne 143

```js
export async function pickAudio(multiple, title) {
  const picked = await T.dialog.open({ multiple, directory: false, title, filters: [{ name: "Audio", extensions: AUDIO_EXT }] });
  return picked == null ? [] : [].concat(picked);
}
```

### [UI-15] Horloge

Met à jour l'horloge de la barre du haut.

`app/ui/js/main.js` ligne 27

```js
function tickClock() {
  $("#clock").textContent = new Date().toLocaleTimeString("fr-FR", { hour12: false });
}
```

### [UI-16] Abonnements

Relie chaque événement blast:// à son module.

`app/ui/js/main.js` ligne 32

```js
async function subscribe() {
  await listen("blast://state", (e) => {
    S.state = e.payload;
    decks.renderState();
    queue.renderVoiceRec(e.payload);
    settings.renderAuraAudio(e.payload);
    midi.syncLeds();
  });
  await listen("blast://playlist", (e) => {
    S.entries = e.payload.entries;
    playlist.renderPlaylist(e.payload.total);
  });
…
```

### [UI-17] Démarrage de l'interface

Initialise les modules, s'abonne, charge thèmes et voix, active le glisser-déposer puis vérifie les mises à jour.

`app/ui/js/main.js` ligne 65

```js
async function start() {
  for (const m of [detents, theme, decks, playlist, cast, settings, voice, pads, jingles, obs, shortcuts, update, appearance, rotation, icecast, chat, queue, layout, selectmenu, antenna, midi, kindmenu, blindtest]) m.init();
  $("#themes-folder").addEventListener("click", async () => {
    try {
      const dir = await invoke("themes_dir");
      toast("info", `Dépose tes thèmes .toml dans : ${dir} — puis relance BLAST.`);
    } catch (e) {
      toast("error", String(e));
    }
  });
  setInterval(tickClock, 500);
  tickClock();
…
```

### [UI-18] Application d'un thème

Pose les variables CSS du thème et le mémorise.

`app/ui/js/theme.js` ligne 11

```js
function applyTheme(id) {
  const theme = themes.find((t) => t.id === id) || themes[0];
  if (!theme) return;
  current = theme;
  const root = document.documentElement;
  for (const section of ["colors", "meters"]) {
    for (const [k, v] of Object.entries(theme[section] || {})) {
      root.style.setProperty(`--${k.replaceAll("_", "-")}`, v);
    }
  }
  const fx = theme.effects || {};
  root.style.setProperty("--rainbow-speed", `${3 / Math.max(0.1, fx.rainbow_speed || 1)}s`);
…
```

### [UI-19] Effet Rainbow

Active ou coupe l'effet arc-en-ciel de la platine à l'antenne.

`app/ui/js/theme.js` ligne 30

```js
function setRainbow(on, persist = true) {
  view.rainbow = on;
  $("#rainbow-toggle").classList.toggle("on", on);
  if (persist) store.set("blast.rainbow", on ? "1" : "0");
  renderState();
}
```

### [UI-20] Chargement des thèmes

Remplit la liste et applique le thème mémorisé.

`app/ui/js/theme.js` ligne 38

```js
export async function loadThemes() {
  try {
    themes = await invoke("themes");
  } catch (_) {
    themes = [];
  }
  const sel = $("#theme-select");
  sel.innerHTML = "";
  for (const t of themes) {
    const o = document.createElement("option");
    o.value = t.id;
    o.textContent = (t.meta && t.meta.name) || t.id;
…
```

### [UI-21] Libellés d'état

Textes affichés dans la pastille d'état des platines.

`app/ui/js/decks.js` ligne 6

```js
const STATE_LABEL = {
  empty: "VIDE",
  loading: "CHARGEMENT",
  loaded: "PRÊTE",
  playing: "LECTURE",
  paused: "PAUSE",
  finished: "TERMINÉ",
};
```

### [UI-22] Affichage d'une platine

Titre, temps, progression, zone de fondu et boutons disponibles.

`app/ui/js/decks.js` ligne 178

```js
function renderDeck(id, d) {
  const el = decks[id];
  const st = S.state;
  el.classList.toggle("playing", d.state === "playing");
  el.classList.toggle("on-air", st.on_air === id);
  el.classList.toggle("rainbow", view.rainbow && st.on_air === id);
  $(".chip", el).textContent = STATE_LABEL[d.state] || d.state;
  $(".deck-title", el).textContent = d.title || "—";
  $(".deck-title", el).title = d.path || "";
  $(".deck-artist", el).innerHTML = d.artist ? "" : "&nbsp;";
  if (d.artist) $(".deck-artist", el).textContent = d.artist;
  $(".deck-format", el).textContent = d.format || "\u00a0";
…
```

### [UI-23] Vumètres

Vumètres L/R avec retombée, réduction du traitement et témoin CLIP.

`app/ui/js/decks.js` ligne 222

```js
function renderMeters(st) {
  const now = performance.now();
  meterHold.l = Math.max(dbWidth(st.peak[0]), meterHold.l * 0.85);
  meterHold.r = Math.max(dbWidth(st.peak[1]), meterHold.r * 0.85);
  $("#meter-l").style.width = `${(meterHold.l * 100).toFixed(1)}%`;
  $("#meter-r").style.width = `${(meterHold.r * 100).toFixed(1)}%`;
  meterHold.red = Math.max(Math.max(0, st.reduction || 0), meterHold.red * 0.8);
  $("#meter-red").style.width = `${Math.min(100, (meterHold.red / 12) * 100).toFixed(1)}%`;
  $("#red-v").textContent = meterHold.red >= 0.1 ? `-${meterHold.red.toFixed(1)} dB` : "0 dB";
  if (Math.max(st.peak[0], st.peak[1]) >= 0.999) meterHold.clipUntil = now + 1500;
  $("#clip").classList.toggle("on", now < meterHold.clipUntil);
}
```

### [UI-24] Affichage de l'état

Platines, ON AIR, crossfader, auto-mix, vumètres, sortie audio, micro et pads.

`app/ui/js/decks.js` ligne 236

```js

```

### [UI-25] Platine libre

Platine à utiliser pour un double-clic dans la playlist.

`app/ui/js/decks.js` ligne 275

```js
export function freeDeck() {
  const st = S.state;
  if (!st) return "A";
  const free = (d) => d.state !== "playing" && d.state !== "loading";
  const order = st.on_air === "A" ? ["B", "A"] : ["A", "B"];
  for (const id of order) {
    const d = st.decks[id === "A" ? 0 : 1];
    if (free(d) && (d.state === "empty" || d.state === "finished")) return id;
  }
  for (const id of order) {
    if (free(st.decks[id === "A" ? 0 : 1])) return id;
  }
…
```

### [UI-26] Affichage de la playlist

Lignes, titres en attente, fichiers illisibles et durée totale.

`app/ui/js/playlist.js` ligne 10

```js
let playlistView = null;
```

### [UI-27] Panneau affiché

Rafraîchit la playlist ou l'historique quand son panneau devient visible.

`app/ui/js/playlist.js` ligne 76

```js
function onPanel(e) {
  if (!e.detail.shown) return;
  if (e.detail.id === "playlist") playlistView.refresh();
  if (e.detail.id === "history") historyView.refresh();
}
```

### [UI-28] Heure d'un passage

Heure seule aujourd'hui, date et heure sinon.

`app/ui/js/playlist.js` ligne 83

```js
function clockTime(secs) {
  const d = new Date(secs * 1000);
  const hm = d.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
  return d.toDateString() === new Date().toDateString() ? hm : `${d.toLocaleDateString("fr-FR", { day: "2-digit", month: "2-digit" })} ${hm}`;
}
```

### [UI-29] Affichage de l'historique

Reçoit les tampons et affiche celui du filtre choisi.

`app/ui/js/playlist.js` ligne 90

```js
export function setHistory(h) {
  history = h;
  renderHistory();
}
```

### [UI-30] Export de l'historique

Exporte la catégorie et la période choisies dans un fichier CSV.

`app/ui/js/playlist.js` ligne 159

```js
async function exportHistory() {
  const kind = $("#export-kind").value;
  const fromValue = $("#export-from").value;
  const toValue = $("#export-to").value;
  const from = fromValue ? Math.floor(new Date(`${fromValue}T00:00:00`).getTime() / 1000) : null;
  const to = toValue ? Math.floor(new Date(`${toValue}T00:00:00`).getTime() / 1000) + 86400 : null;
  closeExportMenu();
  const suffix = [kind === "all" ? "" : kind, fromValue, toValue].filter(Boolean).join("_") || day(new Date());
  const path = await T.dialog.save({ title: "Exporter l'historique", defaultPath: `blast-historique-${suffix}.csv`, filters: [{ name: "CSV", extensions: ["csv"] }] });
  if (!path) return;
  try {
    const n = await invoke("export_history", { path, kind, from, to });
…
```

### [UI-31] Cible de dépôt

Pad, platine, ligne (avant ou après) de la playlist ou de la file, ou panneau Playlist / À suivre sous le pointeur.

`app/ui/js/dnd.js` ligne 6

```js
function targetAt(x, y) {
  const el = document.elementFromPoint(x, y);
  if (!el) return null;
  const pad = el.closest(".pad:not(.jingle)");
  if (pad) return { kind: "pad", index: Number(pad.dataset.index), el: pad };
  const deck = el.closest(".deck");
  if (deck) return { kind: "deck", deck: deck.dataset.deck, el: deck };
  const row = el.closest("#rows .row, #qrows .row");
  if (row) {
    const r = row.getBoundingClientRect();
    const after = y > r.top + r.height / 2;
    const list = row.closest("#qrows") ? "queue" : "playlist";
…
```

### [UI-32] Surlignage de la cible

Met en évidence la cible de dépôt.

`app/ui/js/dnd.js` ligne 32

```js
function showTarget(t) {
  clearTargets();
  if (!t) return;
  if (t.kind === "deck" || t.kind === "panel" || t.kind === "pad" || t.kind === "blind") t.el.classList.add("drop-target");
  if (t.kind === "row") t.el.classList.add(t.after ? "drop-after" : "drop-before");
}
```

### [UI-33] Dépôt d'une entrée

Charge sur une platine, affecte à un pad, déplace dans la même liste ou passe d'une liste à l'autre.

`app/ui/js/dnd.js` ligne 40

```js
function dropEntry(t, id, from) {
  if (!t) return;
  if (t.kind === "deck") send({ type: "load_entry", id, deck: t.deck });
  else if (t.kind === "blind") {
    const e = S.entries.concat(S.upnext).find((x) => x.id === id);
    if (e) send({ type: "blind", do: "add", paths: [e.path] });
  } else if (t.kind === "pad") {
    const e = S.entries.concat(S.upnext).find((x) => x.id === id);
    if (e) assignPad(t.index, e.path, e.title);
  } else if (t.kind === "row" || t.kind === "panel") {
    if (t.list === from) send({ type: "move", id, to: t.index });
    else send({ type: "transfer", id, to_queue: t.list === "queue", index: t.index });
…
```

### [UI-34] Dépôt de fichiers

Fichiers venus de l'explorateur : pad, platine, playlist ou file À suivre à la position visée.

`app/ui/js/dnd.js` ligne 56

```js
function dropFiles(t, paths) {
  if (!paths.length) return;
  if (t && t.kind === "blind") send({ type: "blind", do: "add", paths });
  else if (t && t.kind === "pad") assignPad(t.index, paths[0], "");
  else if (t && t.kind === "deck") send({ type: "load_paths", deck: t.deck, paths });
  else {
    const queue = !!t && t.list === "queue";
    send({ type: "add_paths", paths, index: t && t.kind === "row" ? t.index : null, queue });
  }
}
```

### [UI-35] Glisser interne

Glisser-déposer des lignes de la playlist et de la file À suivre au pointeur.

`app/ui/js/dnd.js` ligne 68

```js
function initInternal() {
  const ghost = $("#ghost");
  for (const [sel, list] of [["#rows", "playlist"], ["#qrows", "queue"]]) {
    $(sel).addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || e.target.closest("button")) return;
      const row = e.target.closest(".row");
      if (row) drag = { id: Number(row.dataset.id), list, row, x: e.clientX, y: e.clientY, active: false };
    });
  }
  document.addEventListener("pointermove", (e) => {
    if (!drag) return;
    if (!drag.active) {
…
```

### [UI-36] Glisser depuis le système

Écoute les dépôts de fichiers de l'explorateur via Tauri.

`app/ui/js/dnd.js` ligne 103

```js
async function initOs() {
  const wv = T.webview && T.webview.getCurrentWebview ? T.webview.getCurrentWebview() : null;
  if (!wv || !wv.onDragDropEvent) return;
  await wv.onDragDropEvent((event) => {
    const p = event.payload;
    const dpr = window.devicePixelRatio || 1;
    const at = p.position ? targetAt(p.position.x / dpr, p.position.y / dpr) : null;
    if (p.type === "enter" || p.type === "over") {
      showTarget(at || { kind: "panel", list: "playlist", index: S.entries.length, el: $("#playlist") });
    } else {
      clearTargets();
      if (p.type === "drop") dropFiles(at, p.paths || []);
…
```

### [UI-37] Libellés des sorties

Textes des états de sortie.

`app/ui/js/cast.js` ligne 4

```js
export const STATUS_LABEL = { off: "Arrêtée", connecting: "Connexion…", live: "En direct", retrying: "Reconnexion", error: "Erreur" };
```

### [UI-38] Libellé du bouton DIFFUSER

EN DIRECT n/m, ERREUR, RECONNEXION ou CONNEXION.

`app/ui/js/cast.js` ligne 10

```js
function castLabel(states, live, total) {
  if (live > 0) return `EN DIRECT ${live}/${total}`;
  if (states.includes("error")) return "ERREUR";
  if (states.includes("retrying")) return "RECONNEXION…";
  return "CONNEXION…";
}
```

### [UI-39] Affichage de la diffusion

Bouton DIFFUSER, auditeurs, pic, infobulle et résumé de la barre d'état.

`app/ui/js/cast.js` ligne 31

```js
export function setCast(c) {
  cast = c;
  const btn = $("#cast-btn");
  const active = cast.outputs.filter((o) => o.enabled);
  const states = active.map(statusOf);
  const live = states.filter((s) => s === "live").length;
  btn.className = "cast-btn";
  if (cast.casting) btn.classList.add(castClass(states, live, active.length));
  $("#cast-label").textContent = cast.casting ? castLabel(states, live, active.length) : "DIFFUSER";
  renderCastTimer();
  const lis = $("#cast-listeners");
  const hasCount = cast.casting && cast.listeners != null;
…
```

### [UI-40] Durée de diffusion

Chronomètre depuis le passage en direct.

`app/ui/js/cast.js` ligne 113

```js
function renderCastTimer() {
  const t = $("#cast-time");
  const on = cast.casting && cast.since;
  t.classList.toggle("hidden", !on);
  if (on) {
    t.textContent = hms(Date.now() - cast.since);
    t.title = "Durée de diffusion";
  }
}
```

### [UI-41] Constantes des réglages

Débits par format, noms des formats et des serveurs, sortie par défaut.

`app/ui/js/settings.js` ligne 11

```js
const BITRATES = {
  mp3: [32, 40, 48, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
  opus: [16, 24, 32, 48, 64, 96, 128, 160, 192, 256],
  vorbis: [48, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
};
```

### [UI-42] Liste des sorties

Sorties avec état, auditeurs et mot de passe manquant.

`app/ui/js/settings.js` ligne 26

```js
export function renderOutList() {
  const box = $("#out-items");
  box.innerHTML = "";
  for (const o of S.settings.outputs) {
    const co = cast.outputs.find((x) => x.id === o.id);
    const st = co ? co.status : null;
    const state = statusOf(co);
    const el = document.createElement("div");
    el.className = "out-item" + (o.id === selectedOut ? " active" : "") + (o.enabled ? "" : " disabled");
    el.innerHTML = `<div class="n"><span class="dot ${state}"></span><span></span></div><div class="t"></div><div class="s muted"></div>`;
    $(".n span:last-child", el).textContent = o.name;
    $(".t", el).textContent = `${KIND_LABEL[o.kind]} · ${o.host}:${o.port}${o.kind === "icecast" ? o.mount : ""} · ${CODEC_LABEL[o.codec || "mp3"]} ${o.bitrate} kb/s`;
…
```

### [UI-43] Sélection d'une sortie

Remplit le formulaire de la sortie choisie ou d'une nouvelle, avec les débits de son format.

`app/ui/js/settings.js` ligne 70

```js
function selectOutput(id) {
  selectedOut = id;
  const form = $("#out-form");
  const o = S.settings.outputs.find((x) => x.id === id) || NEW_OUTPUT;
  fillForm(form, { ...o, codec: o.codec || "mp3", mono: String(o.mono) });
  fillBitrates(o.bitrate);
  form.elements.password.value = "";
  form.elements.password.placeholder = o.has_password ? "•••••• enregistré (laisser vide pour garder)" : "mot de passe de la source";
  $("#out-delete").disabled = !o.id;
  setResult("#out-result", "", "");
  applyKindFields();
  renderOutList();
…
```

### [UI-44] Sortie saisie

Lit le formulaire en réglages de sortie (format compris) et mot de passe.

`app/ui/js/settings.js` ligne 85

```js
function currentOutput() {
  const v = formValues($("#out-form"));
  const id = selectedOut && selectedOut !== "new" ? selectedOut : "";
  const out = {
    id, name: v.name, enabled: v.enabled, kind: v.kind, host: v.host.trim(), port: v.port,
    mount: v.mount, sid: v.sid || 1, user: v.user, codec: v.codec, bitrate: Number(v.bitrate), mono: v.mono === "true",
    station: v.station, genre: v.genre, description: v.description, url: v.url, public: v.public,
  };
  return { out, password: v.password || null };
}
```

### [UI-45] Liste de périphériques

Remplit une liste de sorties ou de micros avec l'entrée par défaut.

`app/ui/js/settings.js` ligne 97

```js
export function fillDevices(sel, list, def, defLabel, value) {
  sel.innerHTML = "";
  const d = document.createElement("option");
  d.value = "";
  d.textContent = `${defLabel}${def ? " (" + def + ")" : ""}`;
  sel.appendChild(d);
  for (const name of list) {
    const o = document.createElement("option");
    o.value = name;
    o.textContent = name;
    sel.appendChild(o);
  }
…
```

### [UI-46] Affichage des réglages

Remplit tous les onglets à partir de la vue des réglages.

`app/ui/js/settings.js` ligne 128

```js
function applySettings(view, keepSelection = true) {
  S.settings = view;
  $("#store-info").textContent = `Mots de passe : ${view.secret_store}`;
  if (view.warning) toast("warn", view.warning);
  if (!keepSelection || !view.outputs.some((o) => o.id === selectedOut)) {
    selectedOut = view.outputs.length ? view.outputs[0].id : null;
  }
  if (selectedOut) selectOutput(selectedOut);
  else renderOutList();
  const chatForm = $("#chat-settings-form");
  fillForm(chatForm, view.chat);
  chatForm.elements.token.value = "";
…
```

### [UI-47] Enregistrement d'un formulaire

Enregistre, rafraîchit la vue et affiche le résultat.

`app/ui/js/settings.js` ligne 205

```js
export async function saveForm(resultId, run) {
  try {
    const view = await run();
    if (view) applySettings(view);
    setResult(resultId, "ok", "Enregistré.");
  } catch (err) {
    setResult(resultId, "err", String(err));
  }
}
```

### [UI-48] Test d'une connexion

Affiche l'attente puis le résultat d'un test.

`app/ui/js/settings.js` ligne 301

```js
export async function testForm(resultId, busy, run) {
  setResult(resultId, "busy", busy);
  try {
    setResult(resultId, "ok", await run());
  } catch (err) {
    setResult(resultId, "err", String(err));
  }
}
```

### [UI-49] Ouverture des réglages

Charge les réglages et ouvre la fenêtre, éventuellement sur un onglet.

`app/ui/js/settings.js` ligne 364

```js
export async function openSettings(tab) {
  try {
    applySettings(await invoke("get_settings"), false);
  } catch (e) {
    toast("error", String(e));
    return;
  }
  $("#settings").classList.remove("hidden");
  showTab(tab || $(".modal-tabs .tab.active").dataset.tab);
}
```

### [UI-50] Onglets des réglages

Affiche l'onglet choisi.

`app/ui/js/settings.js` ligne 382

```js
function showTab(tab) {
  $$(".tab").forEach((t) => t.classList.toggle("active", t.dataset.tab === tab));
  $$(".tab-page").forEach((p) => p.classList.toggle("hidden", p.dataset.page !== tab));
  if (tab === "about") renderAbout();
  document.dispatchEvent(new CustomEvent("blast:settings-tab", { detail: tab }));
}
```

### [UI-51] Suppression d'une sortie

Demande confirmation puis supprime.

`app/ui/js/settings.js` ligne 390

```js
async function deleteOutput() {
  if (!selectedOut || selectedOut === "new") return;
  const btn = $("#out-delete");
  if (btn.dataset.confirm !== selectedOut) {
    btn.dataset.confirm = selectedOut;
    btn.textContent = "Confirmer la suppression";
    setTimeout(() => {
      btn.dataset.confirm = "";
      btn.textContent = "Supprimer";
    }, 4000);
    return;
  }
…
```

### [UI-52] Curseurs de voix

Curseurs de Voice FX, clé de réglage et format d'affichage.

`app/ui/js/voice.js` ligne 3

```js
const SIGNED = (v) => `${v > 0 ? "+" : ""}${v} dB`;
```

### [UI-53] Affichage de Voice FX

Micro disponible, verrou, PARLER et vumètre micro.

`app/ui/js/voice.js` ligne 30

```js
export function renderVoice() {
  if (!S.state || !S.state.mic) return;
  const m = S.state.mic;
  const on = mic.latched && m.open;
  $("#voicefx").classList.toggle("disabled", !m.available);
  $("#mic-name").title = m.available ? `Micro : ${m.name || "par défaut"}` : m.error ? `Micro indisponible : ${m.error}` : "Aucun micro";
  $("#mic-toggle").classList.toggle("on", on);
  $("#mic-toggle").innerHTML = on ? `${ico("unlock")}<span>OUVERT</span>` : `${ico("lock")}<span>VERROU</span>`;
  $("#ptt").classList.toggle("active", m.open);
  $("#meter-mic").style.width = `${(dbWidth(m.peak) * 100).toFixed(1)}%`;
}
```

### [UI-54] Enregistrement différé

Enregistre les réglages de voix 250 ms après le dernier changement.

`app/ui/js/voice.js` ligne 43

```js
function saveSoon() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    invoke("save_voice", { voice }).catch((e) => toast("error", String(e)));
  }, 250);
}
```

### [UI-55] Affichage des réglages de voix

Positionne curseurs et cases.

`app/ui/js/voice.js` ligne 57

```js
function applyVoice(v) {
  voice = { ...v };
  for (const [sel, key, label] of SLIDERS) {
    $(sel).value = voice[key];
    $(sel + "-v").textContent = label(voice[key]);
  }
  for (const [sel, key, label] of DYN) {
    $(sel).value = voice[key];
    $(sel + "-v").textContent = label(voice[key]);
    $(sel).disabled = !!voice.dyn_auto;
  }
  $("#dyn-auto").checked = !!voice.dyn_auto;
…
```

### [UI-56] Verrou du micro

Ouvre le micro en permanence ou le referme (bouton VERROU, touche M).

`app/ui/js/voice.js` ligne 76

```js
export function toggleLock() {
  mic.latched = !(mic.latched && S.state && S.state.mic.open);
  setMic(mic.latched);
}
```

### [UI-57] Parler (appui)

Ouvre le micro tant que PARLER ou Espace est maintenu.

`app/ui/js/voice.js` ligne 82

```js
export function pttDown() {
  if (mic.held) return;
  mic.held = true;
  setMic(true);
}
```

### [UI-58] Parler (relâche)

Referme le micro au relâchement, sauf s'il est verrouillé.

`app/ui/js/voice.js` ligne 89

```js
export function pttUp() {
  if (!mic.held) return;
  mic.held = false;
  if (!mic.latched) setMic(false);
}
```

### [UI-59] Chargement de Voice FX

Remplit les préréglages voix et antenne, les curseurs et le volume Sound FX.

`app/ui/js/voice.js` ligne 96

```js

```

### [UI-60] Pages de pads

12 pads par page, touches F1 à F12.

`app/ui/js/pads.js` ligne 5

```js
export const PADS_PER_PAGE = 12;
```

### [UI-61] Bouton de pad

Pad affecté, vide, en chargement ou en erreur, avec sa touche.

`app/ui/js/pads.js` ligne 20

```js
function padButton(index, k) {
  const p = padAt(index);
  const el = document.createElement("button");
  el.className = "pad" + (p ? "" : " vacant") + (p && !p.ready && !p.error ? " loading" : "") + (p && p.error ? " error" : "") + (p && p.mode && p.mode !== "normal" ? ` mode-${p.mode}` : "");
  el.dataset.index = index;
  el.style.setProperty("--pad-color", (p && p.color) || padColor(k));
  el.title = p ? `${p.name}\n${p.path}${p.error ? "\n⚠ " + p.error : ""}\nClic droit : modifier` : "Pad vide : clic pour choisir un son, ou glisse un fichier ici";
  const label = document.createElement("span");
  label.textContent = p ? p.name : "+";
  const key = document.createElement("span");
  key.className = "key";
  key.textContent = padKeyLabel(index);
…
```

### [UI-62] Affichage des pads

Page courante de la Sound FX.

`app/ui/js/pads.js` ligne 37

```js
function renderPads() {
  const pages = Math.max(1, Math.ceil(pads.count / PADS_PER_PAGE));
  page = Math.min(page, pages - 1);
  $("#pad-page").textContent = `${page + 1}/${pages}`;
  const box = $("#pads");
  box.innerHTML = "";
  for (let k = 0; k < PADS_PER_PAGE; k++) {
    const index = page * PADS_PER_PAGE + k;
    if (index >= pads.count) break;
    box.appendChild(padButton(index, k));
  }
  renderPadStates();
…
```

### [UI-63] Pads en lecture

Allume les pads qui jouent.

`app/ui/js/pads.js` ligne 57

```js
export function renderPadStates() {
  const mask = S.state ? BigInt(S.state.sfx || 0) : 0n;
  $$("#pads .pad").forEach((el) => {
    el.classList.toggle("playing", ((mask >> BigInt(el.dataset.index)) & 1n) === 1n);
  });
}
```

### [UI-64] Affectation d'un pad

Enregistre un son sur un pad.

`app/ui/js/pads.js` ligne 67

```js
export async function assignPad(index, path, name) {
  try {
    await invoke("save_pad", { pad: { index, name: name || "", path, color: "" } });
  } catch (e) {
    toast("error", String(e));
  }
}
```

### [UI-65] Déclenchement d'un pad

Joue le pad s'il est affecté.

`app/ui/js/pads.js` ligne 93

```js
export function playPad(index) {
  const known = !!padAt(index);
  if (known) send({ type: "pad_play", index });
  return known;
}
```

### [UI-66] Menu d'un pad

Renommer, changer de son ou vider un pad (clic droit).

`app/ui/js/pads.js` ligne 105

```js
function openPadMenu(e, index) {
  menuPad = index;
  const p = padAt(index);
  $("#pad-name").value = p ? p.name : "";
  $("#pad-rename").disabled = !p;
  $("#pad-clear").disabled = !p;
  $("#pad-shortcut").disabled = !p;
  $$("#pad-mode button").forEach((b) => b.classList.toggle("active", b.dataset.mode === ((p && p.mode) || "normal")));
  $$("#pad-colors button").forEach((b) => b.classList.toggle("active", b.dataset.color === ((p && p.color) || "")));
  const menu = $("#pad-menu");
  menu.classList.remove("hidden");
  const r = menu.getBoundingClientRect();
…
```

### [UI-67] Libellés OBS

Textes des états de connexion à OBS.

`app/ui/js/obs.js` ligne 3

```js
const OBS_STATUS = { off: "Déconnecté", connecting: "Connexion…", connected: "Connecté", retrying: "Reconnexion…", error: "Erreur" };
```

### [UI-68] Onglets Sound FX / OBS

Bascule entre la Sound FX et le panneau AURA · OBS.

`app/ui/js/obs.js` ligne 11

```js
export function showFx(page) {
  $$(".fx-tab[data-fx]").forEach((t) => t.classList.toggle("active", t.dataset.fx === page));
  $$("#soundfx [data-fxpage]").forEach((el) => (el.hidden = el.dataset.fxpage !== page));
  store.set("blast.fxtab", page);
}
```

### [UI-69] Chronomètres OBS

Durées de stream et d'enregistrement dans la barre du haut.

`app/ui/js/obs.js` ligne 18

```js
function renderTimers() {
  const now = Date.now();
  const live = $("#obs-live");
  const streaming = !!(obs.stream && obs.stream_since);
  live.classList.toggle("hidden", !streaming);
  if (streaming) $("span", live).textContent = hms(now - obs.stream_since);
  const rec = $("#obs-rec");
  const recording = !!(obs.record && obs.record_since);
  rec.classList.toggle("hidden", !recording);
  rec.classList.toggle("paused", !!obs.record_paused);
  if (recording && !obs.record_paused) $("span", rec).textContent = hms(now - obs.record_since);
  $("use", rec).setAttribute("href", obs.record_paused ? "#i-pause" : "#i-rec");
…
```

### [UI-70] Commandes OBS / LENS

Pastille et onglet au nom du logiciel, boutons stream, enregistrement et pause.

`app/ui/js/obs.js` ligne 33

```js
function renderControls(connected) {
  const st = obs.status;
  const app = obs.app || "OBS";
  $(".obs-name").textContent = app;
  $(".fx-tab[data-fx='obs']").textContent = `AURA · ${app}`;
  $("#obs-pill").className = `obs-pill ${st}`;
  $("#obs-pill").title = `${app} : ${OBS_STATUS[st] || st}${obs.detail ? " — " + obs.detail : ""}`;
  $(".fx-tab[data-fx='obs']").classList.toggle("obs-on", connected);
  $("#obs-dot").className = `dot ${connected ? "live" : st === "error" ? "error" : st === "off" ? "" : "connecting"}`;
  $("#obs-status-text").textContent = connected ? `Connecté — ${app} ${obs.obs_version || ""}` : `${OBS_STATUS[st] || st}${obs.detail ? " : " + obs.detail : ""}`;
  $("#obs-status-text").title = obs.detail || "";
  $("#obs-connect").textContent = isIdle() ? "Connecter" : "Déconnecter";
…
```

### [UI-71] Scènes OBS

Boutons de scène, scène active en évidence.

`app/ui/js/obs.js` ligne 56

```js
function renderScenes(connected) {
  const box = $("#obs-scenes");
  box.innerHTML = "";
  if (!connected || !obs.scenes.length) {
    const e = document.createElement("div");
    e.className = "obs-empty";
    e.textContent = connected ? `Aucune scène dans ${obs.app || "OBS"}` : `Connecte ${obs.app || "OBS"} pour afficher tes scènes`;
    box.appendChild(e);
    return;
  }
  for (const name of obs.scenes) {
    const b = document.createElement("button");
…
```

### [UI-72] Sources audio OBS

Choix de la source, volume et muet.

`app/ui/js/obs.js` ligne 77

```js
function renderInputs(connected) {
  const sel = $("#obs-input");
  const names = obs.inputs.map((i) => i.name);
  if (!names.includes(input)) input = names[0] || null;
  sel.innerHTML = "";
  if (!names.length) {
    const o = document.createElement("option");
    o.textContent = connected ? "Aucune source audio" : `Source audio ${obs.app || "OBS"}`;
    o.value = "";
    sel.appendChild(o);
  }
  for (const i of obs.inputs) {
…
```

### [UI-73] Raccourcis dans BLAST

Applique les raccourcis non globaux quand BLAST a le focus (hors saisie et réglages) ; à la touche relâchée, coupe Parler, une platine ou un pad en mode maintenu, relâchés aussi si la fenêtre perd le focus ; reçoit les raccourcis globaux du système.

`app/ui/js/shortcuts.js` ligne 263

```js
export function init() {
  window.addEventListener("keydown", onCaptureKey, true);
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closePadMenu();
    if (settingsOpen() || typing(e)) return;
    const combo = comboOf(e);
    if (!combo) return;
    const b = bindings.find((x) => !x.global && matches(x, combo));
    if (!b) return;
    e.preventDefault();
    if (e.repeat) return;
    held = { code: e.code, action: b.action };
…
```

### [UI-74] Commandes de mise à jour

Commande à lancer selon le système.

`app/ui/js/update.js` ligne 3

```js
const UPGRADE = {
  linux: "git pull && ./scripts/install-linux.sh",
  windows: "git pull && scripts\\install-windows.bat",
};
```

### [UI-75] Annonce d'une version

Notification avec « Voir la version » et « Ignorer cette version ».

`app/ui/js/update.js` ligne 45

```js
function announce(u) {
  if (u.installable) {
    toast("update", `BLAST ${u.latest} est disponible.`, [
      { label: "Installer et redémarrer", run: installNow },
      { label: "Voir la version", run: () => openLink(u.url) },
      { label: "Ignorer cette version", run: () => invoke("save_updates", { checkOnStart: null, skip: u.latest }) },
    ]);
    return;
  }
  const hint = UPGRADE[info && info.platform] || UPGRADE.linux;
  toast("update", `BLAST ${u.latest} est disponible — dans le dossier du projet : ${hint}`, [
    { label: "Voir la version", run: () => openLink(u.url) },
…
```

### [UI-76] Vérification au démarrage

Vérifie si l'option est active et annonce une version plus récente.

`app/ui/js/update.js` ligne 62

```js
export async function checkOnStart() {
  try {
    info = await invoke("app_info");
    if (!info.updates.check_on_start) return;
    const u = await invoke("check_update", { automatic: true });
    if (u && u.newer) announce(u);
  } catch (_) {}
}
```

### [UI-77] Vérification manuelle

Bouton « Vérifier maintenant » de l'onglet À propos.

`app/ui/js/update.js` ligne 72

```js
async function checkNow() {
  setResult("#about-result", "busy", "Interrogation de GitHub…");
  try {
    const u = await invoke("check_update", { automatic: false });
    setResult("#about-result", u.newer ? "ok" : "", describe(u));
    $("#about-release").classList.toggle("hidden", !u.newer);
    $("#about-release").onclick = () => openLink(u.url);
    $("#about-install").classList.toggle("hidden", !u.installable);
  } catch (e) {
    setResult("#about-result", "err", String(e));
  }
}
```

### [UI-78] Onglet À propos

Version, système, commande de mise à jour, journal et dossier de réglages.

`app/ui/js/update.js` ligne 86

```js
export async function renderAbout() {
  try {
    info = await invoke("app_info");
  } catch (e) {
    toast("error", String(e));
    return;
  }
  $("#about-version").textContent = info.version;
  $("#about-platform").textContent = info.platform;
  $("#about-upgrade").textContent = UPGRADE[info.platform] || UPGRADE.linux;
  $("#about-upgrade").classList.toggle("hidden", !!info.installer);
  $("#about-mode").textContent = info.installer
…
```

### [UI-79] Bouton de jingle

Nom, durée, prêt, en lecture ou en erreur.

`app/ui/js/jingles.js` ligne 7

```js
function jingleButton(j) {
  const el = document.createElement("button");
  el.className = "pad jingle" + (j.playing ? " playing" : "") + (!j.ready && !j.error ? " loading" : "") + (j.error ? " error" : "");
  el.dataset.index = j.index;
  el.title = `${j.name}\n${j.path}${j.error ? "\n⚠ " + j.error : ""}\nClic : lancer à l'antenne · reclic : arrêter`;
  const label = document.createElement("span");
  label.textContent = j.name;
  const dur = document.createElement("span");
  dur.className = "key";
  dur.textContent = j.duration != null ? fmt(j.duration) : "";
  el.append(label, dur);
  return el;
…
```

### [UI-80] Affichage de la box à jingles

Grille des jingles et nom du dossier.

`app/ui/js/jingles.js` ligne 22

```js
export function setJingles(v) {
  view = v;
  const box = $("#jingles");
  box.innerHTML = "";
  for (const j of view.items) box.appendChild(jingleButton(j));
  if (!view.items.length) {
    const e = document.createElement("div");
    e.className = "obs-empty";
    e.textContent = view.scanning
      ? "Lecture du dossier des jingles…"
      : view.dirs.length
        ? "Aucun son dans le dossier des jingles"
…
```

### [UI-81] Choix du dossier de jingles

Sélecteur de dossier du système.

`app/ui/js/jingles.js` ligne 52

```js
async function pickDir() {
  const picked = await T.dialog.open({ directory: true, multiple: false, title: "Dossier des jingles" });
  if (!picked) return;
  invoke("save_jingles", { dirs: [].concat(picked), volumeDb: null }).catch(errorOut);
}
```

### [UI-82] Ligne de l'historique

Construit une ligne du filtre choisi à la demande de la liste virtuelle, avec le type du passage.

`app/ui/js/playlist.js` ligne 96

```js
function historyRow(i) {
  const r = (history[filter] || [])[i];
  const el = document.createElement("div");
  const current = r.id === history.current;
  el.className = "hrow hrow-grid" + (current ? " current" : "");
  el.title = r.path;
  el.innerHTML = `<span class="t"></span><span class="k"><span class="kind-tag"></span></span><span class="ti"></span><span class="ar muted"></span><span class="d"></span><span class="a"><span class="air-dot"></span></span><span class="n"></span>`;
  $(".t", el).textContent = clockTime(r.started_at);
  $(".kind-tag", el).textContent = KIND_LABEL[r.kind] || r.kind;
  $(".kind-tag", el).classList.add(r.kind);
  $(".ti", el).textContent = r.title || "—";
  $(".ar", el).textContent = r.artist;
…
```

### [UI-83] Menu d'export

Ouvre le choix de la catégorie et de la période, le mois en cours par défaut.

`app/ui/js/playlist.js` ligne 141

```js
function openExportMenu(anchor) {
  const menu = $("#export-menu");
  $("#export-kind").value = filter;
  const now = new Date();
  if (!$("#export-from").value && !$("#export-to").value) {
    $("#export-from").value = day(new Date(now.getFullYear(), now.getMonth(), 1));
    $("#export-to").value = day(now);
  }
  menu.classList.remove("hidden");
  const r = anchor.getBoundingClientRect();
  const m = menu.getBoundingClientRect();
  menu.style.left = `${Math.min(r.left, window.innerWidth - m.width - 8)}px`;
…
```

### [UI-84] Mots-clés saisis

Lit les mots-clés séparés par des virgules.

`app/ui/js/settings.js` ligne 357

```js
function categoryValues() {
  const v = formValues($("#categories-form"));
  const list = (text) => text.split(",").map((w) => w.trim()).filter(Boolean);
  return { jingle_keywords: list(v.jingle_keywords), pub_keywords: list(v.pub_keywords) };
}
```

### [UI-85] Couleur translucide

Convertit une couleur du thème en couleur avec transparence.

`app/ui/js/appearance.js` ligne 7

```js
function rgba(color, alpha) {
  const m = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec((color || "").trim());
  if (!m) return color;
  let hex = m[1];
  if (hex.length === 3) hex = [...hex].map((c) => c + c).join("");
  const n = parseInt(hex, 16);
  return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${alpha})`;
}
```

### [UI-86] Fond du verre

Image choisie, servie par le protocole de fichiers de Tauri, ou dégradé aux couleurs du thème.

`app/ui/js/appearance.js` ligne 24

```js
function backdrop(colors) {
  if (view.image) return `url("${T.core.convertFileSrc(view.image)}")`;
  const accent = colors.accent || "#FF1654";
  const second = colors.deck_b || "#888888";
  return `radial-gradient(circle at 18% 22%, ${rgba(accent, 0.55)}, transparent 45%), radial-gradient(circle at 82% 78%, ${rgba(second, 0.35)}, transparent 50%), linear-gradient(135deg, ${colors.bg || "#101010"}, ${colors.panel_alt || "#202020"})`;
}
```

### [UI-87] Application de l'apparence

Rend translucides les couleurs de fond du thème, règle flou et assombrissement, ou rétablit les couleurs pleines.

`app/ui/js/appearance.js` ligne 32

```js
export function applyAppearance() {
  const s = view.settings;
  const colors = themeColors();
  const root = document.documentElement;
  root.classList.toggle("glass", s.glass);
  root.style.setProperty("--glass-backdrop", backdrop(colors));
  root.style.setProperty("--glass-blur", `${s.blur}px`);
  root.style.setProperty("--glass-dim", String(s.dim));
  const light = luminance(colors.bg) > 0.5;
  root.style.setProperty("--glass-edge", light ? "rgba(255, 255, 255, 0.6)" : "rgba(255, 255, 255, 0.12)");
  root.style.setProperty("--glass-shadow", light ? "rgba(255, 255, 255, 0.7)" : "rgba(0, 0, 0, 0.55)");
  if (colors.text_muted && colors.text) {
…
```

### [UI-88] Réglage en direct

Applique chaque mouvement de curseur immédiatement et enregistre 300 ms après le dernier.

`app/ui/js/appearance.js` ligne 73

```js
function editLive() {
  const v = formValues($("#appearance-form"));
  view.settings = { ...view.settings, glass: v.glass, blur: Number(v.blur), opacity: Number(v.opacity), dim: Number(v.dim) };
  applyAppearance();
  renderForm();
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try {
      view = await invoke("save_appearance", { appearance: view.settings });
      setResult("#appearance-result", "ok", "Enregistré.");
    } catch (e) {
      setResult("#appearance-result", "err", String(e));
…
```

### [UI-89] Choix de l'image de fond

Sélecteur d'image du système, puis copie dans le dossier de BLAST.

`app/ui/js/appearance.js` ligne 90

```js
async function chooseImage() {
  const picked = await T.dialog.open({ multiple: false, directory: false, title: "Image de fond", filters: [{ name: "Images", extensions: ["jpg", "jpeg", "png", "webp", "avif"] }] });
  if (!picked) return;
  setResult("#appearance-result", "busy", "Copie de l'image…");
  try {
    setView(await invoke("set_background", { path: picked }));
    setResult("#appearance-result", "ok", "Image appliquée.");
  } catch (e) {
    setResult("#appearance-result", "err", String(e));
  }
}
```

### [UI-90] Sous-pages des grilles

Bascule entre Bibliothèque, Catégories, Grilles et Planning.

`app/ui/js/rotation.js` ligne 22

```js
function showRotPage(page) {
  $$("[data-rot]").forEach((b) => b.classList.toggle("active", b.dataset.rot === page));
  $$("[data-rotpage]").forEach((p) => (p.hidden = p.dataset.rotpage !== page));
  if (page === "schedule") renderSchedule();
}
```

### [UI-91] Affichage de la bibliothèque

Dossiers, état du scan et nombre de titres.

`app/ui/js/rotation.js` ligne 29

```js
export function setLibrary(v) {
  library = v;
  const box = $("#lib-dirs");
  box.innerHTML = "";
  if (!library.dirs.length) {
    const e = document.createElement("div");
    e.className = "muted rot-empty";
    e.textContent = "Aucun dossier : ajoute le dossier de ta musique.";
    box.appendChild(e);
  }
  library.dirs.forEach((d, i) => {
    const row = document.createElement("div");
…
```

### [UI-92] Liste des catégories

Catégories avec leur couleur, et formulaire de celle choisie.

`app/ui/js/rotation.js` ligne 86

```js
function renderCategories() {
  const box = $("#cat-list");
  box.innerHTML = "";
  for (const c of rot.categories) {
    const row = document.createElement("button");
    row.type = "button";
    row.className = "rot-item" + (c.id === selCat ? " active" : "");
    row.append(dot(c.color), Object.assign(document.createElement("span"), { className: "rot-name", textContent: c.name || "Sans nom" }));
    row.addEventListener("click", () => {
      selCat = c.id;
      renderCategories();
    });
…
```

### [UI-93] Saisie d'une catégorie

Lit le formulaire en règles de catégorie, à chaque frappe.

`app/ui/js/rotation.js` ligne 127

```js
function readCategory() {
  const cat = rot.categories.find((c) => c.id === selCat);
  if (!cat) return;
  const form = $("#cat-form");
  const v = formValues(form);
  const raw = (n) => num(form.elements[n].value);
  cat.name = v.name.trim();
  cat.color = v.color;
  cat.rule = {
    kinds: ["morceau", "jingle", "pub"].filter((k) => v[`k_${k}`]),
    genres: words(v.genres),
    year_min: raw("year_min"),
…
```

### [UI-94] Liste des grilles

Grilles avec leur couleur et leur nombre de cases.

`app/ui/js/rotation.js` ligne 175

```js
function renderClocks() {
  const box = $("#clock-list");
  box.innerHTML = "";
  for (const k of rot.clocks) {
    const row = document.createElement("button");
    row.type = "button";
    row.className = "rot-item" + (k.id === selClock ? " active" : "");
    row.append(dot(k.color), Object.assign(document.createElement("span"), { className: "rot-name", textContent: `${k.name || "Sans nom"} · ${k.slots.length} case(s)` }));
    row.addEventListener("click", () => {
      selClock = k.id;
      renderClocks();
    });
…
```

### [UI-95] Cases d'une grille

Catégorie de chaque case, montée, descente et retrait.

`app/ui/js/rotation.js` ligne 198

```js
function renderSlots(clock) {
  const box = $("#clock-slots");
  box.innerHTML = "";
  if (!rot.categories.length) {
    box.textContent = "Crée d'abord une catégorie.";
    return;
  }
  clock.slots.forEach((id, i) => {
    const row = document.createElement("div");
    row.className = "clock-slot";
    const n = Object.assign(document.createElement("span"), { className: "slot-num", textContent: String(i + 1) });
    const sel = document.createElement("select");
…
```

### [UI-96] Planning

Palette des grilles et des émissions (hachurées) et tableau des 7 jours × 24 heures, à peindre au clic ou au glisser.

`app/ui/js/rotation.js` ligne 283

```js
function renderSchedule() {
  const pal = $("#sched-palette");
  pal.innerHTML = "";
  const choices = [{ id: null, name: "Effacer", color: "transparent" }, ...rot.clocks, ...rot.programs];
  for (const k of choices) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "chip-btn sched-chip" + (paint === k.id ? " active" : "") + (isProgram(k.id) ? " prog" : "");
    const d = dot(k.id ? k.color : "transparent");
    if (isProgram(k.id)) {
      d.style.background = "";
      d.style.setProperty("--cell-color", k.color);
…
```

### [UI-97] Chargement des grilles

Copie de travail des grilles à l'ouverture des réglages.

`app/ui/js/rotation.js` ligne 342

```js
export function applySettingsView(view) {
  rot = JSON.parse(JSON.stringify(view.rotation));
  if (!rot.categories.some((c) => c.id === selCat)) selCat = rot.categories[0] ? rot.categories[0].id : null;
  if (!rot.clocks.some((k) => k.id === selClock)) selClock = rot.clocks[0] ? rot.clocks[0].id : null;
  rot.programs = rot.programs || [];
  if (!rot.programs.some((p) => p.id === selProg)) selProg = rot.programs[0] ? rot.programs[0].id : null;
  if (paint && !scheduled(paint)) paint = null;
  renderCategories();
  renderClocks();
  renderPrograms();
  renderSchedule();
}
```

### [UI-98] Enregistrement des grilles

Envoie la copie de travail ; une erreur de validation s'affiche sans rien perdre.

`app/ui/js/rotation.js` ligne 356

```js
async function save() {
  try {
    const view = await invoke("save_rotation", { rotation: rot });
    applySettingsView(view);
    setResult("#rotation-result", "ok", "Grilles enregistrées.");
  } catch (e) {
    setResult("#rotation-result", "err", String(e));
  }
}
```

### [UI-99] Grille dans le mixeur

Affiche le nom et la couleur de la grille ou de l'émission (précédée de ▶) de l'heure à côté du titre MIX.

`app/ui/js/decks.js` ligne 237

```js
function renderClock(clock) {
  const title = $(".mixer-title");
  const key = clock ? `${clock.id}|${clock.name}|${clock.color}|${clock.program}` : "";
  if (title.dataset.clock === key) return;
  title.dataset.clock = key;
  title.textContent = "MIX";
  title.title = clock ? `${clock.program ? "Émission" : "Grille"} de l'heure : ${clock.name}` : "Aucune grille pour cette heure : l'auto-mix suit la playlist";
  if (!clock) return;
  const tag = document.createElement("span");
  tag.className = "clock-tag";
  tag.style.setProperty("--clock-color", clock.color || "var(--accent)");
  tag.textContent = clock.program ? `\u25B6 ${clock.name}` : clock.name;
…
```

### [UI-100] Menu Mélanger

Mélanger, mélanger en espaçant les artistes, retirer les doublons.

`app/ui/js/playlist.js` ligne 178

```js
function openShuffleMenu(anchor) {
  const menu = $("#shuffle-menu");
  menu.classList.remove("hidden");
  const r = anchor.getBoundingClientRect();
  const m = menu.getBoundingClientRect();
  menu.style.left = `${Math.min(r.left, window.innerWidth - m.width - 8)}px`;
  menu.style.top = `${r.bottom + 6}px`;
}
```

### [UI-101] Marge de la liste virtuelle

Nombre de lignes rendues en plus au-dessus et au-dessous de la zone visible.

`app/ui/js/vlist.js` ligne 1

```js
const OVERSCAN = 8;
```

### [UI-102] Liste virtuelle

Ne crée que les lignes visibles d'une longue liste ; un espaceur donne la hauteur totale et le rendu suit le défilement.

`app/ui/js/vlist.js` ligne 4

```js
export function virtualList(container, rowHeight, renderRow, renderEmpty) {
  const spacer = document.createElement("div");
  spacer.className = "vspacer";
  container.replaceChildren(spacer);
  let count = 0;
  let pending = false;

  function draw() {
    pending = false;
    spacer.style.height = `${count * rowHeight}px`;
    if (count === 0) {
      spacer.replaceChildren(...(renderEmpty ? [renderEmpty()] : []));
…
```

### [UI-103] Ligne de la playlist

Construit une ligne de la playlist à la demande de la liste virtuelle.

`app/ui/js/playlist.js` ligne 14

```js
function playlistRow(i) {
  const e = S.entries[i];
  const row = document.createElement("div");
  row.className = "row row-grid" + (e.error ? " error" : "");
  row.dataset.id = e.id;
  row.dataset.index = i;
  row.title = e.error ? `${e.path}\n${e.error}` : e.path;
  row.innerHTML = `
    <span class="num">${i + 1}</span>
    <span class="title"></span>
    <span class="artist muted"></span>
    <span class="dur">${e.duration != null ? fmt(e.duration) : "--:--"}</span>
…
```

### [UI-104] Motifs d'attente

Applique les motifs d'attente reçus aux entrées et redessine seulement les lignes visibles.

`app/ui/js/playlist.js` ligne 69

```js
export function setBlocked(list) {
  const reasons = new Map(list);
  for (const e of S.entries) e.blocked = reasons.get(e.id) || null;
  playlistView.refresh();
}
```

### [UI-105] Enregistrer la playlist

Demande l'emplacement du fichier M3U, nommé par défaut avec la date du jour.

`app/ui/js/playlist.js` ligne 190

```js
async function saveM3u() {
  if (!S.entries.length) return toast("warn", "La playlist est vide.");
  const day = new Date().toISOString().slice(0, 10);
  const path = await T.dialog.save({
    title: "Enregistrer la playlist",
    defaultPath: `blast-playlist-${day}.m3u8`,
    filters: [{ name: "Playlist M3U", extensions: ["m3u8", "m3u"] }],
  });
  if (path) send({ type: "save_playlist", path });
}
```

### [UI-106] Liste des émissions

Liste des émissions et formulaire de l'émission choisie.

`app/ui/js/rotation.js` ligne 239

```js
function renderPrograms() {
  const box = $("#prog-list");
  box.innerHTML = "";
  for (const p of rot.programs) {
    const row = document.createElement("button");
    row.type = "button";
    row.className = "rot-item" + (p.id === selProg ? " active" : "");
    row.append(dot(p.color), Object.assign(document.createElement("span"), { className: "rot-name", textContent: p.name || "Sans nom" }));
    row.addEventListener("click", () => {
      selProg = p.id;
      renderPrograms();
    });
…
```

### [UI-107] Lecture d'une émission

Recopie le nom, la couleur et le chemin du M3U depuis le formulaire.

`app/ui/js/rotation.js` ligne 262

```js
function readProgram() {
  const prog = rot.programs.find((p) => p.id === selProg);
  if (!prog) return;
  const v = formValues($("#prog-form"));
  prog.name = v.name.trim();
  prog.color = v.color;
  prog.path = v.path.trim();
  prog.on_hour = !!v.on_hour;
  prog.hour_jingle = v.hour_jingle.trim();
  syncHourBox($("#prog-form"));
  const item = $("#prog-list .rot-item.active");
  if (item) {
…
```

### [UI-108] État du module Icecast

Serveur choisi, onglet, états et historiques par serveur, configuration chargée et brouillon en cours de modification.

`app/ui/js/icecast.js` ligne 4

```js
const I = {
  view: null,
  sel: null,
  draftServer: null,
  tab: "dash",
  status: {},
  history: {},
  rate: {},
  peak: {},
  conf: null,
  confError: null,
  draft: null,
…
```

### [UI-109] Outils de format Icecast

Échappement HTML, octets, durées, accès aux champs par chemin (auth.admin_password).

`app/ui/js/icecast.js` ligne 31

```js
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
```

### [UI-110] Liste des serveurs

Un bouton par serveur avec son état et ses auditeurs.

`app/ui/js/icecast.js` ligne 74

```js
function renderServers() {
  const box = $("#ice-servers");
  box.innerHTML = "";
  for (const s of I.view.servers) {
    const status = I.status[s.id];
    const b = document.createElement("button");
    b.className = "ice-server" + (s.id === I.sel ? " active" : "");
    const n = status && status.stats ? status.stats.listeners : null;
    b.innerHTML = `<span class="dot ${stateOf(status) === "running" ? "connecting" : stateOf(status)}"></span><span class="n"></span><span class="c"></span><span class="t"></span>`;
    $(".n", b).textContent = s.name;
    $(".c", b).textContent = n != null ? String(n) : "";
    $(".c", b).title = "auditeurs";
…
```

### [UI-111] Choix d'un serveur

Charge sa configuration si le serveur est local ou joignable par SSH, puis son état ; prévient si un brouillon est abandonné.

`app/ui/js/icecast.js` ligne 129

```js
async function selectServer(id) {
  if (I.draft && dirty() && id !== I.sel) toast("warn", "Les modifications non enregistrées de la configuration précédente sont abandonnées.");
  I.sel = id;
  I.conf = null;
  I.draft = null;
  I.confError = null;
  I.mount = null;
  renderServers();
  renderHead();
  const s = server();
  const tab = s && !manageable(s) && ["config", "mounts", "log"].includes(I.tab) ? "dash" : I.tab;
  showITab(tab === "profile" && I.sel !== "new" ? "dash" : tab);
…
```

### [UI-112] Onglets Icecast

Affiche une page ; les onglets de gestion sont désactivés pour un serveur non enregistré, ou distant sans SSH. Journal distant suivi toutes les 10 s.

`app/ui/js/icecast.js` ligne 146

```js
function showITab(tab) {
  const s = server();
  const isNew = I.sel === "new";
  I.tab = tab;
  $$(".ice-tabs .fx-tab").forEach((t) => {
    const off = isNew ? t.dataset.itab !== "profile" : s && !manageable(s) && t.hasAttribute("data-local");
    t.disabled = !!off;
    t.title = off ? (isNew ? "Enregistre d'abord la connexion" : "Renseigne la connexion SSH dans l'onglet CONNEXION") : "";
    t.classList.toggle("active", t.dataset.itab === tab);
  });
  $$(".ice-page").forEach((p) => p.classList.toggle("hidden", p.dataset.ipage !== tab));
  if (tab === "profile") fillProfile();
…
```

### [UI-113] Actualisation de l'état

Interroge ice_status, enregistre l'historique des auditeurs et le débit sortant calculé sur 30 s.

`app/ui/js/icecast.js` ligne 190

```js
async function refreshStatus(id = I.sel) {
  if (!id || id === "new") return;
  try {
    const s = await invoke("ice_status", { id });
    I.status[id] = s;
    record(id, s);
  } catch (e) {
    I.status[id] = { error: String(e), running: false, reachable: false };
  }
  if (!isOpen()) return;
  renderServers();
  if (id === I.sel) {
…
```

### [UI-114] En-tête Icecast

Pastille d'état, adresse, version, origine du processus et boutons Démarrer / Arrêter / Redémarrer pour un serveur local ou joignable par SSH.

`app/ui/js/icecast.js` ligne 168

```js
function renderHead() {
  const s = server();
  if (!s) return;
  const status = st();
  const state = stateOf(status);
  $("#ice-dot").className = "dot " + (state === "live" ? "live" : state === "running" ? "running" : status && status.error && s.remote ? "error" : "");
  $("#ice-name").textContent = s.name || "Nouveau serveur";
  const parts = [`${s.remote ? "Distant" : "Local"} · ${s.https ? "https" : "http"}://${s.host}:${s.port}`];
  if (status && status.server_id) parts.push(status.server_id);
  if (status && status.running && !s.remote) parts.push(status.owned ? "lancé par BLAST" : "processus repris");
  $("#ice-sub").textContent = I.sel === "new" ? "Configure la connexion puis enregistre." : parts.join(" · ");
  const running = !!(status && status.running);
…
```

### [UI-115] Tableau de bord Icecast

Bandeau d'information, tuiles et tableau des mountpoints (actifs et déclarés en attente de source).

`app/ui/js/icecast.js` ligne 224

```js
function renderDash() {
  const s = st();
  const banner = $("#ice-banner");
  const srv = server();
  let note = s && s.error ? s.error : "";
  let level = "";
  if (s && !s.running && !s.reachable && srv && !srv.remote) note = "Icecast est arrêté. Clique sur Démarrer.";
  if (s && s.reachable && !s.running && srv && !srv.remote) note = (note ? note + " " : "") + "Icecast répond mais n'a pas été lancé par BLAST (service Windows ou autre fenêtre) : Démarrer et Arrêter sont indisponibles.";
  if (s && s.error && srv && srv.remote && !s.reachable) level = "error";
  banner.textContent = note;
  banner.className = "ice-banner" + (level ? " " + level : "") + (note ? "" : " hidden");
  const stats = s && s.stats;
…
```

### [UI-116] Graphique des auditeurs

Courbe en escalier des 10 dernières minutes, aux couleurs du thème.

`app/ui/js/icecast.js` ligne 307

```js
function drawChart() {
  const c = $("#ice-chart");
  const w = c.clientWidth;
  const h = c.clientHeight;
  if (!w || !h) return;
  const dpr = window.devicePixelRatio || 1;
  c.width = Math.round(w * dpr);
  c.height = Math.round(h * dpr);
  const g = c.getContext("2d");
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  g.clearRect(0, 0, w, h);
  const css = getComputedStyle(document.documentElement);
…
```

### [UI-117] Actions sur un mountpoint

Menu flottant : voir les auditeurs, changer le titre, déplacer les auditeurs, couper la source.

`app/ui/js/icecast.js` ligne 362

```js
function openMenu(anchor, html, bind) {
  const m = $("#ice-menu");
  m.innerHTML = html;
  m.classList.remove("hidden");
  const r = anchor.getBoundingClientRect();
  m.style.left = `${Math.max(8, Math.min(window.innerWidth - 296, r.right - 280))}px`;
  m.style.top = `${Math.min(window.innerHeight - m.offsetHeight - 8, r.bottom + 6)}px`;
  bind(m);
}
```

### [UI-118] Chargement de la configuration

Lit icecast.xml et prépare un brouillon modifiable.

`app/ui/js/icecast.js` ligne 428

```js
async function loadConfig() {
  try {
    const v = await invoke("ice_get_config", { id: I.sel });
    applyConfigView(v);
  } catch (e) {
    I.conf = null;
    I.draft = null;
    I.confError = String(e);
  }
  if (I.tab === "config") fillConfig();
  if (I.tab === "mounts") renderMounts();
  renderSavebar();
…
```

### [UI-119] Formulaire de configuration

Remplit les champs data-k depuis le brouillon et les désactive si le fichier est en lecture seule ; indique un fichier distant modifié par SSH.

`app/ui/js/icecast.js` ligne 460

```js
function fillConfig() {
  const noconf = !I.draft;
  $("#ice-noconf").classList.toggle("hidden", !noconf);
  $("#ice-config-form").hidden = noconf;
  $("#ice-file").classList.toggle("hidden", noconf);
  if (noconf) {
    const s = server();
    $("#ice-noconf-text").textContent = I.confError || "Aucun fichier de configuration n'est associé à ce serveur.";
    $("#ice-create").classList.toggle("hidden", !s || s.remote || !!(s.config_path && s.managed));
    return;
  }
  const v = I.confView;
…
```

### [UI-120] Ports d'écoute

Une ligne par port ; le dernier port ne peut pas être retiré.

`app/ui/js/icecast.js` ligne 498

```js
function renderSockets() {
  const box = $("#ice-sockets");
  box.innerHTML = "";
  const ro = I.confView && !I.confView.writable;
  I.draft.sockets.forEach((s, i) => {
    const row = document.createElement("div");
    row.className = "ice-row";
    row.innerHTML = `
      <label>Port<input type="number" min="1" max="65535" data-s="port"></label>
      <label>Adresse d'écoute<input data-s="bind_address" placeholder="toutes (0.0.0.0)"></label>
      <label title="Pour les vieux logiciels qui ne parlent que le protocole Shoutcast : ils se connectent au port suivant et arrivent sur ce point de montage">Compatibilité Shoutcast (facultatif)<input data-s="shoutcast_mount" placeholder="laisser vide en général"></label>
      <label class="check"><input type="checkbox" data-s="ssl"> HTTPS</label>
…
```

### [UI-121] Mountpoints

Liste et formulaire des mountpoints du brouillon.

`app/ui/js/icecast.js` ligne 534

```js
function renderMounts() {
  const list = $("#ice-mount-list");
  list.innerHTML = "";
  const has = !!I.draft;
  $("#ice-mount-add").disabled = !has || (I.confView && !I.confView.writable);
  if (!has) {
    $("#ice-mount-empty").textContent = I.confError || "Associe d'abord un fichier de configuration (onglet CONFIGURATION).";
    $("#ice-mount-empty").classList.remove("hidden");
    $("#ice-mount-body").classList.add("hidden");
    return;
  }
  const live = new Map(((st() && st().stats && st().stats.mounts) || []).map((m) => [m.mount, m]));
…
```

### [UI-122] Enregistrement de la configuration

Envoie le brouillon, redémarre si demandé et recharge les profils.

`app/ui/js/icecast.js` ligne 601

```js
async function saveConfig(restart) {
  if (!I.draft) return;
  setResult("#ice-save-result", "busy", restart ? "Enregistrement et redémarrage…" : "Enregistrement…");
  try {
    const v = await invoke("ice_save_config", { id: I.sel, config: I.draft, restart });
    applyConfigView(v);
    setResult("#ice-save-result", "", "");
    I.view = await invoke("ice_list");
    renderServers();
    showITab(I.tab);
    setTimeout(() => refreshStatus(), 800);
  } catch (e) {
…
```

### [UI-123] Liste des auditeurs

Auditeurs du mountpoint choisi, du plus ancien au plus récent, avec déconnexion confirmée.

`app/ui/js/icecast.js` ligne 618

```js
async function loadListeners() {
  if (I.tab !== "listeners" || !I.sel || I.sel === "new") return;
  const sel = $("#ice-lis-mount");
  const mounts = ((st() && st().stats && st().stats.mounts) || []).filter((m) => m.connected).map((m) => m.mount);
  const want = sel.dataset.want || sel.value;
  sel.dataset.want = "";
  sel.innerHTML = mounts.map((m) => `<option>${esc(m)}</option>`).join("");
  if (mounts.includes(want)) sel.value = want;
  const tb = $("#ice-lis-table tbody");
  if (!mounts.length) {
    tb.innerHTML = "";
    $("#ice-lis-none").textContent = "Aucun mountpoint ne diffuse en ce moment.";
…
```

### [UI-124] Journal

Fin du journal choisi, erreurs et avertissements colorés, défilement suivi.

`app/ui/js/icecast.js` ligne 660

```js
async function loadLog() {
  if (I.tab !== "log" || !I.sel || I.sel === "new") return;
  const pre = $("#ice-log");
  const atEnd = pre.scrollTop + pre.clientHeight >= pre.scrollHeight - 30;
  try {
    const text = await invoke("ice_log", { id: I.sel, which: I.logKind, lines: 500 });
    pre.innerHTML = text
      .split("\n")
      .map((l) => {
        const cls = / EROR /.test(l) ? "e" : / WARN /.test(l) ? "w" : "";
        return cls ? `<span class="${cls}">${esc(l)}</span>` : esc(l);
      })
…
```

### [UI-125] Profil du serveur

Formulaire de connexion, choix du dossier et du fichier, détection de l'exécutable, avertissement HTTP pour un VPS, réglages SSH.

`app/ui/js/icecast.js` ligne 680

```js
function fillProfile() {
  const s = server();
  if (!s) return;
  const f = $("#ice-profile-form").elements;
  f.name.value = s.name;
  f.remote.value = String(!!s.remote);
  f.install_dir.value = s.install_dir || "";
  f.config_path.value = s.config_path || "";
  f.host.value = s.host;
  f.port.value = s.port;
  f.admin_user.value = s.admin_user;
  f.https.checked = !!s.https;
…
```

### [UI-126] Pastille ICECAST *(retiré)*

Pastille de la barre du haut, retirée : le module vit dans l'onglet Serveur Icecast des Réglages.

### [UI-127] Ouverture de l'onglet Icecast

À l'affichage de l'onglet, charge les profils, choisit un serveur et lance les actualisations ; elles s'arrêtent quand on change d'onglet ou qu'on ferme les Réglages.

`app/ui/js/icecast.js` ligne 855

```js
export const isOpen = () => settingsOpen() && !$('[data-page="icecast"]').classList.contains("hidden");
```

### [UI-128] Démarrer, arrêter, redémarrer

Commandes du serveur local, avec retour dans une notification.

`app/ui/js/icecast.js` ligne 808

```js
async function power(action) {
  I.busy = true;
  renderHead();
  try {
    toast("info", await invoke("ice_power", { id: I.sel, action }));
  } catch (e) {
    toast("error", String(e));
    if (I.tab !== "log") {
      I.logKind = "console";
      $$("[data-ilog]").forEach((b) => b.classList.toggle("active", b.dataset.ilog === "console"));
    }
  }
…
```

### [UI-129] Accueil Icecast

Installations détectées pas encore ajoutées.

`app/ui/js/icecast.js` ligne 94

```js
function renderWelcome() {
  const box = $("#ice-detected");
  box.innerHTML = "";
  const known = new Set(I.view.servers.map((s) => s.exe).filter(Boolean));
  const list = I.view.detected.filter((d) => !known.has(d.exe));
  if (!list.length) {
    box.innerHTML = `<div class="muted">Aucune autre installation détectée dans les emplacements habituels. Choisis le dossier à la main.</div>`;
  }
  for (const d of list) {
    const row = document.createElement("div");
    row.className = "ice-found";
    row.innerHTML = `<code></code><span class="muted"></span><button class="btn accent small">Ajouter</button>`;
…
```

### [UI-130] Sortie BLAST vers /live

Depuis le tableau de bord sans flux en cours, crée en un clic la sortie Icecast vers /live avec le mot de passe des sources.

`app/ui/js/icecast.js` ligne 845

```js
async function quickLink() {
  try {
    const msg = await invoke("ice_link_output", { id: I.sel, mount: "/live" });
    toast("info", msg, [{ label: "Voir la sortie", run: () => openSettings("cast") }]);
  } catch (e) {
    toast("error", String(e));
  }
}
```

### [UI-131] Bouton DIFFUSER

Lance ou arrête la diffusion ; sans sortie configurée, prévient au lieu d'ouvrir les Réglages.

`app/ui/js/cast.js` ligne 59

```js
function toggleCast() {
  if (!cast.outputs.length) {
    toast("warn", "Aucune sortie de diffusion : ajoute-en une dans Réglages → Diffusion.");
    return;
  }
  send({ type: cast.casting ? "cast_stop" : "cast_start" });
}
```

### [UI-132] Détail de la diffusion

Panneau ouvert par le « + » du bouton DIFFUSER : état et durée, titre en cours, état et auditeurs de chaque sortie, total et pic, démarrer ou arrêter, accès aux sorties.

`app/ui/js/cast.js` ligne 70

```js
function renderCastPanel() {
  if (!panelOpen()) return;
  const active = cast.outputs.filter((o) => o.enabled);
  const live = active.filter((o) => statusOf(o) === "live").length;
  $("#cp-state").textContent = cast.casting ? `En direct sur ${live}/${active.length} sortie${active.length > 1 ? "s" : ""}` : "Diffusion arrêtée";
  $("#cp-time").textContent = cast.casting && cast.since ? hms(Date.now() - cast.since) : "";
  $("#cp-song").textContent = cast.casting && cast.song ? `♪ ${cast.song}` : "";
  const box = $("#cp-outputs");
  box.innerHTML = "";
  if (!cast.outputs.length) box.innerHTML = `<div class="muted">Aucune sortie configurée.</div>`;
  for (const o of cast.outputs) {
    const row = document.createElement("div");
…
```

### [UI-133] Affichage du chat

Messages gardés, badges affichés et couleurs des viewers sans couleur choisie.

`app/ui/js/chat.js` ligne 4

```js
const KEEP = 300;
```

### [UI-134] Couleur d'un viewer

Couleur choisie sur Twitch, sinon une couleur stable tirée de son identifiant.

`app/ui/js/chat.js` ligne 19

```js
function colorOf(m) {
  if (m.color) return m.color;
  let h = 0;
  for (const c of m.login || m.author) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return PALETTE[h % PALETTE.length];
}
```

### [UI-135] Ligne du chat

Heure, plateforme (si Social Stream Ninja est actif), badges, nom en couleur et texte ; commandes surlignées, actions en italique, dons et annonces encadrés.

`app/ui/js/chat.js` ligne 31

```js
function row(e) {
  const el = document.createElement("div");
  if (e.kind === "notice") {
    el.className = "chat-row notice";
    el.textContent = e.text;
    return el;
  }
  el.className = "chat-row" + (e.own ? " own" : "") + (e.action ? " action" : "");
  el.dataset.id = e.id;
  const time = document.createElement("span");
  time.className = "chat-time";
  time.textContent = hhmm(e.at_ms);
…
```

### [UI-136] File des demandes

Cartes des demandes : viewer, heure, titre trouvé ou recherche introuvable, Jouer ensuite et Refuser.

`app/ui/js/chat.js` ligne 111

```js
function renderRequests() {
  const list = $("#chat-req-list");
  list.innerHTML = "";
  $("#chat-req-count").textContent = view.requests.length ? `${view.requests.length}` : "";
  if (!view.requests.length) {
    list.innerHTML = `<div class="muted chat-req-empty">Aucune demande. Les viewers écrivent <code>!request Artiste - Titre</code>.</div>`;
    return;
  }
  for (const r of view.requests) {
    const card = document.createElement("div");
    card.className = "chat-req" + (r.path ? "" : " missing");
    const head = document.createElement("div");
…
```

### [UI-137] État du chat

Pastille et état de chaque source, bouton Connecter/Déconnecter, champ d'envoi actif si au moins une source peut écrire.

`app/ui/js/chat.js` ligne 147

```js
function sourceLabel(name, v) {
  if (!v.running) return null;
  if (v.connected) return name + (v.writable ? "" : " · lecture seule");
  return `${name} · ${v.detail || "connexion…"}`;
}
```

### [UI-138] Valeurs du chat

Lit le formulaire des réglages du chat, avec le jeton saisi ou l'oubli du jeton.

`app/ui/js/settings.js` ligne 311

```js
function chatValues(forget) {
  const v = formValues($("#chat-settings-form"));
  return {
    chat: {
      twitch_enabled: v.twitch_enabled,
      ssn_enabled: v.ssn_enabled,
      channel: v.channel.trim(),
      bot_login: v.bot_login.trim(),
      autoconnect: v.autoconnect,
      announce: v.announce,
      cmd_np: v.cmd_np,
      cmd_request: v.cmd_request,
…
```

### [UI-139] État des niveaux des platines

Retombée des VU-mètres de chaque platine, curseur en cours de glissement et affichage du volume en dB (−∞ en bas de course).

`app/ui/js/decks.js` ligne 18

```js
const deckHold = { A: [0, 0], B: [0, 0] };
```

### [UI-140] Niveau d'une platine

Met à jour le VU-mètre de la platine et, hors glissement, le curseur et la valeur du volume.

`app/ui/js/decks.js` ligne 45

```js
function renderDeckLevel(id, el, st) {
  const i = id === "A" ? 0 : 1;
  const peak = (st.deck_peak && st.deck_peak[i]) || [0, 0];
  const hold = deckHold[id];
  hold[0] = Math.max(dbWidth(peak[0]), hold[0] * 0.85);
  hold[1] = Math.max(dbWidth(peak[1]), hold[1] * 0.85);
  $(".deck-vu-l", el).style.width = `${(hold[0] * 100).toFixed(1)}%`;
  $(".deck-vu-r", el).style.width = `${(hold[1] * 100).toFixed(1)}%`;
  const db = st.deck_gain_db ? st.deck_gain_db[i] : 0;
  if (!volHeld[id] && Number.isFinite(db)) {
    $(".deck-vol", el).value = db;
    $(".deck-vol-v", el).textContent = dbText(db);
…
```

### [UI-141] Enregistrement des volumes

Envoie les volumes des deux platines aux réglages.

`app/ui/js/decks.js` ligne 61

```js
function saveDeckGains() {
  const gains = ["A", "B"].map((id) => Number($(".deck-vol", decks[id]).value));
  invoke("save_deck_gains", { gains }).catch(() => {});
}
```

### [UI-142] État des pochettes affichées

Identifiant de pochette affiché et URL blob en cours, par platine.

`app/ui/js/decks.js` ligne 125

```js
const coverShown = { A: undefined, B: undefined };
```

### [UI-143] Affichage de la pochette

Ne redemande la pochette que si son identifiant change ; libère l'ancienne URL blob.

`app/ui/js/decks.js` ligne 129

```js
function renderCover(id, el, d) {
  const key = d.cover ?? null;
  if (coverShown[id] === key) return;
  coverShown[id] = key;
  const box = $(".deck-cover", el);
  const img = $("img", box);
  const drop = () => {
    if (coverUrl[id]) URL.revokeObjectURL(coverUrl[id]);
    coverUrl[id] = null;
    img.removeAttribute("src");
    box.classList.remove("has");
  };
…
```

### [UI-144] Agrandissement de la pochette

Clic sur la vignette : pochette en grand ; clic ou Échap pour fermer.

`app/ui/js/decks.js` ligne 155

```js
function zoomCover(id) {
  if (!coverUrl[id]) return;
  const layer = document.createElement("div");
  layer.className = "cover-zoom";
  const img = document.createElement("img");
  img.src = coverUrl[id];
  layer.append(img);
  const close = () => {
    layer.remove();
    document.removeEventListener("keydown", onKey, true);
  };
  const onKey = (e) => {
…
```

### [UI-145] État du pitch

Curseur tenu et format du pourcentage (virgule, signe moins typographique).

`app/ui/js/decks.js` ligne 23

```js
const pitchHeld = { A: false, B: false };
```

### [UI-146] Affichage du pitch

Met à jour le curseur et la valeur depuis l'état, sauf pendant que l'utilisateur le tient.

`app/ui/js/decks.js` ligne 36

```js
function renderPitch(id, el, st) {
  const p = st.deck_pitch ? st.deck_pitch[id === "A" ? 0 : 1] : 0;
  el.classList.toggle("pitched", p !== 0);
  if (pitchHeld[id] || !Number.isFinite(p)) return;
  $(".pitch", el).value = p;
  $(".pitch-v", el).textContent = pitchText(p);
}
```

### [UI-147] Commandes du pitch

Glisser envoie le pitch ; double-clic sur le curseur ou clic sur la valeur le remet à 0 %.

`app/ui/js/decks.js` ligne 313

```js
const pitch = $(".pitch", el);
```

### [UI-148] État de la pré-écoute dans les réglages

Indique la sortie casque utilisée, ou pourquoi elle est indisponible.

`app/ui/js/settings.js` ligne 113

```js
function cueStatus() {
  const c = S.state && S.state.cue;
  if (!c) return "";
  if (c.error) return `Sortie de pré-écoute indisponible (${c.error}) : pré-écoute sur la même sortie, gauche/droite.`;
  return c.device ? `Pré-écoute active sur : ${c.device}` : "Pré-écoute sur la même sortie (gauche : antenne, droite : CUE).";
}
```

### [UI-149] Affichage du CUE

Allume le bouton CUE et indique où la pré-écoute est entendue.

`app/ui/js/decks.js` ligne 27

```js
function renderCue(id, el, st) {
  const c = st.cue;
  const on = !!(c && c.decks[id === "A" ? 0 : 1]);
  el.classList.toggle("cueing", on);
  const where = c && c.device ? `casque : ${c.device}` : "même sortie : antenne à gauche, pré-écoute à droite";
  $(".cue-btn", el).title = `Pré-écoute (CUE) de la platine ${id}${on ? " — active" : ""} · ${where}`;
}
```

### [UI-150] Zones d'aimantation

Rayon d'aimantation en part de la course du curseur : 3,5 % pour le cran principal, 2 % pour les autres.

`app/ui/js/detents.js` ligne 1

```js
const SNAP_FIRST = 0.035;
```

### [UI-151] Crans d'un curseur

Lit la liste de crans de l'attribut data-detents (premier = cran principal).

`app/ui/js/detents.js` ligne 6

```js
function detentsOf(el) {
  return (el.dataset.detents || "")
    .split(",")
    .filter((s) => s.trim() !== "")
    .map(Number)
    .filter(Number.isFinite);
}
```

### [UI-152] Aimantation

Pendant le glissement, colle la valeur sur un cran quand elle passe à proximité.

`app/ui/js/detents.js` ligne 15

```js
function snap(el) {
  const marks = detentsOf(el);
  if (!marks.length) return;
  const v = Number(el.value);
  const span = Number(el.max) - Number(el.min) || 1;
  marks.forEach((d, i) => {
    const zone = span * (i === 0 ? SNAP_FIRST : SNAP_OTHERS);
    if (v !== d && Math.abs(v - d) <= zone) el.value = d;
  });
}
```

### [UI-153] Repères des crans

Ajoute une datalist pour que le curseur affiche une graduation à chaque cran.

`app/ui/js/detents.js` ligne 27

```js
function addTicks(el) {
  const marks = detentsOf(el);
  if (!marks.length || el.getAttribute("list")) return;
  const dl = document.createElement("datalist");
  dl.id = `detents-${++lists}`;
  for (const d of marks) {
    const o = document.createElement("option");
    o.value = d;
    dl.append(o);
  }
  document.body.append(dl);
  el.setAttribute("list", dl.id);
…
```

### [UI-154] Retour au cran principal

Double-clic : remet le curseur sur son premier cran et prévient ses écouteurs (sauf data-reset=off, ex. crossfader).

`app/ui/js/detents.js` ligne 42

```js
function reset(el) {
  const [first] = detentsOf(el);
  if (first === undefined || el.dataset.reset === "off") return;
  el.value = first;
  el.dispatchEvent(new Event("input", { bubbles: true }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
}
```

### [UI-155] Progression de la mise à jour

Bandeau de progression unique, mis à jour pendant le téléchargement.

`app/ui/js/update.js` ligne 19

```js
let installing = false;
```

### [UI-156] Lancer la mise à jour

Bouton « Installer et redémarrer » du bandeau ou des réglages ; affiche le refus ou l'erreur éventuelle.

`app/ui/js/update.js` ligne 28

```js
async function installNow() {
  if (installing) return;
  installing = true;
  showProgress("Téléchargement de la mise à jour…");
  setResult("#about-result", "busy", "Téléchargement de la mise à jour…");
  try {
    await invoke("install_update");
  } catch (e) {
    if (progressToast) progressToast.remove();
    toast("error", String(e));
    setResult("#about-result", "err", String(e));
  } finally {
…
```

### [UI-157] Panneaux et préréglages

Liste des panneaux et dispositions de départ : A Antenne, B Préparation, C Live.

`app/ui/js/layout.js` ligne 3

```js
const PANELS = ["playlist", "queue", "history", "chat", "voicefx", "soundfx", "blindtest"];
```

### [UI-158] Nettoyage d'une disposition

Retire les panneaux inconnus ou en double, les groupes et colonnes vides ; borne les tailles et le nombre de colonnes.

`app/ui/js/layout.js` ligne 51

```js
function normalize(l) {
  const seen = new Set();
  const cols = [];
  for (const c of Array.isArray(l?.cols) ? l.cols : []) {
    const groups = [];
    for (const g of Array.isArray(c?.groups) ? c.groups : []) {
      const panels = (Array.isArray(g?.panels) ? g.panels : []).filter((p) => PANELS.includes(p) && !seen.has(p) && seen.add(p));
      if (!panels.length) continue;
      groups.push({ h: num(g.h, 1, 0, 50), panels, active: panels.includes(g.active) ? g.active : panels[0] });
    }
    if (groups.length) cols.push({ w: num(c.w, 1, 0.05, 50), groups });
  }
…
```

### [UI-159] Sauvegarde de la disposition

Enregistre les bureaux 400 ms après le dernier changement.

`app/ui/js/layout.js` ligne 72

```js
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    invoke("save_layout", { layout: JSON.stringify(state) }).catch((e) => toast("error", String(e)));
  }, 400);
}
```

### [UI-160] Rangement des panneaux

Remet chaque panneau et ses outils dans la réserve avant un nouveau rendu.

`app/ui/js/layout.js` ligne 80

```js
function park() {
  const lot = $("#panel-park");
  for (const [id, t] of tools) panelEl(id).prepend(t);
  for (const p of $$("#dock .panel")) lot.append(p);
}
```

### [UI-161] Rendu du bureau

Construit les colonnes, séparateurs et groupes du bureau en cours.

`app/ui/js/layout.js` ligne 87

```js
function render() {
  park();
  const dock = $("#dock");
  dock.innerHTML = "";
  const L = current();
  L.cols.forEach((c, ci) => {
    if (ci) dock.append(splitter("v", ci));
    const col = el("div", "dcol");
    col.style.flex = `${c.w} 1 0`;
    c.groups.forEach((g, gi) => {
      if (gi) col.append(splitter("h", ci, gi));
      col.append(group(g, ci, gi));
…
```

### [UI-162] Groupe de panneaux

En-tête à onglets (ou outils seuls pour un panneau qui a son propre titre), outils du panneau actif et contenu ; l'en-tête sert de poignée de glisser.

`app/ui/js/layout.js` ligne 112

```js
function group(g, ci, gi) {
  const box = el("div", "pgroup");
  box.style.flex = g.h ? `${g.h} 1 0` : "0 0 auto";
  box.dataset.ci = ci;
  box.dataset.gi = gi;
  const head = el("div", "pg-head");
  const tabbed = g.panels.length > 1 || !panelEl(g.active).hasAttribute("data-selfhead");
  head.classList.toggle("tabbed", tabbed);
  head.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || e.target.closest("button:not(.pg-tab), select, input, label, a, .pad")) return;
    const t = e.target.closest(".pg-tab");
    armDrag(e, t ? t.dataset.panel : g.active);
…
```

### [UI-163] Panneaux visibles

Prévient les modules quand un panneau apparaît ou disparaît, puis signale le changement de disposition.

`app/ui/js/layout.js` ligne 156

```js
function announce() {
  const next = new Map(PANELS.map((id) => [id, false]));
  for (const c of current().cols) for (const g of c.groups) next.set(g.active, true);
  for (const [id, on] of next) {
    if (shown.get(id) === on) continue;
    document.dispatchEvent(new CustomEvent("blast:panel", { detail: { id, shown: on } }));
  }
  shown = next;
  document.dispatchEvent(new CustomEvent("blast:layout"));
}
```

### [UI-164] Séparateurs

Redimensionne deux colonnes ou deux groupes voisins à la souris, avec une taille minimale.

`app/ui/js/layout.js` ligne 170

```js
function splitter(kind, ci, gi) {
  const s = el("div", `dsplit ${kind}`);
  s.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    s.setPointerCapture(e.pointerId);
    const L = current();
    const dock = $("#dock");
    if (kind === "v") {
      const cols = $$(":scope > .dcol", dock);
      const a = cols[ci - 1].getBoundingClientRect().width;
      const b = cols[ci].getBoundingClientRect().width;
      const total = L.cols[ci - 1].w + L.cols[ci].w;
…
```

### [UI-165] Glisser un panneau

Glisser d'un onglet ou d'un en-tête aux évènements de pointeur (le glisser-déposer HTML est intercepté par Tauri sous Windows) : étiquette sous le pointeur, repère de la zone visée, dépôt au relâchement.

`app/ui/js/layout.js` ligne 230

```js
function armDrag(e, id) {
  e.preventDefault();
  drag = { id, x: e.clientX, y: e.clientY, active: false };
}
```

### [UI-166] Zone de dépôt

Selon la position : regrouper en onglets, nouvelle colonne à gauche ou à droite, ou nouveau groupe en dessous.

`app/ui/js/layout.js` ligne 272

```js
function dropZone(e) {
  const under = document.elementFromPoint(e.clientX, e.clientY);
  const box = under?.closest("#dock .pgroup");
  const dock = $("#dock");
  if (!box) {
    if (!current().cols.length && dock.contains(under)) {
      return { where: "first", rect: dock.getBoundingClientRect() };
    }
    return null;
  }
  const r = box.getBoundingClientRect();
  const ci = Number(box.dataset.ci);
…
```

### [UI-167] Déplacer un panneau

Insère le panneau à sa nouvelle place, le retire de l'ancienne et nettoie la disposition.

`app/ui/js/layout.js` ligne 296

```js
function place(id, z) {
  const L = current();
  const token = "__drop__";
  const neo = { h: 1, panels: [token], active: token };
  if (z.where === "first") L.cols.push({ w: 1, groups: [neo] });
  else if (z.where === "merge") {
    const g = L.cols[z.ci].groups[z.gi];
    g.panels.push(token);
    g.active = token;
  } else if (z.where === "below") L.cols[z.ci].groups.splice(z.gi + 1, 0, neo);
  else {
    const w = L.cols[z.ci].w;
…
```

### [UI-168] Afficher ou masquer un panneau

Masquer le retire du bureau ; l'afficher l'ajoute en nouvelle colonne, ou en onglet s'il y a déjà 4 colonnes.

`app/ui/js/layout.js` ligne 323

```js
function hide(id) {
  const L = current();
  for (const c of L.cols) for (const g of c.groups) g.panels = g.panels.filter((p) => p !== id);
  state.desks[state.desk] = normalize(L);
}
```

### [UI-169] Changer de bureau

Bascule sur A, B ou C (boutons ou Ctrl+1/2/3).

`app/ui/js/layout.js` ligne 341

```js
export function switchDesk(desk) {
  if (!DESKS.includes(desk) || desk === state.desk) return;
  state.desk = desk;
  render();
  save();
}
```

### [UI-170] Menu de disposition

Cases des panneaux du bureau, réinitialisation du bureau et rappel des gestes.

`app/ui/js/layout.js` ligne 349

```js
function openMenu(anchor) {
  const menu = $("#layout-menu");
  const placed = new Set(current().cols.flatMap((c) => c.groups.flatMap((g) => g.panels)));
  menu.innerHTML = "";
  const head = el("div", "lm-title");
  head.textContent = `Bureau ${state.desk} · ${DESK_NAMES[state.desk]}`;
  menu.append(head);
  for (const id of PANELS) {
    const row = el("label", "lm-row");
    const box = el("input");
    box.type = "checkbox";
    box.checked = placed.has(id);
…
```

### [UI-171] Disposition enregistrée

Recharge les bureaux sauvegardés au démarrage ; préréglages si la disposition est absente ou illisible.

`app/ui/js/layout.js` ligne 393

```js
export function apply(saved) {
  try {
    const parsed = typeof saved === "string" ? JSON.parse(saved) : null;
    if (parsed && typeof parsed === "object") {
      state.desk = DESKS.includes(parsed.desk) ? parsed.desk : "A";
      state.desks = {};
      for (const d of DESKS) if (parsed.desks?.[d]) state.desks[d] = normalize(parsed.desks[d]);
    }
  } catch {
    state = { desk: "A", desks: {} };
  }
  render();
…
```

### [UI-172] Ligne de la file

Numéro, titre avec son origine (grille, demande), artiste, durée et boutons : charger sur A ou B, renvoyer en playlist, retirer.

`app/ui/js/queue.js` ligne 12

```js
function queueRow(i) {
  const e = S.upnext[i];
  const row = document.createElement("div");
  row.className = "row row-grid" + (e.error ? " error" : "") + (i === 0 ? " next-up" : "");
  row.dataset.id = e.id;
  row.dataset.index = i;
  row.title = e.error ? `${e.path}\n${e.error}` : e.path;
  row.innerHTML = `
    <span class="num">${i + 1}</span>
    <span class="title"></span>
    <span class="artist muted"></span>
    <span class="dur">${e.duration != null ? fmt(e.duration) : "--:--"}</span>
…
```

### [UI-173] Affichage de la file

Met à jour la liste, le nombre de titres, la durée totale et l'aide quand la file est vide.

`app/ui/js/queue.js` ligne 52

```js
export function renderQueue(payload) {
  S.upnext = payload.entries;
  view.setCount(S.upnext.length);
  view.refresh();
  const n = S.upnext.length;
  $("#queue-info").textContent = n === 0 ? "vide" : `${n} titre${n > 1 ? "s" : ""} · ${fmt(payload.total || 0)}`;
  $("#queue-empty").classList.toggle("hidden", n > 0);
}
```

### [UI-174] Actions proposées

Antenne, bureaux et emplacements 1 à 12 de la page de pads ; les pads et jingles s'y ajoutent.

`app/ui/js/shortcuts.js` ligne 21

```js
const ACTIONS = [
  ["Antenne", [
    ["ptt", "Parler (maintenir)"],
    ["lock", "Verrou du micro"],
    ["fade", "Fondu vers l'autre platine"],
    ["automix", "Auto-mix marche / arrêt"],
    ["deck:A:play", "Platine A : lecture"],
    ["deck:A:pause", "Platine A : pause"],
    ["deck:B:play", "Platine B : lecture"],
    ["deck:B:pause", "Platine B : pause"],
    ["stop_sfx", "Couper tous les sons"],
  ]],
…
```

### [UI-175] Lecture d'une combinaison

Combinaison en touches physiques et libellé lisible (lettre de ton clavier, Ctrl, Alt, Maj, Super, Pavé, Espace, flèches).

`app/ui/js/shortcuts.js` ligne 58

```js
function keyName(e) {
  const c = e.code;
  if (/^Key[A-Z]$/.test(c)) return /^[a-z]$/i.test(e.key) ? e.key.toUpperCase() : c.slice(3);
  if (/^Digit\d$/.test(c)) return c.slice(5);
  if (/^Numpad/.test(c)) return `Pavé ${c.slice(6)}`;
  if (c === "Space") return "Espace";
  if (/^Arrow/.test(c)) return { ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→" }[c];
  return c;
}
```

### [UI-176] Libellé d'un raccourci

Touche affichée sur un pad : son raccourci propre, sinon celui de son emplacement dans la page affichée.

`app/ui/js/shortcuts.js` ligne 82

```js
export function keyLabel(action) {
  const b = bindings.find((x) => x.action === action);
  return b ? b.label : "";
}
```

### [UI-177] Exécution d'une action

Pad, emplacement, jingle, parler, verrou, fondu, auto-mix, lecture/pause des platines, couper les sons, changement de bureau, commandes OBS / LENS (stream, enregistrement, pause, replay, capture, scènes 1 à 9) ; partagée par le clavier et le MIDI.

`app/ui/js/shortcuts.js` ligne 92

```js
export function run(action, pressed) {
  if (action === "ptt") return pressed ? pttDown() : pttUp();
  let m;
  if (!pressed) {
    if ((m = /^slot:(\d+)$/.exec(action))) releasePad(currentPage() * PADS_PER_PAGE + Number(m[1]) - 1);
    else if ((m = /^pad:(\d+)$/.exec(action))) releasePad(Number(m[1]));
    return;
  }
  const click = (sel) => {
    const el = $(sel);
    if (el && !el.disabled) el.click();
  };
…
```

### [UI-178] Raccourcis en vigueur

Remplace la liste, prévient les pads et rafraîchit l'onglet s'il est ouvert ; enregistrement côté application.

`app/ui/js/shortcuts.js` ligne 121

```js
export function setBindings(list) {
  bindings = Array.isArray(list) ? list : [];
  document.dispatchEvent(new CustomEvent("blast:shortcuts"));
  if (settingsOpen()) renderShortcuts();
}
```

### [UI-179] Affecter une touche

Une combinaison n'appartient qu'à une action : elle est retirée de l'ancienne avec un avertissement ; l'option globale est conservée.

`app/ui/js/shortcuts.js` ligne 140

```js
function bind(action, combo) {
  const prev = bindings.find((b) => b.action !== action && matches(b, combo));
  if (prev) {
    toast("warn", `${combo.label} retiré de « ${actionTitle(prev.action)} ».`);
    bindings = bindings.filter((b) => b !== prev);
  }
  const old = bindings.find((b) => b.action === action);
  bindings = bindings.filter((b) => b.action !== action);
  bindings.push({ action, code: combo.code, label: combo.label, global: !!old && old.global });
  persist();
}
```

### [UI-180] Capture d'une touche

Attend la prochaine combinaison ; Échap annule, Retour arrière ou Suppr efface.

`app/ui/js/shortcuts.js` ligne 169

```js
export function startCapture(action, reveal = false) {
  capturing = action;
  renderShortcuts();
  const row = document.querySelector(`#shortcut-list [data-action="${CSS.escape(action)}"]`);
  if (row && reveal) row.scrollIntoView({ block: "center" });
}
```

### [UI-181] Affichage des raccourcis

Sections, lignes et avertissements (Wayland, raccourcis globaux refusés).

`app/ui/js/shortcuts.js` ligne 199

```js
export function renderShortcuts() {
  const box = $("#shortcut-list");
  if (!box) return;
  box.innerHTML = "";
  for (const [title, list] of sections()) {
    const h = document.createElement("h4");
    h.className = "sc-section";
    h.textContent = title;
    box.append(h);
    if (!list.length) {
      const p = document.createElement("p");
      p.className = "muted sc-empty";
…
```

### [UI-182] Jingles pour les raccourcis

Liste des jingles et lancement d'un jingle par son chemin, stable même si le dossier change.

`app/ui/js/jingles.js` ligne 44

```js
export const jingleList = () => view.items;
```

### [UI-183] Curseurs de dynamique de voix

Seuil de porte et dose de compression, grisés tant que le réglage automatique est coché.

`app/ui/js/voice.js` ligne 16

```js
const DYN = [
  ["#gate-db", "gate_db", (v) => (v <= -80 ? "Arrêt" : `${v} dB`)],
```

### [UI-184] Liste des presets de voix

Presets fournis puis groupe « Mes presets ».

`app/ui/js/voice.js` ligne 97

```js
function fillPresets() {
  const sel = $("#voice-preset");
  sel.innerHTML = "";
  for (const [id, label] of basePresets) sel.append(new Option(label, id));
  const mine = voice.custom_presets || [];
  if (mine.length) {
    const g = document.createElement("optgroup");
    g.label = "Mes presets";
    for (const p of mine) g.append(new Option(p.name, PERSO + p.name));
    sel.append(g);
  }
  sel.value = voice.preset;
…
```

### [UI-185] Choix d'un preset de voix

Un preset perso recopie son égaliseur et sa dynamique dans les curseurs.

`app/ui/js/voice.js` ligne 113

```js
function choosePreset(id) {
  edit((v) => {
    v.preset = id;
    const p = id.startsWith(PERSO) && (v.custom_presets || []).find((x) => PERSO + x.name === id);
    if (p) for (const k of ["low_db", "mid_db", "high_db", "highpass", "dyn_auto", "gate_db", "comp_amount"]) v[k] = p[k];
  });
  applyVoice(voice);
}
```

### [UI-186] Enregistrer un preset de voix

Champ de nom en ligne, enregistrement des réglages actuels, remplacement si le nom existe.

`app/ui/js/voice.js` ligne 123

```js
function savePreset() {
  const box = $(".vfx-presets");
  if (box.querySelector("input")) return;
  const input = document.createElement("input");
  input.className = "vfx-name";
  input.placeholder = "Nom du preset";
  input.maxLength = 40;
  const ok = document.createElement("button");
  ok.type = "button";
  ok.className = "btn accent small";
  ok.textContent = "OK";
  const done = () => {
…
```

### [UI-187] Pad maintenu

Arrête un pad en mode maintenu quand on le relâche.

`app/ui/js/pads.js` ligne 76

```js
export function releasePad(index) {
  if (padAt(index)) send({ type: "pad_release", index });
}
```

### [UI-188] Style d'un pad

Enregistre le mode et la couleur choisis dans le menu du pad.

`app/ui/js/pads.js` ligne 83

```js
function setStyle(change) {
  const p = padAt(menuPad);
  if (!p) return;
  const next = { mode: p.mode || "normal", color: p.color || "", ...change };
  invoke("save_pad_style", { index: p.index, mode: next.mode, color: next.color }).catch((e) => toast("error", String(e)));
  $$("#pad-mode button").forEach((b) => b.classList.toggle("active", b.dataset.mode === next.mode));
  $$("#pad-colors button").forEach((b) => b.classList.toggle("active", b.dataset.color === next.color));
}
```

### [UI-189] Égalisation dans les réglages audio

Remplit et envoie la case EBU R128 et le niveau visé.

`app/ui/js/settings.js` ligne 177

```js
const af = $("#audio-form").elements;
```

### [UI-190] État du menu déroulant

Menu ouvert, liste déroulante d'origine et option survolée.

`app/ui/js/selectmenu.js` ligne 1

```js
let menu = null;
```

### [UI-191] Options du menu

Options actives et survol, qui suit la souris et le clavier.

`app/ui/js/selectmenu.js` ligne 7

```js
function items() {
  return menu ? [...menu.querySelectorAll(".select-item:not(.disabled)")] : [];
}
```

### [UI-192] Fermer le menu

Retire le menu et rend le focus à la liste si besoin.

`app/ui/js/selectmenu.js` ligne 20

```js
function close(refocus = true) {
  if (!menu) return;
  menu.remove();
  menu = null;
  if (refocus && owner) owner.focus({ preventScroll: true });
  owner?.classList.remove("open");
  if (hint) hint.el.title = hint.text;
  hint = null;
  owner = null;
  active = -1;
}
```

### [UI-193] Choisir une option

Change la valeur de la liste et envoie les événements input et change, comme une liste native.

`app/ui/js/selectmenu.js` ligne 33

```js
function choose(value) {
  const sel = owner;
  close();
  if (!sel || sel.value === value) return;
  sel.value = value;
  sel.dispatchEvent(new Event("input", { bubbles: true }));
  sel.dispatchEvent(new Event("change", { bubbles: true }));
}
```

### [UI-194] Ligne d'option

Option avec sa valeur, cochée si choisie, grisée si désactivée.

`app/ui/js/selectmenu.js` ligne 43

```js
function addOption(parent, opt) {
  const b = document.createElement("div");
  b.className = "select-item";
  b.setAttribute("role", "option");
  b.textContent = opt.textContent;
  b.dataset.value = opt.value;
  if (opt.disabled) b.classList.add("disabled");
  if (opt.selected) {
    b.classList.add("selected");
    b.setAttribute("aria-selected", "true");
  }
  parent.append(b);
…
```

### [UI-195] Ouvrir le menu

Construit le menu sous la liste (au-dessus s'il manque de place), groupes compris, et le garde dans la fenêtre.

`app/ui/js/selectmenu.js` ligne 58

```js
function open(sel) {
  close(false);
  owner = sel;
  sel.classList.add("open");
  const titled = sel.closest("[title]");
  if (titled) {
    hint = { el: titled, text: titled.title };
    titled.removeAttribute("title");
  }
  menu = document.createElement("div");
  menu.className = "select-menu";
  menu.setAttribute("role", "listbox");
…
```

### [UI-196] Liste remplaçable

Liste simple, active et non multiple.

`app/ui/js/selectmenu.js` ligne 110

```js
function usable(sel) {
  return sel instanceof HTMLSelectElement && !sel.multiple && !sel.disabled && sel.size <= 1;
}
```

### [UI-197] Menus déroulants de BLAST

Remplace le menu natif de toutes les listes (il ne peut pas recevoir le verre dépoli) : clic, Espace, Entrée, F4 ou Alt+flèche pour ouvrir, flèches, Début, Fin, Entrée, Échap ; se ferme au clic ailleurs, au défilement, au redimensionnement et quand la fenêtre perd le focus.

`app/ui/js/selectmenu.js` ligne 115

```js
export function init() {
  document.addEventListener("mousedown", (e) => {
    if (menu && !menu.contains(e.target)) {
      const same = e.target === owner;
      close(false);
      if (same) {
        e.preventDefault();
        return;
      }
    }
    if (e.button === 0 && usable(e.target)) {
      e.preventDefault();
…
```

### [UI-198] Port selon le logiciel

Passe le port de 4455 à 4456 (ou l'inverse) quand on change de logiciel, sauf port personnalisé.

`app/ui/js/settings.js` ligne 453

```js
const auraForm = $("#aura-form").elements;
```

### [UI-199] Remplir Antenne FM

Remplit le formulaire depuis les réglages.

`app/ui/js/antenna.js` ligne 6

```js
export function fillAntenna(view) {
  const f = $("#antenna-form");
  const { transmitter_device, ...rest } = view.antenna;
  fillForm(f, { ...rest, silence_file: view.antenna.silence_file || "", rds_baud: String(view.antenna.rds_baud) });
  const others = view.devices.filter((d) => d !== view.audio.device && d !== view.audio.cue_device);
  if (transmitter_device && !others.includes(transmitter_device)) others.unshift(transmitter_device);
  fillDevices(f.elements.transmitter_device, others, null, "Aucune (pas de sortie émetteur)", transmitter_device);
  toggleFields();
  showTransmitter();
}
```

### [UI-200] Valeurs Antenne FM

Lit le formulaire et type les nombres.

`app/ui/js/antenna.js` ligne 18

```js
function antennaValues() {
  const v = formValues($("#antenna-form"));
  return {
    antenna: {
      ...v,
      silence_file: v.silence_file.trim() || null,
      transmitter_device: v.transmitter_device || null,
      rds_baud: Number(v.rds_baud),
      rds_port: v.rds_port | 0,
      silence_secs: v.silence_secs | 0,
    },
  };
…
```

### [UI-201] Champs selon le choix

Montre les champs réseau ou série, et le secours seulement si l'action le demande.

`app/ui/js/antenna.js` ligne 33

```js
function toggleFields() {
  const f = $("#antenna-form").elements;
  $$("#antenna-form [data-rds]").forEach((el) => el.classList.toggle("hidden", el.dataset.rds !== f.rds_link.value));
  $$("#antenna-form [data-silence]").forEach((el) => el.classList.toggle("hidden", el.dataset.silence !== f.silence_action.value));
}
```

### [UI-202] Pastilles Antenne FM

Affiche l'état du silence (secondes écoulées) et du RDS, détail en infobulle.

`app/ui/js/antenna.js` ligne 40

```js
const SILENCE = { watching: ["Silence : surveillé", ""], silent: ["Silence", "warn"], alarm: ["SILENCE", "bad"] };
```

### [UI-203] Onglet Antenne FM

Enregistrer, tester le RDS, choisir le secours ; un clic sur une pastille ouvre l'onglet.

`app/ui/js/antenna.js` ligne 77

```js
export function init() {
  const form = $("#antenna-form");
  form.addEventListener("change", toggleFields);
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    saveForm("#antenna-result", () => invoke("save_antenna", antennaValues()));
  });
  $("#antenna-test").addEventListener("click", () =>
    testForm("#antenna-result", "Envoi au codeur…", () => invoke("test_rds", antennaValues())));
  $("#antenna-pick").addEventListener("click", async () => {
    const file = await T.dialog.open({
      multiple: false,
…
```

### [UI-204] Faders et potards

Actions continues (volumes, crossfader, niveaux) et curseur qu'elles pilotent.

`app/ui/js/midi.js` ligne 11

```js
const CONTINUOUS = [
  ["fader:A", "Volume platine A", '.deck[data-deck="A"] .deck-vol'],
  ["fader:B", "Volume platine B", '.deck[data-deck="B"] .deck-vol'],
  ["xfader", "Crossfader", "#crossfader"],
  ["level:mic", "Niveau du micro", "#mic-gain"],
  ["level:music", "Niveau de la musique (Voice FX)", "#music-gain"],
  ["level:sfx", "Volume des sons", "#sfx-vol"],
  ["level:jingle", "Volume des jingles", "#jingle-vol"],
];
```

### [UI-205] Actions MIDI

Faders et potards puis les actions des raccourcis clavier.

`app/ui/js/midi.js` ligne 26

```js
function allSections() {
  return [["Faders et potards", CONTINUOUS.map(([a, t]) => [a, t])], ...sections()];
}
```

### [UI-206] Déplacer un curseur

Ramène la valeur 0–127 sur la plage du curseur, envoie input aussitôt et change 0,4 s après le dernier mouvement (pour ne pas enregistrer à chaque cran).

`app/ui/js/midi.js` ligne 36

```js
function moveSlider(sel, value) {
  const el = $(sel);
  if (!el || el.disabled) return;
  const min = Number(el.min), max = Number(el.max), step = Number(el.step) || 1;
  const v = min + ((max - min) * value) / 127;
  el.value = String(Math.round(v / step) * step);
  el.dispatchEvent(new Event("input", { bubbles: true }));
  clearTimeout(changeTimers.get(sel));
  changeTimers.set(sel, setTimeout(() => el.dispatchEvent(new Event("change", { bubbles: true })), 400));
}
```

### [UI-207] Message reçu

En apprentissage, lie le contrôle ; sinon un CC déplace un curseur, une note (ou un CC qui passe 64) déclenche l'action, relâchement compris pour Parler et les pads.

`app/ui/js/midi.js` ligne 48

```js
function onMessage(m) {
  if (learning) {
    if (m.kind === "note" && m.value === 0) return;
    learn(learning, m);
    return;
  }
  const b = cfg.bindings.find((x) => keyOf(x) === keyOf(m));
  if (!b) return;
  if (SLIDER[b.action]) {
    if (m.kind === "cc") moveSlider(SLIDER[b.action], m.value);
    return;
  }
…
```

### [UI-208] Apprendre

Lie le contrôle reçu à l'action, retire son ancienne liaison et prévient s'il servait ailleurs.

`app/ui/js/midi.js` ligne 71

```js
function learn(action, m) {
  learning = null;
  const key = keyOf(m);
  const prev = cfg.bindings.find((b) => keyOf(b) === key && b.action !== action);
  if (prev) toast("warn", `${label(prev)} retiré de « ${titleOf(prev.action)} ».`);
  cfg.bindings = cfg.bindings.filter((b) => b.action !== action && keyOf(b) !== key);
  cfg.bindings.push({ action, kind: m.kind, channel: m.channel, number: m.number });
  save();
}
```

### [UI-209] Voyants

Allume le voyant des boutons liés à la lecture, au micro ouvert, à l'auto-mix, au stream et à l'enregistrement OBS / LENS ; n'envoie que les changements.

`app/ui/js/midi.js` ligne 102

```js
function ledStates() {
  const st = S.state;
  if (!st) return {};
  const playing = (i) => st.decks[i] && st.decks[i].state === "playing";
  const mic = !!(st.mic && st.mic.open);
  return {
    "deck:A:play": playing(0),
    "deck:B:play": playing(1),
    "deck:A:pause": st.decks[0] && st.decks[0].state === "paused",
    "deck:B:pause": st.decks[1] && st.decks[1].state === "paused",
    ptt: mic,
    lock: mic,
…
```

### [UI-210] Listes d'appareils

Remplit entrée et sortie, garde un appareil débranché visible.

`app/ui/js/midi.js` ligne 137

```js
function fillPorts(sel, list, current, none) {
  sel.innerHTML = "";
  const names = [...list];
  if (current && !names.includes(current)) names.unshift(current);
  sel.append(new Option(none, ""));
  for (const n of names) sel.append(new Option(n === current && !list.includes(n) ? `${n} (débranché)` : n, n));
  sel.value = current || "";
}
```

### [UI-211] Liste des liaisons

Une ligne par action : liaison actuelle, Apprendre, Retirer.

`app/ui/js/midi.js` ligne 159

```js
function render() {
  const box = $("#midi-list");
  if (!box || box.closest(".tab-page").classList.contains("hidden")) return;
  $("#midi-leds").checked = !!cfg.leds;
  box.innerHTML = "";
  for (const [title, list] of allSections()) {
    if (!list.length) continue;
    const h = document.createElement("h4");
    h.className = "sc-section";
    h.textContent = title;
    box.append(h);
    for (const [action, name] of list) {
…
```

### [UI-212] Réglages MIDI

Garde les liaisons reçues avec les réglages.

`app/ui/js/midi.js` ligne 206

```js
export function applySettings(view) {
  if (view.midi) cfg = view.midi;
}
```

### [UI-213] Studio MIDI

Écoute le contrôleur, enregistre les choix, rafraîchit la liste quand l'onglet s'ouvre.

`app/ui/js/midi.js` ligne 211

```js
export async function init() {
  await listen("blast://midi", (e) => onMessage(e.payload));
  document.addEventListener("blast:settings-tab", (e) => {
    learning = null;
    if (e.detail === "studio") {
      refreshPorts();
      render();
    }
  });
  const pick = () => {
    cfg.input = $("#midi-input").value || null;
    cfg.output = $("#midi-output").value || null;
…
```

### [UI-214] Serveur gérable

Serveur local, ou distant avec une connexion SSH.

`app/ui/js/icecast.js` ligne 63

```js
const manageable = (s) => !!s && (!s.remote || !!(s.ssh && s.ssh.host));
```

### [UI-215] Réglages SSH

Lit les champs SSH, teste la connexion, choisit la clé privée.

`app/ui/js/icecast.js` ligne 760

```js
function sshValues() {
  const f = $("#ice-profile-form").elements;
  return {
    host: f.ssh_host.value.trim(),
    port: Number(f.ssh_port.value) || 22,
    user: f.ssh_user.value.trim(),
    key: f.ssh_key.value.trim() || null,
    config_path: f.ssh_config_path.value.trim(),
    service: f.ssh_service.value.trim(),
    log_dir: f.ssh_log_dir.value.trim(),
    sudo: f.ssh_sudo.checked,
  };
…
```

### [UI-216] État de la sortie émetteur

Affiche la sortie émetteur en service ou son erreur.

`app/ui/js/antenna.js` ligne 44

```js
function showTransmitter() {
  const el = $("#transmitter-status");
  if (!el || !lastView) return;
  el.textContent = lastView.transmitter_error
    ? `Erreur : ${lastView.transmitter_error}`
    : lastView.transmitter
      ? `En service : ${lastView.transmitter}.`
      : "";
  el.className = lastView.transmitter_error ? "bad" : "";
}
```

### [UI-217] Débits du format

Propose les débits du format choisi en gardant le plus proche de l'ancien ; Opus et Vorbis grisés hors Icecast.

`app/ui/js/settings.js` ligne 59

```js
function fillBitrates(wanted) {
  const f = $("#out-form").elements;
  const list = BITRATES[f.codec.value] || BITRATES.mp3;
  const cur = Number(wanted ?? f.bitrate.value) || 128;
  f.bitrate.innerHTML = "";
  for (const b of list) f.bitrate.append(new Option(`${b} kb/s`, String(b)));
  const best = list.reduce((a, b) => (Math.abs(b - cur) < Math.abs(a - cur) ? b : a), list[0]);
  f.bitrate.value = String(best);
}
```

### [UI-218] Commandes OBS / LENS

Stream, enregistrement, pause, replay, capture et scènes 1 à 9 proposés aux raccourcis et au MIDI.

`app/ui/js/shortcuts.js` ligne 40

```js
["OBS / LENS", [
  ["obs:stream", "Stream : lancer / arrêter"],
  ["obs:record", "Enregistrement : lancer / arrêter"],
  ["obs:record_pause", "Enregistrement : pause"],
  ["obs:replay", "Sauver le replay"],
  ["obs:snap", "Capture d'écran"],
  ...Array.from({ length: 9 }, (_, i) => [`obs:scene:${i + 1}`, `Scène ${i + 1} (dans l'ordre de l'onglet AURA)`]),
```

### [UI-219] État OBS / LENS

Dernier état reçu (scènes, stream, enregistrement), pour les raccourcis et les voyants MIDI.

`app/ui/js/obs.js` ligne 105

```js
export function obsState() {
  return obs;
}
```

### [UI-220] Sortie OBS / LENS

Remplit la liste des sorties (hors principale et casque) et affiche l'état de la sortie ouverte.

`app/ui/js/settings.js` ligne 159

```js
const af2 = $("#audio-form").elements;
```

### [UI-221] Onde en cache

Crêtes déjà reçues par platine, avec la clé du chargement pour ne les redemander qu'au changement de titre.

`app/ui/js/decks.js` ligne 67

```js
const wave = { A: { key: undefined, peaks: null, tries: 0 }, B: { key: undefined, peaks: null, tries: 0 } };
```

### [UI-222] Chargement de l'onde

Demande les crêtes quand la vue annonce une onde prête ; si la réponse est vide, la redemande au rendu suivant.

`app/ui/js/decks.js` ligne 70

```js
function loadWave(id, el, d) {
  const w = wave[id];
  const key = d.wave ?? null;
  if (w.key === key) return;
  w.key = key;
  w.peaks = null;
  $(".progress", el).classList.remove("has-wave");
  if (key === null) return;
  invoke("deck_wave", { deck: id })
    .then((buf) => {
      if (w.key !== key) return;
      const peaks = new Uint8Array(buf);
…
```

### [UI-223] Dessin de l'onde

Dessine les crêtes en barres symétriques, partie jouée à la couleur de la platine, reste estompé, à la densité de l'écran.

`app/ui/js/decks.js` ligne 94

```js
function drawWave(id, el, ratio) {
  const peaks = wave[id].peaks;
  if (!peaks) return;
  const cv = $(".wave", el);
  const dpr = window.devicePixelRatio || 1;
  const w = Math.max(1, Math.round(cv.clientWidth * dpr));
  const h = Math.max(1, Math.round(cv.clientHeight * dpr));
  if (cv.width !== w) cv.width = w;
  if (cv.height !== h) cv.height = h;
  const ctx = cv.getContext("2d");
  const css = getComputedStyle(el);
  const played = css.getPropertyValue("--deck-color").trim() || "#888";
…
```

### [UI-224] Durée en minutes:secondes

Affiche une durée en secondes sous la forme m:ss pour les champs de durée d'une catégorie.

`app/ui/js/rotation.js` ligne 69

```js
function mmss(s) {
  if (!(s > 0)) return "";
  const m = Math.floor(s / 60);
  return `${m}:${String(Math.round(s % 60)).padStart(2, "0")}`;
}
```

### [UI-225] Lecture d'une durée

Lit « 3:30 » ou « 3 » (minutes) et rend des secondes, ou rien si le champ est vide ou invalide.

`app/ui/js/rotation.js` ligne 76

```js
function secs(v) {
  const t = String(v || "").trim();
  if (!t) return null;
  const parts = t.split(":").map(Number);
  if (parts.some((p) => !Number.isFinite(p) || p < 0)) return null;
  const s = parts.length === 1 ? parts[0] * 60 : parts[0] * 60 + parts[1];
  return s > 0 ? s : null;
}
```

### [UI-226] Voix dans la file

Reconnaît une voix à son dossier VOIX pour lui donner l'étiquette « Voix ».

`app/ui/js/queue.js` ligne 8

```js
const isVoice = (path) => /[\\/]voix[\\/][^\\/]+$/i.test(path || "");
```

### [UI-227] État de l'enregistrement

Compteur et bouton Stop pendant l'enregistrement d'une voix, bouton d'annulation visible.

`app/ui/js/queue.js` ligne 62

```js
export function renderVoiceRec(st) {
  const btn = $("#voice-rec");
  const rec = st.voice_rec;
  const on = rec != null;
  btn.classList.toggle("recording", on);
  btn.lastChild.textContent = on ? ` ${fmt(Math.floor(rec))} · Stop` : " Voix";
  btn.title = on ? "Arrêter et placer la voix en tête de la file" : btn.dataset.idle;
  $("#voice-cancel").hidden = !on;
}
```

### [UI-228] Encadré heure pile

Active ou grise le choix du jingle selon la case « Démarrer à l'heure pile ».

`app/ui/js/rotation.js` ligne 372

```js
function syncHourBox(form) {
  $(".hour-box", form).classList.toggle("on", form.elements.on_hour.checked);
}
```

### [UI-229] Choix du jingle de l'heure

Ouvre le sélecteur de fichier audio et reporte le chemin dans le formulaire.

`app/ui/js/rotation.js` ligne 377

```js
async function pickHourJingle(form) {
  const [f] = await pickAudio(false, "Jingle de l'heure pile");
  if (!f) return;
  form.elements.hour_jingle.value = f;
  form.dispatchEvent(new Event("input", { bubbles: true }));
}
```

### [UI-230] Enregistrement des réglages de voice tracking

Vérifie que le dossier choisi s'appelle VOIX, puis enregistre les avances et le dossier.

`app/ui/js/settings.js` ligne 520

```js
$("#voicetrack-form").addEventListener("submit", (e) => {
  e.preventDefault();
  const v = formValues($("#voicetrack-form"));
  const dir = v.dir.trim();
  if (dir && !/(^|[\\/])voix[\\/]?$/i.test(dir)) {
    setResult("#voicetrack-result", "err", "Le dossier doit s'appeler VOIX : BLAST reconnaît les voix à leur dossier.");
    return;
  }
  saveForm("#voicetrack-result", () => invoke("save_voicetrack", { voicetrack: { lead_s: v.lead_s, next_s: v.next_s, dir: dir || null } }));
});
```

### [UI-231] Ligne ciblée

Chemin du titre visé par le menu Type ouvert.

`app/ui/js/kindmenu.js` ligne 3

```js
let target = null;
```

### [UI-232] Ligne avec menu Type

Marque une ligne avec son chemin et son type pour le menu du clic droit ; les voix en sont exclues.

`app/ui/js/kindmenu.js` ligne 6

```js
export function tagRow(row, path, kind) {
  if (!path || /[\\/]voix[\\/][^\\/]+$/i.test(path)) return;
  row.dataset.kindPath = path;
  row.dataset.kindNow = kind || "morceau";
}
```

### [UI-233] Ouverture du menu Type

Coche le type actuel et place le menu sous le pointeur sans sortir de la fenêtre.

`app/ui/js/kindmenu.js` ligne 13

```js
function open(e, row) {
  target = row.dataset.kindPath;
  const now = row.dataset.kindNow;
  const m = $("#kind-menu");
  m.querySelectorAll("[data-kind]").forEach((b) => {
    const on = b.dataset.kind === now;
    b.classList.toggle("on", on);
    b.setAttribute("aria-pressed", on ? "true" : "false");
  });
  m.classList.remove("hidden");
  const w = m.offsetWidth;
  const h = m.offsetHeight;
…
```

### [UI-234] Formulaire de la base

Bascule SQLite / MariaDB, lecture du formulaire et affichage de l'état de la base en service.

`app/ui/js/settings.js` ligne 249

```js
function setBackend(backend) {
  const form = $("#database-form");
  form.dataset.backend = backend;
  $$("#db-backend [data-backend]").forEach((b) => b.classList.toggle("active", b.dataset.backend === backend));
}
```

### [UI-235] Actions de la base

Test de connexion, copie vers MariaDB, affichage et copie du script SQL, enregistrement.

`app/ui/js/settings.js` ligne 491

```js
$$("#db-backend [data-backend]").forEach((b) =>
  b.addEventListener("click", () => setBackend(b.dataset.backend)),
);
```

### [UI-236] Réinitialisation de la fenêtre

Appelle reset_window et affiche le résultat.

`app/ui/js/appearance.js` ligne 112

```js
$("#window-reset").addEventListener("click", () =>
  invoke("reset_window")
    .then(() => setResult("#window-reset-result", "ok", "Taille par défaut, fenêtre centrée."))
    .catch((err) => setResult("#window-reset-result", "err", String(err))),
);
```

### [UI-237] Option entrée virtuelle

Ajoute l'entrée virtuelle en tête des choix de la sortie OBS / LENS quand le système la permet, et affiche l'aide adaptée.

`app/ui/js/settings.js` ligne 165

```js
if (view.virtual_mic || view.audio.obs_device === VIRTUAL) {
  const opt = document.createElement("option");
  opt.value = VIRTUAL;
  opt.textContent = "Entrée virtuelle « BLAST — antenne » (créée par BLAST)";
  af2.obs_device.insertBefore(opt, af2.obs_device.options[1] || null);
  if (view.audio.obs_device === VIRTUAL) af2.obs_device.value = VIRTUAL;
}
```

### [UI-238] Valeur entrée virtuelle

Valeur du choix « entrée virtuelle » dans le formulaire audio.

`app/ui/js/settings.js` ligne 3

```js
const VIRTUAL = "@virtuel";
```

### [UI-239] Formulaire du son vers LENS

Bascule Ce PC / Réseau local avec le format correspondant, et remplissage depuis les réglages.

`app/ui/js/settings.js` ligne 216

```js
const AURA_FORMAT = { local: "Brut 32 bits flottant (sans perte)", network: "PCM 16 bits, environ 1,5 Mb/s" };
```

### [UI-240] État du son vers LENS

Affiche à chaque état si LENS est connecté, attendu ou si le serveur est en erreur.

`app/ui/js/settings.js` ligne 231

```js
export function renderAuraAudio(st) {
  const el = $("#aura-audio-status");
  const a = st.aura_audio;
  el.classList.remove("ok", "err");
  if (!a) {
    el.textContent = "";
  } else if (a.client) {
    el.classList.add("ok");
    el.textContent = `LENS connecté (${a.client}).`;
  } else if (a.listening) {
    el.textContent = `En attente de LENS sur ${a.listening}.${a.error ? ` Dernier refus : ${a.error}` : ""}`;
  } else {
…
```

### [UI-241] Enregistrement du son vers LENS

Lit le formulaire et enregistre les réglages.

`app/ui/js/settings.js` ligne 480

```js
$$("#aura-audio-mode [data-mode]").forEach((b) =>
  b.addEventListener("click", () => setAuraMode(b.dataset.mode)),
);
```

### [UI-242] Raccourcis du blind test

Les quatre commandes de jeu, disponibles au clavier et en MIDI.

`app/ui/js/shortcuts.js` ligne 49

```js
  ["Blind test", [
    ["blind:start", "Lancer"],
    ["blind:reveal", "Révéler maintenant"],
    ["blind:next", "Extrait suivant"],
    ["blind:stop", "Arrêter"],
  ]],
];
```

### [UI-243] Libellés des phases

Textes affichés pour chaque phase d'une manche.

`app/ui/js/blindtest.js` ligne 3

```js
const PHASE = {
  arret: "Arrêté",
  chargement: "Chargement de l'extrait…",
  extrait: "Extrait en cours",
  attente: "Attente de la réponse",
  reponse: "Réponse donnée",
};
```

### [UI-244] Lecture d'un départ

Lit « 1:05 » ou « 65 » en secondes ; vide ou « hasard » = au hasard.

`app/ui/js/blindtest.js` ligne 16

```js
function parseStart(v) {
  const t = String(v || "").trim().toLowerCase();
  if (!t || t === "hasard") return null;
  const parts = t.split(":").map(Number);
  if (parts.some((p) => !Number.isFinite(p) || p < 0)) return undefined;
  return parts.length === 1 ? parts[0] : parts[0] * 60 + parts[1];
}
```

### [UI-245] Ligne d'extrait

Numéro, artiste et titre, départ modifiable et bouton de retrait (sauf pour l'extrait en cours).

`app/ui/js/blindtest.js` ligne 25

```js
function row(item, i) {
  const r = document.createElement("div");
  r.className = "bt-row";
  if (view.running && view.idx === i) r.classList.add("now");
  else if (view.running && view.idx !== null && i < view.idx) r.classList.add("done");
  const num = document.createElement("span");
  num.className = "muted";
  num.textContent = i + 1;
  const name = document.createElement("span");
  name.className = "bt-name";
  const label = document.createElement("span");
  label.className = "ellipsis";
…
```

### [UI-246] Affichage du blind test

Liste, manche, temps, barre d'avancement, texte envoyé aux sorties et boutons actifs selon la phase.

`app/ui/js/blindtest.js` ligne 86

```js
export function render(v) {
  view = v;
  const rows = $("#bt-rows");
  rows.replaceChildren(...v.items.map(row));
  $("#bt-empty").hidden = v.items.length > 0;
  $("#bt-info").textContent = v.items.length ? `${v.items.length} extrait${v.items.length > 1 ? "s" : ""}` : "Glissez des titres ici";
  const manche = v.running && v.idx !== null ? `Manche ${v.idx + 1} / ${v.items.length} · ` : "";
  $("#bt-phase").textContent = manche + (PHASE[v.phase] || "");
  let time = "";
  let pct = 0;
  if (v.phase === "extrait") {
    time = `${fmt(Math.floor(v.elapsed))} / ${fmt(v.extract_s)}`;
…
```

### [UI-247] Réglages dans le panneau

Remplit le formulaire des réglages du blind test.

`app/ui/js/blindtest.js` ligne 125

```js
export function fill(s) {
  settings = s || {};
  fillForm($("#bt-form"), {
    extract_s: settings.extract_s ?? 25,
    reveal_delay_s: settings.reveal_delay_s ?? 15,
    mask: settings.mask || "Qui chante ?",
    mask_title: settings.mask_title || "Quel est ce titre ?",
    next_after_s: settings.next_after_s ?? "",
    wait_jingle: settings.wait_jingle || "",
  });
}
```

### [UI-248] Enregistrement des réglages

Lit le formulaire et enregistre ; un enchaînement vide signifie « à la main ».

`app/ui/js/blindtest.js` ligne 152

```js
$("#bt-form").addEventListener("submit", (e) => {
  e.preventDefault();
  const v = formValues($("#bt-form"));
  const next = String(v.next_after_s).trim();
  const blind_test = {
    extract_s: Number(v.extract_s) || 25,
    reveal_delay_s: Math.max(0, Number(v.reveal_delay_s) || 0),
    mask: v.mask,
    mask_title: v.mask_title,
    next_after_s: next === "" ? null : Number(next),
    wait_jingle: v.wait_jingle,
  };
…
```

### [UI-249] Choix artiste / titre

Bouton à deux positions par extrait, bloqué sur l'extrait en cours.

`app/ui/js/blindtest.js` ligne 49

```js
const guess = document.createElement("div");
```

### [UI-250] Pastille Eva

Affiche le dernier résultat d'envoi quand Eva est activée.

`app/ui/js/blindtest.js` ligne 114

```js
const eva = $("#bt-eva");
```

### [UI-251] Remplissage des réglages Eva

Remplit le formulaire ; la clé n'est jamais renvoyée à l'interface, seulement « enregistrée ».

`app/ui/js/settings.js` ligne 145

```js
const evaForm = $("#eva-form");
```

### [UI-252] Valeurs des réglages Eva

Adresse et clé du formulaire, pour l'enregistrement et le test.

`app/ui/js/settings.js` ligne 333

```js
function evaValues() {
  const v = formValues($("#eva-form"));
  return { eva: { enabled: v.enabled, url: v.url.trim() }, key: v.key.trim() || null };
}
```


## STY

Interface : feuille de style

### [STY-01] Variables, base et utilitaires

Valeurs par défaut des couleurs (remplacées par le thème), polices, champs et icônes.

`app/ui/style.css` ligne 1

```css
:root {
  --bg: #0A0A0A;
  --panel: #141414;
  --panel-alt: #1E1E1E;
  --border: #2A2A2A;
  --text: #FFFFFF;
  --text-muted: #9A9A9A;
  --accent: #FF1654;
  --accent-hover: #FF4A7A;
  --deck-a: #FF1654;
  --deck-b: #FFFFFF;
  --waveform: #E0E0E0;
…
```

### [STY-02] Boutons

Styles communs des boutons et variantes.

`app/ui/style.css` ligne 66

```css
.btn {
  -webkit-appearance: none;
  appearance: none;
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: var(--panel-alt);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 8px 14px;
  cursor: pointer;
  transition: background .12s, border-color .12s, color .12s;
…
```

### [STY-03] Barre du haut

Logo, ON AIR, DIFFUSER, OBS, horloge, thèmes, réglages et adaptation aux petites largeurs.

`app/ui/style.css` ligne 92

```css
.topbar {
  display: flex;
  align-items: center;
  gap: 18px;
  padding: 0 16px;
  background: var(--panel);
  border-bottom: 1px solid var(--border);
}
```

### [STY-04] Disposition générale

Grille des platines, du mixeur et de la partie basse.

`app/ui/style.css` ligne 198

```css
.layout {
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  gap: 12px;
  padding: 12px;
  min-height: 0;
}
```

### [STY-05] Platines

Cadres, effet Rainbow, temps, barre de progression et zone de fondu.

`app/ui/style.css` ligne 212

```css
@property --angle {
  syntax: "<angle>";
  initial-value: 0deg;
  inherits: false;
}
```

### [STY-06] Mixeur et vumètres

Crossfader, fondu, préréglage antenne, vumètres et témoin CLIP.

`app/ui/style.css` ligne 339

```css
.mixer {
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
```

### [STY-07] Playlist et historique

Outils de panneau, lignes, titres en attente, marqueurs de dépôt et historique.

`app/ui/style.css` ligne 391

```css
.panel.drop-target { box-shadow: inset 0 0 0 2px var(--accent); }
```

### [STY-08] Glisser-déposer

Étiquette qui suit le pointeur et curseur pendant le glisser.

`app/ui/style.css` ligne 556

```css
.drag-ghost {
  position: fixed;
  display: none;
  pointer-events: none;
  z-index: 30;
  padding: 6px 12px;
  border-radius: 8px;
  background: var(--accent);
  color: #fff;
  font-weight: 700;
  max-width: 320px;
  white-space: nowrap;
…
```

### [STY-09] Boîtes latérales

Cadre commun de Voice FX et de la Sound FX, onglets et listes de préréglages.

`app/ui/style.css` ligne 575

```css
.fx { background: var(--panel); border: 1px solid var(--border); border-radius: var(--radius); padding: 8px 12px; display: flex; flex-direction: column; gap: 6px; }
```

### [STY-10] Voice FX

VERROU, PARLER, ducking, vumètre micro, curseurs et égaliseur.

`app/ui/style.css` ligne 593

```css
.vfx-main { display: grid; grid-template-columns: 78px 1fr 60px; gap: 8px; height: 48px; }
```

### [STY-11] Sound FX

Grille de pads, état de lecture et menu de pad.

`app/ui/style.css` ligne 632

```css
.soundfx { flex: 1 0 196px; min-height: 196px; overflow: hidden; }
```

### [STY-12] Panneau OBS

Boutons matériels, scènes et sources audio.

`app/ui/style.css` ligne 674

```css
.obs-status { display: flex; align-items: center; gap: 8px; font-size: 12px; }
```

### [STY-13] Réglages

Fenêtre des réglages, onglets, formulaires, liste des sorties et onglet À propos.

`app/ui/style.css` ligne 702

```css
.about-head { display: flex; flex-direction: column; gap: 4px; }
```

### [STY-14] Notifications

Pile des notifications et notification de mise à jour.

`app/ui/style.css` ligne 898

```css
.toasts { position: fixed; right: 16px; bottom: 40px; display: flex; flex-direction: column; gap: 8px; z-index: 50; }
```

### [STY-15] Barre d'état

Sortie audio et résumé de la diffusion.

`app/ui/style.css` ligne 917

```css
.statusbar {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 0 14px;
  font-size: 12px;
  background: var(--panel);
  border-top: 1px solid var(--border);
}
```

### [STY-16] Masquage

Masque un élément quel que soit son style.

`app/ui/style.css` ligne 954

```css
.hidden { display: none !important; }
```

### [STY-17] Verre dépoli

Image de fond assombrie sous la page ; barre du haut, platines, mix, groupes de panneaux et menus translucides qui floutent ce qui est derrière eux (backdrop-filter).

`app/ui/style.css` ligne 928

```css
html.glass body {
  background:
    linear-gradient(rgba(0, 0, 0, var(--glass-dim)), rgba(0, 0, 0, var(--glass-dim))),
    var(--glass-backdrop) center / cover no-repeat fixed;
}
```

### [STY-18] Onglet Serveur Icecast

Mise en page de l'onglet dans les Réglages : liste des serveurs, en-tête, tuiles, graphique, tableaux, formulaires, journal et barre d'enregistrement.

`app/ui/style.css` ligne 807

```css
.tab-page.ice-tab { padding: 0; display: grid; grid-template-columns: 200px minmax(0, 1fr); overflow: hidden; }
```

### [STY-19] Bouton DIFFUSER et son détail

Bouton « + » accolé à DIFFUSER et panneau de détail des sorties.

`app/ui/style.css` ligne 142

```css
.cast-group { display: flex; align-items: stretch; }
```

### [STY-20] Chat

Pastille de messages non lus, état, messages, plateformes, badges, dons, annonces, champ d'envoi et cartes de demandes.

`app/ui/style.css` ligne 406

```css
.tab-badge { margin-left: 6px; min-width: 16px; padding: 0 5px; border-radius: 8px; background: var(--accent); color: #fff; font-size: 10px; font-weight: 800; letter-spacing: 0; line-height: 16px; display: inline-block; text-align: center; }
```

### [STY-21] Volume et niveau des platines

Ligne VOL sous les boutons d'une platine : curseur à la couleur de la platine, valeur et VU-mètre fin.

`app/ui/style.css` ligne 316

```css
.deck-level { display: grid; grid-template-columns: auto minmax(60px, 1fr) 62px minmax(80px, 1.2fr); align-items: center; gap: 8px; margin-top: 10px; }
```

### [STY-22] Pochette et format des platines

Vignette 60 px avec note de remplacement, ligne de format en police fixe, agrandissement plein écran.

`app/ui/style.css` ligne 957

```css
.deck-id { display: grid; grid-template-columns: 60px minmax(0, 1fr); gap: 12px; align-items: center; }
```

### [STY-23] Pitch des platines

Curseur aligné à droite des boutons ; valeur encadrée en orange quand le pitch n'est pas à 0 %.

`app/ui/style.css` ligne 996

```css
.deck-pitch { margin-left: auto; display: flex; align-items: center; gap: 8px; min-width: 0; flex: 0 1 210px; }
```

### [STY-24] Bouton CUE

Pastille dans l'en-tête de la platine, jaune quand la pré-écoute est active.

`app/ui/style.css` ligne 1014

```css
.deck-head .cue-btn {
  margin-left: auto;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 11px;
  font-weight: 800;
  letter-spacing: 1px;
  padding: 3px 9px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: var(--panel-alt);
…
```

### [STY-25] Bureaux et panneaux

Colonnes, groupes à onglets, séparateurs, repère de dépôt, boutons A/B/C et menu de disposition.

`app/ui/style.css` ligne 1035

```css
.dock { display: flex; min-height: 0; min-width: 0; }
```

### [STY-26] Panneaux étroits

Tableaux, outils et chat qui se resserrent selon la largeur de leur panneau.

`app/ui/style.css` ligne 1076

```css
.pg-body > .panel { container-type: inline-size; }
```

### [STY-27] Prochain titre

Repère du premier titre de la file À suivre.

`app/ui/style.css` ligne 1095

```css
#qrows .row.next-up { box-shadow: inset 3px 0 0 var(--accent); }
```

### [STY-28] Liste des raccourcis

Sections, lignes action / touche / global / effacer, touche en cours de capture, encadré d'avertissement.

`app/ui/style.css` ligne 1101

```css
.sc-list { display: flex; flex-direction: column; gap: 4px; }
```

### [STY-29] Presets de voix, segments et pastilles

Liste des presets, boutons segmentés, pastilles de couleur, symboles boucle et maintenu sur les pads, curseurs désactivés.

`app/ui/style.css` ligne 1113

```css
.vfx-presets { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 6px; }
```

### [STY-30] Menus déroulants

Menu des listes déroulantes dessiné par BLAST : coche sur l'option choisie, survol, groupes, verre dépoli en mode glassmorphisme.

`app/ui/style.css` ligne 1131

```css
.select-menu { position: fixed; z-index: 300; max-width: min(420px, 90vw); overflow-y: auto; padding: 4px; display: flex; flex-direction: column; gap: 1px; font-size: 12px; color: var(--text); background: var(--panel); border: 1px solid var(--border); border-radius: 8px; box-shadow: 0 10px 30px rgba(0, 0, 0, .45); outline: none; }
```

### [STY-31] Pastilles Antenne FM

Vert : connecté ; jaune : attention ; rouge clignotant : silence à l'antenne ou erreur.

`app/ui/style.css` ligne 1141

```css
.antenna-pill { font-size: 11px; padding: 2px 8px; border-radius: 10px; border: 1px solid var(--border); color: var(--text-muted); cursor: pointer; white-space: nowrap; }
```

### [STY-32] Liste MIDI

Colonnes de la liste des liaisons MIDI.

`app/ui/style.css` ligne 1149

```css
.midi-row { grid-template-columns: minmax(0, 1fr) 170px 96px 34px; }
```

### [STY-33] Style de l'onde

Canevas plein cadre, repli sur le remplissage sans onde, repère de fin audible en pointillé, bord pointillé de la zone de fondu.

`app/ui/style.css` ligne 303

```css
.progress .wave { position: absolute; inset: 0; width: 100%; height: 100%; }
```

### [STY-34] Style des voix

Étiquette « Voix » dans la file et bouton Voix clignotant pendant l'enregistrement.

`app/ui/style.css` ligne 539

```css
.kind-tag.voix { border-color: var(--accent); color: var(--accent); }
```

### [STY-35] Cadre de l'heure pile

Encadré du réglage d'heure pile ; le jingle est grisé tant que la case n'est pas cochée.

`app/ui/style.css` ligne 487

```css
.hour-box { display: flex; flex-direction: column; gap: 6px; padding: 10px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel-alt); }
```

### [STY-36] Style du menu Type et de la base

Coche du type actuel, couleurs de l'état de la base, cadre du script SQL, champs MariaDB masqués en SQLite.

`app/ui/style.css` ligne 494

```css
.kind-menu .btn { justify-content: space-between; text-align: left; }
```

### [STY-37] Style du son vers LENS

Espacement du choix de mode, aide réseau masquée en local, couleurs de l'état.

`app/ui/style.css` ligne 504

```css
#aura-audio-form .seg { margin: 4px 0 10px; }
```

### [STY-38] Style du panneau Blind test

Barre d'avancement, extrait en cours surligné, extraits joués estompés, réglages repliables.

`app/ui/style.css` ligne 509

```css
.bt-live { padding: 8px 10px; border-bottom: 1px solid var(--border); display: flex; flex-direction: column; gap: 6px; }
```

### [STY-39] Blind test : Eva

Choix artiste / titre par extrait, alertes, pastille Eva, aides des réglages.

`app/ui/style.css` ligne 527

```css
.bt-row { grid-template-columns: 24px 1fr 104px 62px 24px; }
```


## HTM

Interface : structure de la page

### [HTM-01] Icônes

Sprite des icônes SVG communes à Linux et Windows.

`app/ui/index.html` ligne 10

```html
<svg class="sprite" aria-hidden="true" style="position:absolute;width:0;height:0;overflow:hidden">
  <symbol id="i-play" viewBox="0 0 24 24"><path d="M7 4.5v15l12.5-7.5z"/></symbol>
  <symbol id="i-pause" viewBox="0 0 24 24"><rect x="5.5" y="4.5" width="4.5" height="15" rx="1.2"/><rect x="14" y="4.5" width="4.5" height="15" rx="1.2"/></symbol>
  <symbol id="i-stop" viewBox="0 0 24 24"><rect x="5.5" y="5.5" width="13" height="13" rx="2"/></symbol>
  <symbol id="i-eject" viewBox="0 0 24 24"><path d="M12 4.5l7.5 9h-15z"/><rect x="4.5" y="16" width="15" height="3.5" rx="1.2"/></symbol>
  <symbol id="i-next" viewBox="0 0 24 24"><path d="M3 5v14l7.5-7zM10.5 5v14l7.5-7z"/><rect x="18.5" y="5" width="2.8" height="14" rx="1"/></symbol>
```

### [HTM-02] Barre du haut

Logo, ON AIR, DIFFUSER, OBS, horloge, thème et réglages.

`app/ui/index.html` ligne 31

```html
<header class="topbar">
  <div class="brand">
    <img src="assets/icon.png" alt="" class="brand-icon">
    <span class="brand-name">BLAST</span>
    <span class="brand-sub">Broadcaster</span>
  </div>
```

### [HTM-03] Platine A

Titre, temps, progression et commandes de la platine A.

`app/ui/index.html` ligne 73

```html
<article class="deck" data-deck="A">
  <div class="deck-head">
    <span class="deck-label">PLATINE A</span>
```

### [HTM-04] Mixeur

Crossfader, fondu, auto-mix, préréglage antenne et vumètres.

`app/ui/index.html` ligne 128

```html
<section class="mixer">
  <div class="mixer-title">MIX</div>
  <div class="crossfader">
    <span class="xf-label a">A</span>
    <input id="crossfader" type="range" min="0" max="1000" value="0" data-detents="500" data-reset="off">
    <span class="xf-label b">B</span>
```

### [HTM-05] Platine B

Titre, temps, progression et commandes de la platine B.

`app/ui/index.html` ligne 154

```html
<article class="deck" data-deck="B">
  <div class="deck-head">
    <span class="deck-label">PLATINE B</span>
```

### [HTM-06] Panneau Playlist

Outils (ajout, mélange, M3U, vider), en-tête et lignes de la playlist, aide quand elle est vide.

`app/ui/index.html` ligne 216

```html
<section class="panel playlist" id="playlist" data-panel="playlist" data-title="Playlist">
  <div class="ptools">
    <span id="playlist-info" class="muted">0 titre</span>
    <div class="spacer"></div>
    <button id="add-files" class="btn small">+ Fichiers</button>
    <button id="add-folder" class="btn small">+ Dossier</button>
```

### [HTM-07] Voice FX

Préréglage de voix, VERROU, PARLER, ducking, curseurs et égaliseur.

`app/ui/index.html` ligne 353

```html
<section class="panel fx voicefx" id="voicefx" data-panel="voicefx" data-title="Voice FX" data-selfhead>
  <div class="fx-head ptools">
    <span class="fx-title" id="mic-name">VOICE FX</span>
    <label class="fx-select head-select" title="Effet appliqué à la voix"><select id="voice-preset"></select></label>
  </div>
  <div class="vfx-main">
```

### [HTM-08] Sound FX et AURA · OBS

Pads et panneau de pilotage d'OBS.

`app/ui/index.html` ligne 406

```html
<section class="panel fx soundfx" id="soundfx" data-panel="soundfx" data-title="Sound FX" data-selfhead>
  <div class="fx-tabs ptools">
    <button class="fx-tab active" data-fx="pads">SOUND FX</button>
    <button class="fx-tab" data-fx="jingles">JINGLES</button>
    <button class="fx-tab" data-fx="obs">AURA &middot; OBS</button>
  </div>
```

### [HTM-09] Menu de pad

Renommer, choisir un son, vider.

`app/ui/index.html` ligne 458

```html
<div id="pad-menu" class="pad-menu hidden">
  <input id="pad-name" placeholder="Nom du pad">
  <button class="btn small wide" id="pad-pick">Choisir un son…</button>
  <button class="btn small wide" id="pad-rename">Renommer</button>
  <button class="btn small wide" id="pad-shortcut">Raccourci clavier…</button>
```

### [HTM-10] Barre d'état

Sortie audio et résumé de diffusion.

`app/ui/index.html` ligne 518

```html
<footer class="statusbar">
  <span id="device" class="muted">Sortie audio…</span>
  <span id="audio-error" class="error-text"></span>
  <span class="spacer"></span>
```

### [HTM-11] Réglages

Fenêtre des réglages et ses onglets.

`app/ui/index.html` ligne 529

```html
<div id="settings" class="modal hidden" role="dialog" aria-modal="true">
  <div class="modal-panel">
    <aside class="modal-tabs">
      <div class="modal-title">RÉGLAGES</div>
      <button class="tab active" data-tab="cast">Diffusion</button>
      <button class="tab" data-tab="icecast">Serveur Icecast</button>
```

### [HTM-12] Réglages : Diffusion

Liste et formulaire des sorties Icecast / Shoutcast.

`app/ui/index.html` ligne 551

```html
<section class="tab-page" data-page="cast">
  <div class="cast-layout">
    <div class="out-list">
      <div class="out-items" id="out-items"></div>
      <button class="btn small wide" id="out-add">+ Ajouter une sortie</button>
    </div>
```

### [HTM-13] Réglages : Aura / OBS

Connexion à obs-websocket et source « Now Playing ».

`app/ui/index.html` ligne 612

```html
<section class="tab-page hidden" data-page="aura">
  <form class="form" id="aura-form" autocomplete="off">
    <p class="muted">Connexion au serveur WebSocket d'OBS Studio (Outils → Paramètres du serveur WebSocket) ou de Black-Lab LENS, qui parle le même protocole. Le pilotage se fait dans l'onglet <b>AURA</b> à côté de la Sound FX. Si une source texte est indiquée ci-dessous, BLAST y écrit « Artiste - Titre » à chaque changement de morceau.</p>
    <div class="grid2">
```

### [HTM-14] Réglages : Automation

Règles de séparation et conservation de l'historique.

`app/ui/index.html` ligne 712

```html
<section class="tab-page hidden" data-page="automation">
  <div class="form-section">Base de données</div>
```

### [HTM-15] Réglages : Audio

Micro, retour et sortie audio.

`app/ui/index.html` ligne 802

```html

```

### [HTM-16] Réglages : À propos

Version, mises à jour et diagnostic.

`app/ui/index.html` ligne 1130

```html
<section class="tab-page hidden" data-page="about">
  <div class="form about">
    <div class="about-head">
      <div class="about-name">BLAST Broadcaster</div>
      <div class="muted">Black-Lab Audio Streaming Tool · version <b id="about-version"></b> · <span id="about-platform"></span></div>
    </div>
```

### [HTM-17] Box à jingles

Dossier, relecture, volume, arrêt et grille des jingles.

`app/ui/index.html` ligne 413

```html
<div class="fx-head" data-fxpage="jingles" hidden>
  <button class="btn ghost small" id="jingle-dir" title="Choisir le dossier des jingles">Dossier…</button>
  <button class="btn ghost small pager" id="jingle-rescan" title="Relire le dossier">&#8635;</button>
  <span id="jingle-info" class="muted fx-sub"></span>
  <span class="spacer"></span>
  <input type="range" id="jingle-vol" data-detents="0,-6,-12" min="-30" max="6" step="0.5" title="Volume des jingles">
```

### [HTM-18] Filtres de l'historique

Tout, Morceaux, Jingles, Pubs.

`app/ui/index.html` ligne 311

```html
<div class="hfilters">
  <button class="chip-btn active" data-hfilter="all">Tout</button>
  <button class="chip-btn" data-hfilter="morceau">Morceaux</button>
  <button class="chip-btn" data-hfilter="jingle">Jingles</button>
  <button class="chip-btn" data-hfilter="pub">Pubs</button>
</div>
```

### [HTM-19] Menu d'export

Catégorie et période de l'export CSV de l'historique.

`app/ui/index.html` ligne 494

```html
<div id="export-menu" class="pad-menu export-menu hidden">
  <div class="menu-title">Exporter l'historique (CSV)</div>
  <label>Catégorie
    <select id="export-kind">
      <option value="all">Tout</option>
      <option value="morceau">Morceaux</option>
```

### [HTM-20] Réglages : Catégories

Mots-clés de dossier des jingles et des pubs.

`app/ui/index.html` ligne 787

```html
<form class="form" id="categories-form">
  <p class="muted">Un fichier rangé dans un dossier dont le nom contient l'un de ces mots (au singulier ou au pluriel, majuscules et accents ignorés) est classé jingle ou pub ; tout le reste est un morceau. Jingles et pubs ne sont pas soumis aux règles de séparation et ne changent pas le titre annoncé aux auditeurs. Plusieurs mots : séparés par des virgules.</p>
  <div class="grid2">
    <label>Dossiers de jingles<input name="jingle_keywords" placeholder="JINGLE"></label>
    <label>Dossiers de pubs<input name="pub_keywords" placeholder="PUB, PUBLICITE"></label>
  </div>
```

### [HTM-21] Réglages : Apparence

Verre dépoli, image de fond et curseurs de flou, d'opacité et d'assombrissement.

`app/ui/index.html` ligne 1063

```html
<section class="tab-page hidden" data-page="appearance">
  <form class="form" id="appearance-form">
    <p class="muted">Verre dépoli : BLAST s'affiche sur une image de fond de ton choix, et ses panneaux deviennent translucides et floutent l'image derrière eux. L'image est copiée dans le dossier de BLAST. Les réglages s'appliquent en direct ; le flou demande un peu de carte graphique : décoche si l'interface ralentit.</p>
    <label class="check"><input type="checkbox" name="glass"> Activer l'effet verre dépoli</label>
    <div class="bg-pick">
      <div class="bg-thumb" id="bg-thumb"></div>
```

### [HTM-22] Réglages : Grilles

Bibliothèque, catégories, grilles et planning de la semaine.

`app/ui/index.html` ligne 923

```html
<section class="tab-page hidden" data-page="rotation">
  <div class="hfilters rot-nav">
    <button class="chip-btn active" data-rot="library">Bibliothèque</button>
    <button class="chip-btn" data-rot="categories">Catégories</button>
    <button class="chip-btn" data-rot="clocks">Grilles</button>
    <button class="chip-btn" data-rot="programs">Émissions</button>
```

### [HTM-23] Menu Mélanger

Actions de mélange et de nettoyage de la playlist.

`app/ui/index.html` ligne 511

```html
<div id="shuffle-menu" class="pad-menu shuffle-menu hidden">
  <button class="btn ghost small" data-shuffle="plain">Mélanger</button>
  <button class="btn ghost small" data-shuffle="spread">Mélanger en espaçant les artistes</button>
  <button class="btn ghost small" data-shuffle="dedupe">Retirer les doublons</button>
</div>
```

### [HTM-24] Page Émissions

Émissions des grilles : nom, couleur, fichier M3U, explications.

`app/ui/index.html` ligne 1022

```html
<div class="rot-page rot-split" data-rotpage="programs" hidden>
  <div class="rot-side">
    <div id="prog-list" class="rot-list"></div>
    <button type="button" class="btn small" id="prog-add">Nouvelle émission</button>
  </div>
  <form class="form rot-form" id="prog-form">
```

### [HTM-25] Réglages repliables du Voice FX

Égaliseur micro et temps du ducking ; repliés sur une même ligne, une section ouverte prend toute la largeur.

`app/ui/index.html` ligne 372

```html
<div class="vfx-more">
<details class="eq">
  <summary>Égaliseur micro</summary>
  <div class="sliders">
    <label><span>Grave</span><input type="range" id="eq-low" data-detents="0" min="-12" max="12" step="0.5"><output id="eq-low-v"></output></label>
    <label><span>Médium</span><input type="range" id="eq-mid" data-detents="0" min="-12" max="12" step="0.5"><output id="eq-mid-v"></output></label>
```

### [HTM-26] Onglet Serveur Icecast

Onglet des Réglages : liste des serveurs à gauche, contenu du serveur choisi à droite.

`app/ui/index.html` ligne 1159

```html
<section class="tab-page hidden ice-tab" data-page="icecast">
  <div class="ice-side">
    <div class="form-section">Serveurs</div>
    <div class="ice-servers" id="ice-servers"></div>
    <button class="btn small wide" id="ice-add">+ Ajouter un serveur</button>
  </div>
```

### [HTM-27] Accueil Icecast

Présentation, installations détectées et ajout d'un serveur local ou distant.

`app/ui/index.html` ligne 1167

```html
<div class="ice-welcome" id="ice-welcome">
  <div class="about-name">Serveur Icecast</div>
  <p class="muted">Lance, configure et surveille ton serveur Icecast sans éditer <code>icecast.xml</code> à la main. Un serveur <b>local</b> est piloté entièrement (démarrage, configuration, journaux). Un serveur <b>distant</b> (VPS) est surveillé et administré par son interface admin.</p>
  <div class="form-section">Installations trouvées sur cet ordinateur</div>
  <div class="ice-detected" id="ice-detected"></div>
  <div class="form-actions">
```

### [HTM-28] En-tête du serveur

État, nom, adresse, version, boutons page web, Redémarrer, Arrêter et Démarrer.

`app/ui/index.html` ligne 1180

```html
<header class="ice-head">
  <span class="dot" id="ice-dot"></span>
  <div class="ice-ident">
    <div class="ice-name" id="ice-name"></div>
    <div class="ice-sub muted" id="ice-sub"></div>
  </div>
```

### [HTM-29] Tableau de bord Icecast

Tuiles (auditeurs, pic, sources, durée, débit, connexions), graphique des auditeurs et tableau des mountpoints ; sans flux, explication du point de montage et bouton de sortie vers /live.

`app/ui/index.html` ligne 1202

```html
<div class="ice-page" data-ipage="dash">
  <div class="ice-banner hidden" id="ice-banner"></div>
  <div class="ice-tiles">
    <div class="ice-tile"><small>Auditeurs</small><b id="it-listeners">—</b><span id="it-listeners-sub" class="muted"></span></div>
    <div class="ice-tile"><small>Pic</small><b id="it-peak">—</b><span class="muted">record des mountpoints actifs</span></div>
    <div class="ice-tile"><small>Sources</small><b id="it-sources">—</b><span id="it-sources-sub" class="muted"></span></div>
```

### [HTM-30] Configuration Icecast

Fichier, droit d'écriture et formulaire : serveur, sécurité, ports d'écoute, limites, chemins, journalisation.

`app/ui/index.html` ligne 1229

```html
<div class="ice-page hidden" data-ipage="config">
  <div class="ice-file" id="ice-file">
    <code id="ice-file-path"></code>
    <span class="chip" id="ice-file-state"></span>
    <span class="muted" id="ice-file-backups"></span>
    <span class="spacer"></span>
```

### [HTM-31] Mountpoints Icecast

Explication (onglet facultatif), liste des mountpoints déclarés et formulaire : accès, secours, présentation, annuaire, sortie BLAST.

`app/ui/index.html` ligne 1294

```html
<div class="ice-page hidden" data-ipage="mounts">
  <p class="muted ice-intro">Facultatif. Icecast accepte n'importe quel point de montage avec le mot de passe des sources : déclare-en un ici seulement pour lui donner des règles (limite d'auditeurs, mot de passe propre, flux de secours si ta diffusion tombe, nom et genre imposés).</p>
  <div class="cast-layout">
    <div class="out-list">
      <div class="out-items" id="ice-mount-list"></div>
      <button class="btn small wide" id="ice-mount-add">+ Nouveau mountpoint</button>
```

### [HTM-32] Auditeurs Icecast

Choix du mountpoint et tableau des auditeurs avec déconnexion.

`app/ui/index.html` ligne 1345

```html
<div class="ice-page hidden" data-ipage="listeners">
  <div class="form-actions ice-tools">
    <label class="fx-select">Mountpoint <select id="ice-lis-mount"></select></label>
    <span class="muted" id="ice-lis-info"></span>
    <span class="spacer"></span>
    <button class="btn small" id="ice-lis-refresh">Actualiser</button>
```

### [HTM-33] Journal Icecast

Erreurs, accès ou console, suivi en direct.

`app/ui/index.html` ligne 1362

```html
<div class="ice-page hidden" data-ipage="log">
  <div class="form-actions ice-tools">
    <button class="chip-btn active" data-ilog="error">Erreurs</button>
    <button class="chip-btn" data-ilog="access">Accès</button>
    <button class="chip-btn" data-ilog="console">Console</button>
    <span class="spacer"></span>
```

### [HTM-34] Connexion Icecast

Profil : emplacement, installation, configuration, accès admin et démarrage.

`app/ui/index.html` ligne 1375

```html
<div class="ice-page hidden" data-ipage="profile">
  <form class="form" id="ice-profile-form" autocomplete="off">
    <div class="grid2">
      <label>Nom<input name="name" required></label>
      <label>Emplacement
        <select name="remote"><option value="false">Local (cet ordinateur)</option><option value="true">Distant (VPS, serveur dédié)</option></select>
```

### [HTM-35] Barre d'enregistrement Icecast

Apparaît quand la configuration a changé : annuler, enregistrer, enregistrer et redémarrer.

`app/ui/index.html` ligne 1427

```html
<footer class="ice-savebar hidden" id="ice-savebar">
  <span>Modifications de la configuration non enregistrées</span>
  <span class="form-result" id="ice-save-result"></span>
  <span class="spacer"></span>
  <button class="btn ghost small" id="ice-revert">Annuler</button>
  <button class="btn small" id="ice-save">Enregistrer</button>
```

### [HTM-36] Menu d'actions Icecast

Menu flottant des actions sur un mountpoint.

`app/ui/index.html` ligne 1455

```html
<div id="ice-menu" class="pad-menu ice-menu hidden"></div>
```

### [HTM-37] Panneau de diffusion

Panneau flottant sous le bouton DIFFUSER : en-tête, titre, sorties, total et boutons.

`app/ui/index.html` ligne 1442

```html
<div id="cast-panel" class="pad-menu cast-panel hidden">
  <div class="cast-panel-head"><b id="cp-state"></b><span class="spacer"></span><span class="muted" id="cp-time"></span></div>
  <div class="muted cp-song" id="cp-song"></div>
  <div class="cp-outputs" id="cp-outputs"></div>
  <div class="cp-total muted" id="cp-total"></div>
  <div class="form-actions">
```

### [HTM-38] Onglet CHAT

Messages, champ d'envoi et file des demandes, à côté de la playlist et de l'historique.

`app/ui/index.html` ligne 337

```html
<div class="chat-page">
  <div class="chat-main">
    <div class="chat-log" id="chat-log"></div>
    <form class="chat-form" id="chat-form" autocomplete="off">
      <input id="chat-input" maxlength="480" placeholder="Écrire dans le chat…">
      <button type="submit" class="btn small accent" id="chat-send">Envoyer</button>
```

### [HTM-39] Réglages du chat

Sources (Twitch direct : chaîne, compte, jeton ; Social Stream Ninja : identifiant de session), connexion au démarrage, commandes des viewers.

`app/ui/index.html` ligne 659

```html
<section class="tab-page hidden" data-page="chat">
  <form class="form" id="chat-settings-form" autocomplete="off">
    <p class="muted">Le chat s'affiche dans l'onglet <b>CHAT</b> à côté de la playlist. Active une ou plusieurs sources : les commandes des viewers et la file des demandes fonctionnent pareil pour toutes.</p>
    <div class="form-section">Twitch direct</div>
    <div class="grid2">
      <label class="check span2"><input name="twitch_enabled" type="checkbox"> Lire le chat Twitch directement, sans intermédiaire (lecture anonyme)</label>
```

### [HTM-40] Volume et niveau de la platine A

Curseur VOL, valeur en dB et VU-mètre gauche/droite de la platine A.

`app/ui/index.html` ligne 115

```html
<div class="deck-level">
  <span class="deck-level-label">VOL</span>
  <input type="range" class="deck-vol" min="-60" max="6" step="0.5" value="0" data-detents="0,-6,-12,-20" title="Volume de la platine (crans à 0, −6, −12 et −20 dB ; double-clic : 0 dB)">
  <output class="deck-vol-v">0 dB</output>
  <div class="deck-vu" title="Niveau de la platine, après son volume et avant le crossfader">
    <div class="meter-bar"><div class="meter-fill deck-vu-l"></div></div>
```

### [HTM-41] Volume et niveau de la platine B

Curseur VOL, valeur en dB et VU-mètre gauche/droite de la platine B.

`app/ui/index.html` ligne 196

```html
<div class="deck-level">
  <span class="deck-level-label">VOL</span>
  <input type="range" class="deck-vol" min="-60" max="6" step="0.5" value="0" data-detents="0,-6,-12,-20" title="Volume de la platine (crans à 0, −6, −12 et −20 dB ; double-clic : 0 dB)">
  <output class="deck-vol-v">0 dB</output>
  <div class="deck-vu" title="Niveau de la platine, après son volume et avant le crossfader">
    <div class="meter-bar"><div class="meter-fill deck-vu-l"></div></div>
```

### [HTM-42] Identité de la platine A

Pochette, titre, artiste et format du titre chargé sur la platine A.

`app/ui/index.html` ligne 81

```html
<div class="deck-id">
  <div class="deck-cover" title="Pochette (clic pour agrandir)"><img alt=""><span>♪</span></div>
  <div class="deck-text">
    <div class="deck-title">—</div>
    <div class="deck-artist">&nbsp;</div>
    <div class="deck-format">&nbsp;</div>
```

### [HTM-43] Identité de la platine B

Pochette, titre, artiste et format du titre chargé sur la platine B.

`app/ui/index.html` ligne 162

```html
<div class="deck-id">
  <div class="deck-cover" title="Pochette (clic pour agrandir)"><img alt=""><span>♪</span></div>
  <div class="deck-text">
    <div class="deck-title">—</div>
    <div class="deck-artist">&nbsp;</div>
    <div class="deck-format">&nbsp;</div>
```

### [HTM-44] Pitch de la platine A

Curseur PITCH (−16 à +16 %) et valeur cliquable pour revenir à 0 %.

`app/ui/index.html` ligne 108

```html
  <div class="deck-pitch" title="Pitch : accélère ou ralentit le titre (vitesse et tonalité ensemble, comme une platine vinyle). Double-clic ou clic sur la valeur : 0 %">
    <span class="deck-level-label">PITCH</span>
    <input type="range" class="pitch" min="-16" max="16" step="0.1" value="0" data-detents="0">
    <button type="button" class="pitch-v">0,0 %</button>
  </div>
</div>
```

### [HTM-45] Pitch de la platine B

Curseur PITCH (−16 à +16 %) et valeur cliquable pour revenir à 0 %.

`app/ui/index.html` ligne 189

```html
  <div class="deck-pitch" title="Pitch : accélère ou ralentit le titre (vitesse et tonalité ensemble, comme une platine vinyle). Double-clic ou clic sur la valeur : 0 %">
    <span class="deck-level-label">PITCH</span>
    <input type="range" class="pitch" min="-16" max="16" step="0.1" value="0" data-detents="0">
    <button type="button" class="pitch-v">0,0 %</button>
  </div>
</div>
```

### [HTM-46] Réglage de pré-écoute

Choix de la sortie de pré-écoute : même sortie (gauche/droite) ou une sortie dédiée.

`app/ui/index.html` ligne 889

```html
<label class="span2">Pré-écoute (bouton CUE des platines)
  <select name="cue_device"></select>
</label>
```

### [HTM-47] CUE de la platine A

Bouton de pré-écoute de la platine A.

`app/ui/index.html` ligne 77

```html
  <button type="button" class="cue-btn" title="Pré-écoute (CUE) de la platine A : l'entendre au casque sans l'envoyer à l'antenne"><svg class="ico"><use href="#i-cue"/></svg>CUE</button>
  <span class="chip state">VIDE</span>
</div>
```

### [HTM-48] CUE de la platine B

Bouton de pré-écoute de la platine B.

`app/ui/index.html` ligne 158

```html
  <button type="button" class="cue-btn" title="Pré-écoute (CUE) de la platine B : l'entendre au casque sans l'envoyer à l'antenne"><svg class="ico"><use href="#i-cue"/></svg>CUE</button>
  <span class="chip state">VIDE</span>
</div>
```

### [HTM-49] Mode de mise à jour

Indique si la copie vient d'un paquet (mise à jour intégrée) ou des sources (git pull).

`app/ui/index.html` ligne 1139

```html
<p class="muted" id="about-mode"></p>
<pre class="about-cmd" id="about-upgrade"></pre>
<label class="check"><input type="checkbox" id="about-auto"> Vérifier au démarrage de BLAST</label>
<div class="form-actions">
  <button type="button" class="btn ghost small" id="about-repo">Projet sur GitHub</button>
  <span class="spacer"></span>
```

### [HTM-50] Zone des panneaux

Partie basse de l'écran où les panneaux sont rangés en colonnes et en onglets selon le bureau.

`app/ui/index.html` ligne 210

```html
  <section class="bottom dock" id="dock"></section>
</main>
```

### [HTM-51] Réserve des panneaux

Panneaux pas encore placés ou masqués sur le bureau en cours.

`app/ui/index.html` ligne 214

```html
<div id="panel-park" hidden>
```

### [HTM-52] Panneau À suivre

File des titres qui passent avant la playlist : outils, en-tête, lignes, aide quand elle est vide.

`app/ui/index.html` ligne 238

```html
<section class="panel queue" id="queue" data-panel="queue" data-title="À suivre">
  <div class="ptools">
    <span id="queue-info" class="muted">vide</span>
    <div class="spacer"></div>
```

### [HTM-53] Panneau Historique

Filtres, export, effacement et lignes de l'historique de diffusion.

`app/ui/index.html` ligne 307

```html
<section class="panel history" id="history" data-panel="history" data-title="Historique">
  <div class="ptools">
    <span id="history-info" class="muted"></span>
```

### [HTM-54] Panneau Chat

État de la connexion, réglages, messages, saisie et demandes des viewers ; pastille des messages non lus.

`app/ui/index.html` ligne 328

```html
<section class="panel chat" id="chat" data-panel="chat" data-title="Chat" data-badge="chat-unread">
  <span id="chat-unread" class="tab-badge hidden"></span>
  <div class="ptools">
    <span id="chat-info" class="chat-info"><span class="dot" id="chat-dot"></span><span id="chat-status">Twitch</span></span>
    <div class="spacer"></div>
    <button id="chat-settings" class="btn ghost small">Réglages…</button>
```

### [HTM-55] Choix du bureau

Boutons A, B, C et menu de disposition dans la barre du haut.

`app/ui/index.html` ligne 52

```html
<div class="desks" id="desks" title="Bureaux : Ctrl+1, Ctrl+2, Ctrl+3">
  <button type="button" class="desk-btn" data-desk="A" title="Bureau A · Antenne (Ctrl+1)">A</button>
  <button type="button" class="desk-btn" data-desk="B" title="Bureau B · Préparation (Ctrl+2)">B</button>
  <button type="button" class="desk-btn" data-desk="C" title="Bureau C · Live (Ctrl+3)">C</button>
  <button type="button" class="desk-btn desk-menu" id="layout-btn" title="Disposition du bureau : panneaux affichés, réinitialisation">&#8942;</button>
</div>
```

### [HTM-56] Menu et repère de disposition

Menu des panneaux du bureau et repère de dépôt affiché pendant un glisser d'onglet.

`app/ui/index.html` ligne 1458

```html
<div id="layout-menu" class="layout-menu" hidden></div>
<div id="dock-hint" class="dock-hint" hidden></div>
<div id="toasts" class="toasts"></div>
<div id="ghost" class="drag-ghost"></div>

<script type="module" src="js/main.js"></script>
```

### [HTM-57] Onglet Raccourcis

Explications, avertissements, liste des raccourcis et retour aux raccourcis d'origine.

`app/ui/index.html` ligne 1097

```html
<section class="tab-page hidden" data-page="shortcuts">
  <div class="form shortcuts">
    <p class="muted">Clique sur une touche puis appuie sur la touche ou la combinaison voulue (Ctrl+F1, Ctrl+Alt+F13… pratique avec un clavier macro). Échap annule, Retour arrière efface. Coche <b>global</b> pour qu'un raccourci marche même quand BLAST n'est pas la fenêtre active (OBS, jeu…) : il est alors réservé à BLAST dans tout le système.</p>
    <p class="sc-status hidden" id="shortcut-status"></p>
    <div id="shortcut-list" class="sc-list"></div>
    <div class="form-actions">
```

### [HTM-58] Porte et compresseur de la voix

Repli « Porte et compresseur » des effets de voix : case réglage automatique, seuil de porte, dose de compression, enregistrement et suppression d'un preset perso.

`app/ui/index.html` ligne 383

```html
<details class="eq">
  <summary>Porte et compresseur</summary>
  <div class="sliders wide-labels">
    <label class="check" title="Décoché : tu règles toi-même la porte et le compresseur, par-dessus le preset"><input type="checkbox" id="dyn-auto" checked> Réglages du preset</label>
    <label title="Coupe le micro sous ce niveau (souffle, clavier, bruits de pièce). Tout à gauche : porte arrêtée"><span>Porte</span><input type="range" id="gate-db" data-detents="-60,-80,-45" min="-80" max="-20" step="1"><output id="gate-db-v"></output></label>
    <label title="Resserre les écarts de volume de la voix. 0 % : compresseur arrêté"><span>Compression</span><input type="range" id="comp-amount" data-detents="50,0" min="0" max="100" step="5"><output id="comp-amount-v"></output></label>
```

### [HTM-59] Mode et couleur d'un pad

Dans le menu d'un pad : choix normal, boucle ou maintenu, et pastilles de couleur.

`app/ui/index.html` ligne 464

```html
<div class="menu-title">Lecture</div>
<div class="seg" id="pad-mode">
  <button type="button" data-mode="normal" title="Joue une fois ; re-clic = stop">Normal</button>
  <button type="button" data-mode="loop" title="Rejoue en boucle jusqu'au re-clic">Boucle</button>
  <button type="button" data-mode="hold" title="Joue tant que le clic ou la touche est maintenu">Maintien</button>
</div>
```

### [HTM-60] Égalisation du volume des titres

Case EBU R128 et niveau visé (−14, −16, −18 ou −23 LUFS) dans les réglages audio.

`app/ui/index.html` ligne 902

```html
<div class="grid2">
  <label class="check span2" title="Mesure le volume perçu de chaque titre (norme EBU R128) au chargement et le corrige pour que tous sortent au même niveau"><input type="checkbox" name="normalize"> Égaliser le volume des titres (EBU R128)</label>
  <label>Niveau visé
    <select name="normalize_lufs">
      <option value="-14">−14 LUFS (fort, streaming)</option>
      <option value="-16">−16 LUFS (webradio)</option>
```

### [HTM-61] Choix du logiciel Aura

Liste OBS Studio ou Black-Lab LENS dans Réglages → Aura.

`app/ui/index.html` ligne 617

```html
<label class="span2">Logiciel
  <select name="target">
    <option value="obs">OBS Studio (port 4455)</option>
    <option value="lens">Black-Lab LENS (port 4456)</option>
  </select>
</label>
```

### [HTM-62] Pastilles Antenne FM

Alarme de silence et codeur RDS dans la barre d'état.

`app/ui/index.html` ligne 523

```html
  <span id="antenna-silence" class="antenna-pill hidden"></span>
  <span id="antenna-rds" class="antenna-pill hidden"></span>
  <span id="cast-summary" class="muted"></span>
</footer>
```

### [HTM-63] Onglet Antenne FM

Alarme de silence et codeur RDS dans les réglages.

`app/ui/index.html` ligne 803

```html
<section class="tab-page hidden" data-page="antenna">
  <form class="form" id="antenna-form" autocomplete="off">
    <div class="form-section">Alarme de silence</div>
    <div class="grid2">
      <label class="check span2"><input type="checkbox" name="silence_enabled"> Surveiller le silence à l'antenne</label>
      <label>Seuil (dBFS)<input name="silence_db" type="number" min="-70" max="-20" step="1"></label>
```

### [HTM-64] Onglet Studio MIDI

Choix du contrôleur et de la sortie des voyants, liste des actions à apprendre.

`app/ui/index.html` ligne 1109

```html
<section class="tab-page hidden" data-page="studio">
  <div class="form shortcuts">
    <p class="muted">Branche un contrôleur MIDI (platine, surface de contrôle, console avec sortie MIDI) puis clique sur <b>Apprendre</b> et bouge le fader ou appuie sur le bouton voulu. Les boutons pilotent les mêmes actions que les raccourcis clavier ; les faders et potards pilotent les volumes.</p>
    <div class="grid2">
      <label>Contrôleur (entrée)<select id="midi-input"></select></label>
      <label>Voyants (sortie)<select id="midi-output"></select></label>
```

### [HTM-65] Réglages SSH d'un serveur distant

Adresse, port, utilisateur, clé, fichier de configuration, service, journaux, sudo, bouton Tester SSH.

`app/ui/index.html` ligne 1390

```html
<div class="form-section" data-where="remote">Administration par SSH (configuration, démarrage, journaux)</div>
<div class="grid2" data-where="remote">
  <label>Adresse SSH<input name="ssh_host" placeholder="vide : pas de SSH"></label>
  <label>Port SSH<input name="ssh_port" type="number" min="1" max="65535"></label>
  <label>Utilisateur<input name="ssh_user" placeholder="blast"></label>
  <label>Clé privée<span class="pw"><input name="ssh_key" placeholder="vide : clés et agent SSH habituels"><button type="button" class="btn small" id="ice-pick-key">Parcourir…</button></span></label>
```

### [HTM-66] Sortie émetteur

Choix de la carte son de l'émetteur dans l'onglet Antenne FM, avec son état.

`app/ui/index.html` ligne 850

```html
<div class="form-section">Sortie émetteur</div>
<div class="grid2">
  <label class="span2">Carte son de l'émetteur
    <select name="transmitter_device"></select>
  </label>
  <p class="muted span2">Envoie le son antenne traité (micro compris, sans pré-écoute ni retour) sur une carte son dédiée, reliée à l'émetteur ou au codeur FM. Choisis une autre sortie que celle de tes enceintes et du casque. Pris en compte au redémarrage de BLAST. <span id="transmitter-status"></span></p>
```

### [HTM-67] Format d'une sortie

Choix MP3, Opus ou Ogg Vorbis dans les réglages d'une sortie.

`app/ui/index.html` ligne 576

```html
<label>Format
  <select name="codec">
    <option value="mp3">MP3 (tous serveurs)</option>
    <option value="opus">Opus (Icecast)</option>
    <option value="vorbis">Ogg Vorbis (Icecast)</option>
  </select>
```

### [HTM-68] Son antenne vers OBS / LENS

Choix de la sortie dédiée à OBS ou LENS dans les réglages audio, avec son état.

`app/ui/index.html` ligne 893

```html
<label class="span2">Son antenne vers OBS / LENS
  <select name="obs_device"></select>
</label>
<p class="muted span2"><span id="obs-out-status"></span> Envoie le son antenne traité (micro compris, sans pré-écoute) à OBS ou LENS. Coupez ensuite la capture du bureau dans OBS pour ne pas entendre BLAST deux fois. Le changement prend effet au prochain démarrage de BLAST.</p>
```

### [HTM-69] Onde platine A

Barre de progression de la platine A : canevas de l'onde, zone de fondu, remplissage de repli et repère de fin audible.

`app/ui/index.html` ligne 95

```html
<div class="progress" title="Cliquer pour se déplacer dans le titre">
  <canvas class="wave"></canvas>
  <div class="fade-zone"></div>
  <div class="fill"></div>
  <div class="end-mark" title="Fin audible"></div>
</div>
```

### [HTM-70] Onde platine B

Même barre que HTM-69 pour la platine B.

`app/ui/index.html` ligne 176

```html
<div class="progress" title="Cliquer pour se déplacer dans le titre">
  <canvas class="wave"></canvas>
  <div class="fade-zone"></div>
  <div class="fill"></div>
  <div class="end-mark" title="Fin audible"></div>
</div>
```

### [HTM-71] Critères détaillés d'une catégorie

Genres et artistes exclus, durée minimale et maximale, temps de repos avant de rejouer un titre.

`app/ui/index.html` ligne 964

```html
<div class="grid2">
  <label>Genres exclus<input name="genres_out" placeholder="noël, live"></label>
  <label>Artistes exclus<input name="artists_out" placeholder="séparés par des virgules"></label>
</div>
<div class="grid4">
  <label>Année de<input type="number" name="year_min" min="1900" max="2100"></label>
```

### [HTM-72] Bouton Voix

Enregistrement d'une voix depuis le panneau À suivre, avec bouton d'annulation.

`app/ui/index.html` ligne 243

```html
  <button id="voice-rec" class="btn ghost small" title="Enregistrer une voix, placée en tête de la file : elle passe entre le titre en cours et le suivant"><svg class="ico"><use href="#i-mic"/></svg> Voix</button>
  <button id="voice-cancel" class="btn ghost small" hidden title="Annuler l'enregistrement">&#10005;</button>
  <button id="queue-clear" class="btn ghost small">Vider</button>
</div>
<div class="playlist-head row-grid queue-grid">
  <span>#</span><span>Titre</span><span>Artiste</span><span class="right">Durée</span><span class="right">Charger</span>
```

### [HTM-73] Heure pile d'une grille

Case « Démarrer à l'heure pile » et jingle de l'heure d'une grille.

`app/ui/index.html` ligne 1010

```html
<div class="hour-box">
  <label class="check"><input type="checkbox" name="on_hour"> Démarrer à l'heure pile</label>
  <p class="muted">À l'heure où elle commence, la file de l'heure précédente est remplacée. Si le titre en cours déborde, BLAST attend jusqu'à 30 s puis enchaîne en fondu ; sinon elle démarre à la fin du titre. Juste avant l'heure, l'auto-mix choisit des titres qui tiennent dans le temps restant.</p>
  <div class="hour-jingle">
    <label>Jingle ou voix de l'heure, joué par-dessus la musique baissée (facultatif)<input name="hour_jingle" placeholder="Chemin d'un fichier audio"></label>
    <button type="button" class="btn ghost small" id="clock-hour-pick">Choisir…</button>
```

### [HTM-74] Heure pile d'une émission

Même réglage que HTM-73 pour une émission.

`app/ui/index.html` ligne 1034

```html
<div class="hour-box">
  <label class="check"><input type="checkbox" name="on_hour"> Démarrer à l'heure pile</label>
  <p class="muted">À l'heure où elle commence, la file de l'heure précédente est remplacée. Si le titre en cours déborde, BLAST attend jusqu'à 30 s puis enchaîne en fondu ; sinon elle démarre à la fin du titre. Juste avant l'heure, l'auto-mix choisit des titres qui tiennent dans le temps restant.</p>
  <div class="hour-jingle">
    <label>Jingle ou voix de l'heure, joué par-dessus la musique baissée (facultatif)<input name="hour_jingle" placeholder="Chemin d'un fichier audio"></label>
    <button type="button" class="btn ghost small" id="prog-hour-pick">Choisir…</button>
```

### [HTM-75] Réglages du voice tracking

Avances de la voix et du titre suivant, dossier des voix.

`app/ui/index.html` ligne 771

```html
<form class="form" id="voicetrack-form">
  <p class="muted">Bouton <b>Voix</b> du panneau À suivre : enregistre ta voix (micro coupé de l'antenne) et la place en tête de la file. Avec l'auto-mix, elle démarre quelques secondes avant la fin du titre en cours, la musique baissée sous la voix, et le titre suivant démarre avant la fin de la voix.</p>
  <div class="grid2">
    <label>La voix démarre avant la fin du titre (s)<input type="number" name="lead_s" min="0" max="30" step="0.5"></label>
    <label>Le titre suivant démarre avant la fin de la voix (s)<input type="number" name="next_s" min="0" max="30" step="0.5"></label>
    <label class="span2">Dossier des voix (vide = dossier Musique/BLAST/VOIX)<input name="dir" placeholder="Le dossier doit s'appeler VOIX"></label>
```

### [HTM-76] Menu Type d'un titre

Menu du clic droit sur une ligne de la playlist, de la file À suivre ou de l'historique.

`app/ui/index.html` ligne 485

```html
<div id="kind-menu" class="pad-menu kind-menu hidden" role="menu">
  <div class="menu-title">Type de ce titre</div>
  <button type="button" class="btn ghost small wide" data-kind="auto" title="Revenir au classement par dossier (Réglages → Automatisation → Catégories)">Automatique (dossier)</button>
  <button type="button" class="btn ghost small wide" data-kind="morceau">Morceau</button>
  <button type="button" class="btn ghost small wide" data-kind="jingle">Jingle</button>
  <button type="button" class="btn ghost small wide" data-kind="pub">Pub</button>
```

### [HTM-77] Réglages de la base de données

Choix SQLite ou MariaDB, connexion, test, copie vers MariaDB, script de création et état.

`app/ui/index.html` ligne 715

```html
<form class="form" id="database-form" data-backend="sqlite">
  <p class="muted">Historique et bibliothèque. En local, un fichier SQLite sur ce poste. Avec MariaDB / MySQL, plusieurs postes d'une même radio partagent l'historique, les règles de séparation et la rotation ; grilles et catégories restent propres à chaque poste. Les postes doivent voir la musique au même chemin (lecteur ou partage réseau).</p>
  <div class="seg" id="db-backend">
    <button type="button" data-backend="sqlite">Locale (SQLite)</button>
    <button type="button" data-backend="mysql">MariaDB / MySQL</button>
  </div>
```

### [HTM-78] Réglage de la fenêtre

Explication de la mémorisation de la fenêtre et bouton de réinitialisation, dans Apparence.

`app/ui/index.html` ligne 1087

```html
<div class="form">
  <p class="muted">La taille, la position et l'agrandissement de la fenêtre sont mémorisés à la fermeture et retrouvés au prochain lancement.</p>
  <div class="form-actions">
    <button type="button" class="btn ghost small" id="window-reset">Réinitialiser la fenêtre</button>
    <span class="form-result" id="window-reset-result"></span>
  </div>
```

### [HTM-79] Aide de la sortie OBS / LENS

Explication de l'entrée virtuelle sous Linux, ou de VB-CABLE et de la capture audio d'application ailleurs.

`app/ui/index.html` ligne 898

```html
  <p class="muted span2" id="obs-help-linux" hidden>Avec « Entrée virtuelle », BLAST crée au démarrage un micro nommé « BLAST — antenne » et le retire en quittant : dans OBS ou LENS, ajoutez une source <b>Capture d'entrée audio</b> et choisissez-le.</p>
  <p class="muted span2" id="obs-help-other">Sous Windows, un micro virtuel demande un pilote : installez un câble audio virtuel (VB-CABLE par exemple), choisissez « CABLE Input » ici et capturez « CABLE Output » dans OBS. Sans pilote, la source OBS <b>Capture audio d'application</b> (OBS 28 et plus) peut capter BLAST directement, mais elle prend tout son son, pré-écoute comprise. Sous Linux, l'entrée virtuelle demande pactl et pacat (paquet pulseaudio-utils).</p>
</div>
```

### [HTM-80] Réglage du son vers LENS

Case d'envoi, choix Ce PC / Réseau local, port, format et état de la connexion.

`app/ui/index.html` ligne 638

```html
<form class="form" id="aura-audio-form" data-mode="local" autocomplete="off">
  <label class="check"><input name="enabled" type="checkbox"> Envoyer le son antenne à LENS</label>
  <p class="muted">Son traité, micro compris, sans pré-écoute. Pas de pilote ni de câble virtuel, sous Windows comme sous Linux : dans LENS, ajoutez la source audio « BLAST (Aura) ». Le changement prend effet au prochain démarrage de BLAST.</p>
  <div class="seg" id="aura-audio-mode">
    <button type="button" data-mode="local">Ce PC</button>
    <button type="button" data-mode="network">Réseau local</button>
```

### [HTM-81] Panneau Blind test

État de la manche, texte des sorties, commandes, liste des extraits avec leur départ et réglages repliables.

`app/ui/index.html` ligne 258

```html
<section class="panel blindtest" id="blindtest" data-panel="blindtest" data-title="Blind test">
  <div class="ptools">
    <span id="bt-info" class="muted">Glissez des titres ici</span>
    <div class="spacer"></div>
    <button id="bt-add" class="btn ghost small" title="Ajouter des fichiers audio">Ajouter…</button>
    <button id="bt-clear" class="btn ghost small">Vider</button>
```

### [HTM-82] Réglages Eva

Formulaire de l'onglet Chat : activation, adresse, clé, test.

`app/ui/index.html` ligne 694

```html
<form class="form" id="eva-form" autocomplete="off">
  <div class="form-section">Eva (Discord)</div>
  <div class="grid2">
    <label class="check span2"><input name="enabled" type="checkbox"> Envoyer les manches du blind test à Eva</label>
    <label class="span2">Adresse<input name="url" placeholder="https://beta.black-lab.fr/api/eva/blast.php"></label>
    <label class="span2">Clé<input name="key" type="password" placeholder="clé créée dans la page d'Eva, onglet « Blind test »"></label>
```
