use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use blast_core::rtrb;

use crate::journal;

// [VMC-01]
pub const VIRTUAL_DEVICE: &str = "@virtuel";
// [VMC-02]
pub const SOURCE_LABEL: &str = "BLAST — antenne";
// [VMC-03]
const SINK: &str = "blast_antenne";
const SOURCE: &str = "blast_antenne_micro";
// [VMC-04]
const MAX_BACKLOG_MS: usize = 250;
const KEEP_BACKLOG_MS: usize = 100;

// [VMC-05]
pub fn available() -> bool {
    cfg!(target_os = "linux") && runs("pactl") && runs("pacat")
}

fn runs(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn pactl(args: &[&str]) -> Result<String, String> {
    let out = Command::new("pactl")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("pactl introuvable ({e}) : installez pulseaudio-utils"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

// [VMC-06]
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
}

// [VMC-07]
pub struct VirtualMic {
    modules: Vec<String>,
    child: Option<Child>,
    stop: Arc<AtomicBool>,
    feeder: Option<JoinHandle<()>>,
}

impl VirtualMic {
    // [VMC-08]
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
            feeder: None,
        };
        let sink_name = format!("sink_name={SINK}");
        let sink_rate = format!("rate={rate}");
        me.modules.push(pactl(&[
            "load-module",
            "module-null-sink",
            &sink_name,
            &sink_rate,
            "channels=2",
            "sink_properties='device.description=\"BLAST antenne (sortie)\"'",
        ])?);
        let master = format!("master={SINK}.monitor");
        let source_name = format!("source_name={SOURCE}");
        let props = format!("source_properties='device.description=\"{SOURCE_LABEL}\"'");
        me.modules.push(pactl(&[
            "load-module",
            "module-remap-source",
            &master,
            &source_name,
            &props,
        ])?);
        let mut child = Command::new("pacat")
            .args([
                "--playback",
                &format!("--device={SINK}"),
                "--raw",
                "--format=float32le",
                &format!("--rate={rate}"),
                "--channels=2",
                "--latency-msec=40",
                "--client-name=BLAST",
                "--stream-name=antenne",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("pacat introuvable ({e}) : installez pulseaudio-utils"))?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| "pacat : entrée indisponible".to_string())?;
        me.child = Some(child);
        let stop = me.stop.clone();
        let max = rate as usize * 2 * MAX_BACKLOG_MS / 1000;
        let keep = rate as usize * 2 * KEEP_BACKLOG_MS / 1000;
        let feeder = thread::Builder::new()
            .name("blast-entree-virtuelle".into())
            .spawn(move || {
                let mut bytes = Vec::with_capacity(8192);
                while !stop.load(Ordering::Relaxed) {
                    let n = ring.slots();
                    if n > max {
                        if let Ok(c) = ring.read_chunk((n - keep) & !1) {
                            c.commit_all();
                        }
                        continue;
                    }
                    if n < 2 {
                        thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    let Ok(chunk) = ring.read_chunk(n & !1) else {
                        continue;
                    };
                    let (a, b) = chunk.as_slices();
                    bytes.clear();
                    for s in a.iter().chain(b) {
                        bytes.extend_from_slice(&s.to_le_bytes());
                    }
                    chunk.commit_all();
                    if let Err(e) = stdin.write_all(&bytes) {
                        journal::error(format!("entrée virtuelle : pacat arrêté ({e})"));
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        me.feeder = Some(feeder);
        journal::info(format!("entrée virtuelle « {SOURCE_LABEL} » créée"));
        Ok(me)
    }
}

// [VMC-09]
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_feeds_and_removes_the_virtual_input() {
        if !available() || pactl(&["info"]).is_err() {
            return;
        }
        let (mut tx, rx) = rtrb::RingBuffer::<f32>::new(48_000);
        let mic = VirtualMic::start(rx, 48_000).unwrap();
        let sources = pactl(&["list", "short", "sources"]).unwrap();
        assert!(sources.contains(SOURCE), "{sources}");
        for i in 0..9_600 {
            let _ = tx.push(if i % 2 == 0 { 0.25 } else { -0.25 });
        }
        thread::sleep(Duration::from_millis(100));
        assert!(tx.slots() > 40_000, "le son part vers pacat");
        drop(mic);
        let sources = pactl(&["list", "short", "sources"]).unwrap();
        assert!(!sources.contains(SOURCE), "entrée retirée à l'arrêt");
    }
}
