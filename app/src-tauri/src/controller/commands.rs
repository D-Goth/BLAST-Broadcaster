use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use blast_core::DeckId;
use blast_library::Kind;

use crate::config::AppConfig;

// [CTL-24]
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum Deck {
    A,
    B,
}

impl Deck {
    pub fn id(self) -> DeckId {
        match self {
            Deck::A => DeckId::A,
            Deck::B => DeckId::B,
        }
    }

    pub fn index(self) -> usize {
        self.id().index()
    }

    pub fn from_index(i: usize) -> Deck {
        if i == 0 {
            Deck::A
        } else {
            Deck::B
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Deck::A => "A",
            Deck::B => "B",
        }
    }
}

// [CTL-25]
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
    Mute { input: String },
}

// [CTL-26]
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
    #[serde(skip)]
    Cover {
        deck: Deck,
        reply: crossbeam_channel::Sender<Option<Arc<blast_core::Cover>>>,
    },
    #[serde(skip)]
    Wave {
        deck: Deck,
        reply: crossbeam_channel::Sender<Option<Arc<blast_core::Track>>>,
    },
    AddPaths {
        paths: Vec<PathBuf>,
        index: Option<usize>,
        #[serde(default)]
        queue: bool,
    },
    Transfer {
        id: u64,
        to_queue: bool,
        index: Option<usize>,
    },
    QueueClear,
    LoadPaths {
        deck: Deck,
        paths: Vec<PathBuf>,
    },
    Remove {
        id: u64,
    },
    Move {
        id: u64,
        to: usize,
    },
    Clear,
    SavePlaylist {
        path: PathBuf,
    },
    Shuffle {
        spread: bool,
    },
    Dedupe,
    LoadEntry {
        id: u64,
        deck: Deck,
    },
    Play {
        deck: Deck,
    },
    Pause {
        deck: Deck,
    },
    Stop {
        deck: Deck,
    },
    Eject {
        deck: Deck,
    },
    Seek {
        deck: Deck,
        fraction: f32,
    },
    Crossfader {
        value: f32,
    },
    Crossfade {
        to: Deck,
    },
    AutoMix {
        enabled: bool,
    },
    DeckGain {
        deck: Deck,
        db: f32,
    },
    DeckPitch {
        deck: Deck,
        percent: f32,
    },
    DeckCue {
        deck: Deck,
        on: bool,
    },
    FadeSeconds {
        value: f32,
    },
    CastStart,
    CastStop,
    VoiceRecord,
    SetKind {
        path: PathBuf,
        kind: Option<Kind>,
    },
    LibraryReload,
    Blind(super::blindtest::BlindCommand),
    #[serde(skip)]
    HistoryRows {
        from: i64,
        to: i64,
        kind: Option<Kind>,
        reply: crossbeam_channel::Sender<Result<Vec<blast_library::HistoryRow>, String>>,
    },
    #[serde(skip)]
    RotationTracks {
        reply: crossbeam_channel::Sender<Vec<blast_library::LibraryTrack>>,
    },
    VoiceStop {
        keep: bool,
    },
    Next {
        deck: Deck,
    },
    MicOpen {
        open: bool,
    },
    PadPlay {
        index: u16,
    },
    PadRelease {
        index: u16,
    },
    PadStopAll,
    JinglePlay {
        index: usize,
    },
    JingleStopAll,
    JingleRescan,
    ChatConnect,
    ChatDisconnect,
    ChatSay {
        text: String,
    },
    RequestAccept {
        id: u64,
    },
    RequestReject {
        id: u64,
    },
    LibraryRescan,
    Obs(ObsAction),
    HistoryClear,
    #[serde(skip)]
    Config(Box<AppConfig>),
}
