use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

// [AUA-01]
pub const MAGIC_SERVER: &[u8; 4] = b"BLAU";
pub const MAGIC_CLIENT: &[u8; 4] = b"BLAC";
pub const VERSION: u8 = 1;
// [AUA-02]
pub const FORMAT_F32: u8 = 1;
pub const FORMAT_S16: u8 = 2;
// [AUA-03]
pub const FRAME_AUDIO: u8 = 1;
pub const FRAME_TITLE: u8 = 2;
// [AUA-04]
pub const DEFAULT_PORT: u16 = 4460;
// [AUA-05]
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(3);
const WRITE_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_BACKLOG_MS: usize = 200;
const KEEP_BACKLOG_MS: usize = 40;
const MAX_TITLE: usize = 512;

// [AUA-06]
#[derive(Debug, Clone)]
pub struct AuraAudioConfig {
    pub network: bool,
    pub port: u16,
    pub password: Option<String>,
    pub rate: u32,
}

// [AUA-07]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuraAudioStatus {
    pub listening: Option<String>,
    pub client: Option<String>,
    pub error: Option<String>,
}

// [AUA-08]
pub fn digest(nonce: &[u8], password: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(nonce);
    h.update(password.as_bytes());
    h.finalize().into()
}

// [AUA-09]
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
    out
}

// [AUA-10]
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
    }
}

// [AUA-11]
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

// [AUA-12]
pub struct AuraAudioServer {
    stop: Arc<AtomicBool>,
    title: Arc<Mutex<String>>,
    title_gen: Arc<AtomicU64>,
    status: Arc<Mutex<AuraAudioStatus>>,
    thread: Option<JoinHandle<()>>,
}

impl AuraAudioServer {
    // [AUA-13]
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
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let status = Arc::new(Mutex::new(AuraAudioStatus {
            listening: Some(format!("{ip}:{}", cfg.port)),
            ..Default::default()
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let title = Arc::new(Mutex::new(String::new()));
        let title_gen = Arc::new(AtomicU64::new(0));
        let worker = Worker {
            listener,
            ring,
            format: if cfg.network { FORMAT_S16 } else { FORMAT_F32 },
            rate: cfg.rate,
            password,
            stop: stop.clone(),
            title: title.clone(),
            title_gen: title_gen.clone(),
            status: status.clone(),
        };
        let thread = thread::Builder::new()
            .name("blast-aura-audio".into())
            .spawn(move || worker.run())
            .map_err(|e| e.to_string())?;
        Ok(Self {
            stop,
            title,
            title_gen,
            status,
            thread: Some(thread),
        })
    }

    pub fn set_title(&self, title: &str) {
        if let Ok(mut t) = self.title.lock() {
            if *t != title {
                *t = title.to_string();
                self.title_gen.fetch_add(1, Ordering::Release);
            }
        }
    }

    pub fn status(&self) -> AuraAudioStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

impl Drop for AuraAudioServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Worker {
    listener: TcpListener,
    ring: rtrb::Consumer<f32>,
    format: u8,
    rate: u32,
    password: Option<String>,
    stop: Arc<AtomicBool>,
    title: Arc<Mutex<String>>,
    title_gen: Arc<AtomicU64>,
    status: Arc<Mutex<AuraAudioStatus>>,
}

impl Worker {
    fn set_status(&self, f: impl FnOnce(&mut AuraAudioStatus)) {
        if let Ok(mut s) = self.status.lock() {
            f(&mut s);
        }
    }

    fn drain(&mut self, keep: usize) {
        let n = self.ring.slots();
        if n > keep {
            if let Ok(c) = self.ring.read_chunk((n - keep) & !1) {
                c.commit_all();
            }
        }
    }

    // [AUA-14]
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
        hello.push(2);
        hello.push(u8::from(self.password.is_some()));
        hello.extend_from_slice(&self.rate.to_le_bytes());
        hello.extend_from_slice(&n);
        s.write_all(&hello).map_err(|e| e.to_string())?;
        let mut answer = [0u8; 37];
        s.read_exact(&mut answer).map_err(|e| e.to_string())?;
        let ok_magic = &answer[..4] == MAGIC_CLIENT && answer[4] == VERSION;
        let ok_auth = match &self.password {
            Some(p) => answer[5..] == digest(&n, p),
            None => true,
        };
        let ok = ok_magic && ok_auth;
        s.write_all(&[u8::from(!ok)]).map_err(|e| e.to_string())?;
        if !ok {
            return Err(if ok_magic {
                "mot de passe refusé".into()
            } else {
                "client inconnu".into()
            });
        }
        s.set_read_timeout(None).map_err(|e| e.to_string())?;
        Ok(())
    }

    // [AUA-15]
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
                        Ok(()) => {
                            let who = peer.to_string();
                            self.set_status(|st| {
                                st.client = Some(who.clone());
                                st.error = None;
                            });
                            self.drain(0);
                            sent_gen = u64::MAX;
                            client = Some((s, who));
                        }
                        Err(e) => self.set_status(|st| st.error = Some(format!("{peer} : {e}"))),
                    },
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                    Err(e) => self.set_status(|st| st.error = Some(e.to_string())),
                }
            }
            let Some((stream, _)) = client.as_mut() else {
                self.drain(0);
                thread::sleep(Duration::from_millis(20));
                continue;
            };
            let mut failed = false;
            let gen = self.title_gen.load(Ordering::Acquire);
            if gen != sent_gen {
                let title = self.title.lock().map(|t| t.clone()).unwrap_or_default();
                encode_title(&title, &mut frame);
                failed = stream.write_all(&frame).is_err();
                sent_gen = gen;
            }
            if self.ring.slots() > max {
                self.drain(keep);
            }
            let n = self.ring.slots() & !1;
            if !failed && n >= 2 {
                if let Ok(chunk) = self.ring.read_chunk(n) {
                    let (a, b) = chunk.as_slices();
                    let mut all = Vec::with_capacity(n);
                    all.extend_from_slice(a);
                    all.extend_from_slice(b);
                    chunk.commit_all();
                    encode_audio(&all, self.format, &mut frame);
                    failed = stream.write_all(&frame).is_err();
                }
            } else if !failed {
                thread::sleep(Duration::from_millis(5));
            }
            if failed {
                client = None;
                self.set_status(|st| st.client = None);
            }
        }
    }
}

