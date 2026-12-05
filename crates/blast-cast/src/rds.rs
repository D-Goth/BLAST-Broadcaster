use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::thread;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use serde::{Deserialize, Serialize};

// [RDS-01]
pub const PS_LEN: usize = 8;
pub const RT_LEN: usize = 64;

// [RDS-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RdsProtocol {
    Text,
    Uecp,
}

// [RDS-03]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdsTarget {
    Tcp { host: String, port: u16 },
    Serial { path: String, baud: u32 },
}

// [RDS-04]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdsStatus {
    Connecting,
    Connected,
    Sent(String),
    Error(String),
}

// [RDS-05]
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
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        'ÿ' => 'y',
        'œ' => 'o',
        'Œ' => 'O',
        'æ' => 'a',
        'Æ' => 'A',
        '’' | '‘' => '\'',
        '“' | '”' | '«' | '»' => '"',
        '–' | '—' => '-',
        '…' => '.',
        c if c.is_ascii_graphic() || c == ' ' => c,
        c if c.is_whitespace() => ' ',
        _ => return None,
    })
}

// [RDS-06]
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
        if out.len() == max {
            break;
        }
        out.push(c);
    }
    out.trim_end().to_string()
}

// [RDS-07]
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
        'Ñ' => 0x8A,
        'Ç' => 0x8B,
        'ß' => 0x8D,
        'â' => 0x90,
        'ä' => 0x91,
        'ê' => 0x92,
        'ë' => 0x93,
        'î' => 0x94,
        'ï' => 0x95,
        'ô' => 0x96,
        'ö' => 0x97,
        'û' => 0x98,
        'ü' => 0x99,
        'ñ' => 0x9A,
        'ç' => 0x9B,
        'Á' => 0xC0,
        'À' => 0xC1,
        'É' => 0xC2,
        'È' => 0xC3,
        'Í' => 0xC4,
        'Ì' => 0xC5,
        'Ó' => 0xC6,
        'Ò' => 0xC7,
        'Ú' => 0xC8,
        'Ù' => 0xC9,
        'Â' => 0xD0,
        'Ä' => 0xD1,
        'Ê' => 0xD2,
        'Ë' => 0xD3,
        'Î' => 0xD4,
        'Ï' => 0xD5,
        'Ô' => 0xD6,
        'Ö' => 0xD7,
        'Û' => 0xD8,
        'Ü' => 0xD9,
        c => fold(c).filter(char::is_ascii).map(|c| c as u8)?,
    })
}

// [RDS-08]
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
    }
    while out.last() == Some(&b' ') {
        out.pop();
    }
    out
}

// [RDS-09]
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
    !crc
}

// [RDS-10]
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
    }
    out.push(0xFF);
    out
}

// [RDS-11]
pub fn uecp_ps(ps: &str) -> Vec<u8> {
    let mut text = rds_text(ps, PS_LEN);
    text.resize(PS_LEN, b' ');
    let mut msg = vec![0x02, 0x00, 0x00];
    msg.extend_from_slice(&text);
    uecp_frame(&msg)
}

// [RDS-12]
pub fn uecp_rt(rt: &str, toggle: bool) -> Vec<u8> {
    let text = rds_text(rt, RT_LEN);
    let mut msg = vec![0x0A, 0x00, 0x00, (text.len() + 1) as u8, u8::from(toggle)];
    msg.extend_from_slice(&text);
    uecp_frame(&msg)
}

// [RDS-13]
pub fn text_commands(ps: &str, rt: &str) -> Vec<u8> {
    format!(
        "PS={}\r\nRT={}\r\n",
        ascii_text(ps, PS_LEN),
        ascii_text(rt, RT_LEN)
    )
    .into_bytes()
}

// [RDS-14]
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
    if title.trim().is_empty() && artist.trim().is_empty() {
        station.trim().to_string()
    } else {
        out.to_string()
    }
}

