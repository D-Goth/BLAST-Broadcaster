use std::sync::Mutex;

use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Runtime};

use crate::journal;

// [MID-01]
pub const EV_MIDI: &str = "blast://midi";
const CLIENT: &str = "BLAST Broadcaster";

// [MID-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiMsg {
    pub kind: MidiKind,
    pub channel: u8,
    pub number: u8,
    pub value: u8,
}

// [MID-03]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MidiKind {
    Note,
    Cc,
}

// [MID-04]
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
    };
    Some(MidiMsg {
        kind,
        channel,
        number,
        value,
    })
}

// [MID-05]
pub fn encode(m: MidiMsg) -> [u8; 3] {
    let status = match m.kind {
        MidiKind::Note => 0x90,
        MidiKind::Cc => 0xB0,
    } | (m.channel & 0x0F);
    [status, m.number & 0x7F, m.value & 0x7F]
}

// [MID-06]
#[derive(Debug, Clone, Default, Serialize)]
pub struct MidiPorts {
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub input: Option<String>,
    pub output: Option<String>,
    pub error: Option<String>,
}

// [MID-07]
#[derive(Default)]
pub struct Midi {
    input: Mutex<Option<(String, MidiInputConnection<()>)>>,
    output: Mutex<Option<(String, MidiOutputConnection)>>,
}

impl Midi {
    // [MID-08]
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
        if let Ok(o) = MidiOutput::new(CLIENT) {
            p.outputs = o
                .ports()
                .iter()
                .filter_map(|x| o.port_name(x).ok())
                .collect();
        }
        p.input = self
            .input
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|(n, _)| n.clone()));
        p.output = self
            .output
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|(n, _)| n.clone()));
        p
    }

    // [MID-09]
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
                        Ok(c) => *g = Some((name.to_string(), c)),
                        Err(e) => errors.push(e),
                    }
                }
            }
        }
        if let Ok(mut g) = self.output.lock() {
            if g.as_ref().map(|(n, _)| n.as_str()) != output {
                *g = None;
                if let Some(name) = output {
                    match connect_output(name) {
                        Ok(c) => *g = Some((name.to_string(), c)),
                        Err(e) => errors.push(e),
                    }
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            let e = errors.join(" ; ");
            journal::warn(format!("MIDI : {e}"));
            Err(e)
        }
    }

    // [MID-10]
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
}

// [MID-11]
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
        .connect(
            &port,
            "blast-entree",
            move |_, bytes, _| {
                if let Some(m) = parse(bytes) {
                    let _ = app.emit(EV_MIDI, m);
                }
            },
            (),
        )
        .map_err(|e| format!("ouverture de « {name} » : {e}"))
}

// [MID-12]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_notes_and_controls() {
        assert_eq!(
            parse(&[0x91, 40, 100]),
            Some(MidiMsg {
                kind: MidiKind::Note,
                channel: 1,
                number: 40,
                value: 100
            })
        );
        assert_eq!(parse(&[0x90, 40, 0]).map(|m| m.value), Some(0));
        assert_eq!(parse(&[0x80, 40, 64]).map(|m| m.value), Some(0));
        assert_eq!(
            parse(&[0xB0, 1, 127]),
            Some(MidiMsg {
                kind: MidiKind::Cc,
                channel: 0,
                number: 1,
                value: 127
            })
        );
        assert_eq!(parse(&[0xE0, 0, 64]), None);
        assert_eq!(parse(&[0xF8]), None);
        assert_eq!(parse(&[0x90, 40]), None);
    }

    #[test]
    fn encodes_led_messages() {
        let m = MidiMsg {
            kind: MidiKind::Note,
            channel: 2,
            number: 9,
            value: 127,
        };
        assert_eq!(encode(m), [0x92, 9, 127]);
        assert_eq!(parse(&encode(m)), Some(m));
    }
}