// [AUA-16]
pub struct AuraAudioClient {
    stream: TcpStream,
    pub format: u8,
    pub rate: u32,
    pub channels: u8,
}

// [AUA-17]
#[derive(Debug, PartialEq)]
pub enum AuraFrame {
    Audio(Vec<f32>),
    Title(String),
}

impl AuraAudioClient {
    // [AUA-18]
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
            return Err("ce n'est pas un BLAST compatible".into());
        }
        let rate = u32::from_le_bytes([hello[8], hello[9], hello[10], hello[11]]);
        let mut answer = Vec::with_capacity(37);
        answer.extend_from_slice(MAGIC_CLIENT);
        answer.push(VERSION);
        answer.extend_from_slice(&digest(&hello[12..28], password));
        stream.write_all(&answer).map_err(|e| e.to_string())?;
        let mut st = [0u8; 1];
        stream.read_exact(&mut st).map_err(|e| e.to_string())?;
        if st[0] != 0 {
            return Err("connexion refusée (mot de passe ?)".into());
        }
        Ok(Self {
            stream,
            format: hello[5],
            channels: hello[6],
            rate,
        })
    }

    // [AUA-19]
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
            .map_err(|e| e.to_string())?;
        match head[0] {
            FRAME_AUDIO if self.format == FORMAT_S16 => Ok(AuraFrame::Audio(
                body.chunks_exact(2)
                    .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / i16::MAX as f32)
                    .collect(),
            )),
            FRAME_AUDIO => Ok(AuraFrame::Audio(
                body.chunks_exact(4)
                    .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                    .collect(),
            )),
            FRAME_TITLE => Ok(AuraFrame::Title(
                String::from_utf8_lossy(&body)
                    .chars()
                    .filter(|c| !c.is_control())
                    .collect(),
            )),
            _ => Err("trame inconnue".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(
        network: bool,
        password: Option<&str>,
    ) -> (AuraAudioServer, rtrb::Producer<f32>, u16) {
        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let (tx, rx) = rtrb::RingBuffer::<f32>::new(48_000);
        let s = AuraAudioServer::start(
            rx,
            AuraAudioConfig {
                network,
                port,
                password: password.map(String::from),
                rate: 44_100,
            },
        )
        .unwrap();
        (s, tx, port)
    }

    fn audio_until(c: &mut AuraAudioClient, want: usize) -> Vec<f32> {
        let mut got = Vec::new();
        while got.len() < want {
            if let AuraFrame::Audio(a) = c.read_frame().unwrap() {
                got.extend(a);
            }
        }
        got
    }

    #[test]
    fn local_stream_sends_raw_floats_and_titles() {
        let (s, mut tx, port) = server(false, None);
        let mut c =
            AuraAudioClient::connect(&format!("127.0.0.1:{port}"), "", HANDSHAKE_TIMEOUT).unwrap();
        assert_eq!((c.format, c.rate, c.channels), (FORMAT_F32, 44_100, 2));
        s.set_title("Ghost — Mary on a Cross");
        let title = loop {
            if let AuraFrame::Title(t) = c.read_frame().unwrap() {
                if !t.is_empty() {
                    break t;
                }
            }
        };
        assert_eq!(title, "Ghost — Mary on a Cross");
        thread::sleep(Duration::from_millis(50));
        for i in 0..200 {
            tx.push(i as f32 / 1000.0).unwrap();
        }
        let got = audio_until(&mut c, 200);
        assert_eq!(
            got[..200].to_vec(),
            (0..200).map(|i| i as f32 / 1000.0).collect::<Vec<_>>()
        );
        assert!(s.status().client.is_some());
    }

    #[test]
    fn network_stream_needs_the_password_and_sends_16_bits() {
        let (_s, mut tx, port) = server(true, Some("secret"));
        let addr = format!("127.0.0.1:{port}");
        assert!(AuraAudioClient::connect(&addr, "faux", HANDSHAKE_TIMEOUT).is_err());
        let mut c = AuraAudioClient::connect(&addr, "secret", HANDSHAKE_TIMEOUT).unwrap();
        assert_eq!(c.format, FORMAT_S16);
        thread::sleep(Duration::from_millis(50));
        for _ in 0..100 {
            tx.push(0.5).unwrap();
            tx.push(-0.5).unwrap();
        }
        let got = audio_until(&mut c, 200);
        assert!((got[0] - 0.5).abs() < 1e-3 && (got[1] + 0.5).abs() < 1e-3);
    }

    #[test]
    fn network_without_password_is_refused() {
        let (_tx, rx) = rtrb::RingBuffer::<f32>::new(16);
        let r = AuraAudioServer::start(
            rx,
            AuraAudioConfig {
                network: true,
                port: 0,
                password: None,
                rate: 48_000,
            },
        );
        assert!(r.is_err());
    }
}