// [RDS-15]
enum Link {
    Tcp(TcpStream),
    Serial(Box<dyn serialport::SerialPort>),
}

impl Link {
    fn open(target: &RdsTarget) -> Result<Self, String> {
        match target {
            RdsTarget::Tcp { host, port } => {
                let addr = (host.trim(), *port)
                    .to_socket_addrs()
                    .map_err(|e| format!("adresse {host}:{port} : {e}"))?
                    .next()
                    .ok_or_else(|| format!("adresse {host}:{port} introuvable"))?;
                let s = TcpStream::connect_timeout(&addr, Duration::from_secs(4))
                    .map_err(|e| format!("connexion à {host}:{port} : {e}"))?;
                let _ = s.set_write_timeout(Some(Duration::from_secs(4)));
                let _ = s.set_nodelay(true);
                Ok(Link::Tcp(s))
            }
            RdsTarget::Serial { path, baud } => serialport::new(path.trim(), *baud)
                .timeout(Duration::from_secs(2))
                .open()
                .map(Link::Serial)
                .map_err(|e| format!("port série {path} : {e}")),
        }
    }

    fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        match self {
            Link::Tcp(s) => s.write_all(bytes).and_then(|_| s.flush()),
            Link::Serial(s) => s.write_all(bytes).and_then(|_| s.flush()),
        }
    }
}

// [RDS-16]
#[derive(Debug, Clone, PartialEq, Eq)]
struct Texts {
    ps: String,
    rt: String,
}

// [RDS-17]
pub struct RdsSender {
    tx: Sender<Option<(String, String)>>,
}

impl RdsSender {
    pub fn start(
        target: RdsTarget,
        protocol: RdsProtocol,
        status: impl Fn(RdsStatus) + Send + 'static,
    ) -> Self {
        let (tx, rx) = crossbeam_channel::unbounded();
        thread::spawn(move || run(target, protocol, rx, status));
        Self { tx }
    }

    pub fn set(&self, ps: &str, rt: &str) {
        let _ = self.tx.send(Some((ps.to_string(), rt.to_string())));
    }
}

impl Drop for RdsSender {
    fn drop(&mut self) {
        let _ = self.tx.send(None);
    }
}

// [RDS-18]
const RESEND_EVERY: Duration = Duration::from_secs(60);
const RETRY_MAX: Duration = Duration::from_secs(30);

// [RDS-19]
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

// [RDS-21]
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
        .map_err(|e| format!("envoi : {e}"))
}

// [RDS-20]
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
    let mut toggle = false;
    loop {
        let wait = if link.is_none() {
            next_try.saturating_duration_since(Instant::now())
        } else {
            RESEND_EVERY.saturating_sub(last_sent.elapsed())
        };
        match rx.recv_timeout(wait) {
            Ok(Some((ps, rt))) => {
                let t = Texts { ps, rt };
                if texts.as_ref() != Some(&t) {
                    texts = Some(t);
                    dirty = true;
                    toggle = !toggle;
                }
            }
            Ok(None) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => dirty = true,
        }
        if link.is_none() {
            if Instant::now() < next_try {
                continue;
            }
            status(RdsStatus::Connecting);
            match Link::open(&target) {
                Ok(l) => {
                    link = Some(l);
                    retry = Duration::from_secs(2);
                    dirty = true;
                    status(RdsStatus::Connected);
                }
                Err(e) => {
                    status(RdsStatus::Error(e));
                    next_try = Instant::now() + retry;
                    retry = (retry * 2).min(RETRY_MAX);
                    continue;
                }
            }
        }
        let (Some(l), Some(t)) = (link.as_mut(), texts.as_ref()) else {
            continue;
        };
        if !dirty {
            continue;
        }
        match l.send(&encode(protocol, t, toggle)) {
            Ok(()) => {
                dirty = false;
                last_sent = Instant::now();
                status(RdsStatus::Sent(t.rt.clone()));
            }
            Err(e) => {
                link = None;
                status(RdsStatus::Error(format!("envoi : {e}")));
                next_try = Instant::now() + retry;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;

    #[test]
    fn ascii_text_folds_accents_and_strips_controls() {
        assert_eq!(
            ascii_text("Électro\r\nRT=pirate  «Noël»", 64),
            "Electro RT=pirate \"Noel\""
        );
        assert_eq!(ascii_text("BLACK-LAB RADIO", PS_LEN), "BLACK-LA");
    }

    #[test]
    fn rds_charset_keeps_french_letters() {
        assert_eq!(
            rds_text("été à Noël", 64),
            vec![0x82, b't', 0x82, b' ', 0x81, b' ', b'N', b'o', 0x93, b'l']
        );
        assert_eq!(rds_text("a\u{7}b", 64), b"ab".to_vec());
    }

    #[test]
    fn uecp_frames_are_stuffed_and_checked() {
        let f = uecp_frame(&[0x02, 0xFE, 0xFF]);
        assert_eq!(f.first(), Some(&0xFE));
        assert_eq!(f.last(), Some(&0xFF));
        let inner = &f[1..f.len() - 1];
        assert!(!inner.iter().any(|&b| b == 0xFE || b == 0xFF));
        let mut raw = Vec::new();
        let mut it = inner.iter();
        while let Some(&b) = it.next() {
            raw.push(if b == 0xFD {
                0xFD + it.next().copied().unwrap()
            } else {
                b
            });
        }
        let (body, crc) = raw.split_at(raw.len() - 2);
        assert_eq!(body, &[0, 0, 0, 3, 0x02, 0xFE, 0xFF]);
        assert_eq!(u16::from_be_bytes([crc[0], crc[1]]), crc_ccitt(body));
    }

    #[test]
    fn uecp_ps_is_padded_and_rt_carries_its_length() {
        let ps = uecp_ps("BLAST");
        assert_eq!(&ps[5..8], &[0x02, 0x00, 0x00]);
        assert_eq!(&ps[8..16], b"BLAST   ");
        let rt = uecp_rt("Void Relay", true);
        assert_eq!(rt[4], 15);
        assert_eq!(&rt[5..10], &[0x0A, 0x00, 0x00, 11, 0x01]);
    }

    #[test]
    fn radiotext_template() {
        let t = "{artiste} - {titre} · sur {station}";
        assert_eq!(
            render_radiotext(t, "D-Goth", "Void Relay", "Black-Lab"),
            "D-Goth - Void Relay · sur Black-Lab"
        );
        assert_eq!(
            render_radiotext("{artiste} - {titre}", "", "Meteo", "Black-Lab"),
            "Meteo"
        );
        assert_eq!(render_radiotext(t, "", "", "Black-Lab"), "Black-Lab");
    }

    #[test]
    fn sender_writes_text_commands_over_tcp() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let (stx, srx) = crossbeam_channel::unbounded();
        let s = RdsSender::start(
            RdsTarget::Tcp {
                host: "127.0.0.1".into(),
                port,
            },
            RdsProtocol::Text,
            move |st| {
                let _ = stx.send(st);
            },
        );
        s.set("BLAST", "D-Goth - Void Relay");
        let (mut conn, _) = server.accept().unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let mut buf = vec![0; 128];
        let mut got = Vec::new();
        while !got.ends_with(b"Relay\r\n") {
            let n = conn.read(&mut buf).unwrap();
            assert!(n > 0);
            got.extend_from_slice(&buf[..n]);
        }
        assert_eq!(got, b"PS=BLAST\r\nRT=D-Goth - Void Relay\r\n");
        let sent = srx
            .iter()
            .find(|s| matches!(s, RdsStatus::Sent(_)))
            .unwrap();
        assert_eq!(sent, RdsStatus::Sent("D-Goth - Void Relay".into()));
    }
}
