use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

// [SSH-01]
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

impl Default for SshSettings {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 22,
            user: String::new(),
            key: None,
            config_path: "/etc/icecast2/icecast.xml".into(),
            service: "icecast2".into(),
            log_dir: "/var/log/icecast2".into(),
            sudo: true,
        }
    }
}

// [SSH-02]
const BACKUPS_KEPT: usize = 10;
const TIMEOUT: Duration = Duration::from_secs(25);

// [SSH-03]
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

// [SSH-04]
fn valid_host(h: &str) -> bool {
    !h.is_empty()
        && h.len() <= 253
        && !h.starts_with('-')
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']' | '_'))
}

fn valid_user(u: &str) -> bool {
    !u.is_empty()
        && u.len() <= 64
        && !u.starts_with('-')
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

fn valid_path(p: &str) -> bool {
    p.starts_with('/') && p.len() <= 512 && !p.chars().any(char::is_control) && !p.contains("/../")
}

fn valid_service(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '-'))
}

impl SshSettings {
    // [SSH-05]
    pub fn enabled(&self) -> bool {
        !self.host.trim().is_empty()
    }

    // [SSH-06]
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
        }
        if !valid_user(&self.user) {
            return Err("Identifiant SSH invalide (lettres, chiffres, _ - . seulement).".into());
        }
        if self.port == 0 {
            self.port = 22;
        }
        if !valid_path(&self.config_path) {
            return Err("Chemin de icecast.xml invalide : chemin absolu sur le serveur (/etc/icecast2/icecast.xml).".into());
        }
        if !valid_path(&self.log_dir) {
            return Err(
                "Dossier des journaux invalide : chemin absolu sur le serveur (/var/log/icecast2)."
                    .into(),
            );
        }
        if !valid_service(&self.service) {
            return Err("Nom du service invalide (icecast2).".into());
        }
        if let Some(k) = &self.key {
            if !k.is_file() {
                return Err(format!("Clé privée introuvable : {}", k.display()));
            }
        }
        Ok(())
    }

    fn sudo(&self) -> &'static str {
        if self.sudo {
            "sudo -n "
        } else {
            ""
        }
    }

    // [SSH-07]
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
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        if let Some(k) = &self.key {
            a.push("-i".into());
            a.push(k.display().to_string());
            a.push("-o".into());
            a.push("IdentitiesOnly=yes".into());
        }
        a.push("--".into());
        a.push(format!("{}@{}", self.user, self.host));
        a.push(remote.into());
        a
    }

    // [SSH-08]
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
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "Client SSH introuvable : installe OpenSSH (Windows : Paramètres → Système → Fonctionnalités facultatives → Client OpenSSH).".to_string()
            } else {
                format!("lancement de ssh : {e}")
            }
        })?;
        if let (Some(mut stdin), Some(data)) = (child.stdin.take(), input) {
            thread::spawn(move || {
                let _ = stdin.write_all(&data);
            });
        }
        let mut out = child.stdout.take();
        let mut err = child.stderr.take();
        let out_t = thread::spawn(move || {
            let mut s = Vec::new();
            if let Some(o) = out.as_mut() {
                let _ = o.take(8 * 1024 * 1024).read_to_end(&mut s);
            }
            s
        });
        let err_t = thread::spawn(move || {
            let mut s = Vec::new();
            if let Some(e) = err.as_mut() {
                let _ = e.take(64 * 1024).read_to_end(&mut s);
            }
            s
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) if start.elapsed() > TIMEOUT => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{} ne répond pas (délai dépassé).", self.host));
                }
                Ok(None) => thread::sleep(Duration::from_millis(40)),
                Err(e) => return Err(e.to_string()),
            }
        };
        let stdout = String::from_utf8_lossy(&out_t.join().unwrap_or_default()).into_owned();
        let stderr = String::from_utf8_lossy(&err_t.join().unwrap_or_default()).into_owned();
        if status.success() {
            Ok(stdout)
        } else {
            Err(explain(&stderr, &self.host))
        }
    }

    // [SSH-09]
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
        let state = lines.next().unwrap_or("").trim();
        let sudo = if self.sudo {
            match self.run(
                &format!("sudo -n -l systemctl restart {}", quote(&self.service)),
                None,
            ) {
                Ok(_) => "sudo sans mot de passe OK",
                Err(_) => "⚠ sudo demande un mot de passe : démarrer, arrêter et modifier la configuration échoueront",
            }
        } else {
            "sans sudo"
        };
        Ok(match state {
            "active" => format!("SSH OK · service {} actif · {sudo}", self.service),
            "" | "unknown" => format!("SSH OK · service {} introuvable · {sudo}", self.service),
            s => format!("SSH OK · service {} : {s} · {sudo}", self.service),
        })
    }

    // [SSH-10]
    pub fn read_config(&self) -> Result<String, String> {
        self.run(
            &format!("{}cat {}", self.sudo(), quote(&self.config_path)),
            None,
        )
    }

    // [SSH-11]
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

    // [SSH-12]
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
            "start" => "Icecast lancé sur le serveur.",
            "stop" => "Icecast arrêté sur le serveur.",
            _ => "Icecast redémarré sur le serveur.",
        }
        .into())
    }

    // [SSH-13]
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
            ),
            _ => return Err("Journal inconnu.".into()),
        };
        self.run(&cmd, None)
    }

    // [SSH-14]
    pub fn label(&self) -> String {
        format!("{}@{}:{}", self.user, self.host, self.config_path)
    }
}

// [SSH-15]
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
        );
    }
    if e.contains("a password is required") || e.contains("sudo: a terminal is required") {
        return "sudo demande un mot de passe : autorise l'utilisateur à lancer systemctl, cat, tee, cp et rm sans mot de passe (voir la documentation), ou décoche sudo.".into();
    }
    if e.contains("Could not resolve hostname") {
        return format!("Adresse {host} introuvable.");
    }
    if e.contains("Connection refused") {
        return format!("{host} refuse la connexion SSH (port fermé ?).");
    }
    if e.contains("timed out") {
        return format!("{host} ne répond pas (délai dépassé).");
    }
    let last: String = e
        .lines()
        .last()
        .unwrap_or("échec de la commande")
        .chars()
        .take(300)
        .collect();
    format!("SSH : {last}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s() -> SshSettings {
        SshSettings {
            host: "radio.black-lab.fr".into(),
            user: "blast".into(),
            ..SshSettings::default()
        }
    }

    #[test]
    fn quoting_neutralizes_shell() {
        assert_eq!(quote("/etc/ice cast.xml"), "'/etc/ice cast.xml'");
        assert_eq!(quote("a'; rm -rf / #"), "'a'\\''; rm -rf / #'");
    }

    #[test]
    fn rejects_option_injection_and_bad_values() {
        let mut x = s();
        assert!(x.normalize().is_ok());
        x.host = "-oProxyCommand=evil".into();
        assert!(x.normalize().is_err());
        let mut x = s();
        x.user = "root;id".into();
        assert!(x.normalize().is_err());
        let mut x = s();
        x.config_path = "etc/icecast.xml".into();
        assert!(x.normalize().is_err());
        let mut x = s();
        x.service = "icecast2; reboot".into();
        assert!(x.normalize().is_err());
        let mut x = SshSettings::default();
        assert!(x.normalize().is_ok());
        assert!(!x.enabled());
    }

    #[test]
    fn arguments_end_options_before_the_target() {
        let a = s().args("cat '/etc/icecast2/icecast.xml'");
        let dash = a.iter().position(|x| x == "--").unwrap();
        assert_eq!(a[dash + 1], "blast@radio.black-lab.fr");
        assert!(a.contains(&"BatchMode=yes".to_string()));
        assert!(a.contains(&"StrictHostKeyChecking=accept-new".to_string()));
        assert_eq!(a.last().unwrap(), "cat '/etc/icecast2/icecast.xml'");
    }

    #[test]
    fn explains_common_failures() {
        assert!(explain(
            "@@@ WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED! @@@",
            "vps"
        )
        .contains("empreinte"));
        assert!(
            explain("blast@vps: Permission denied (publickey).", "vps").contains("Clé SSH refusée")
        );
        assert!(explain("sudo: a password is required", "vps").contains("sudo"));
    }

    #[test]
    fn log_commands_are_bounded() {
        let x = s();
        assert!(x.log("../../etc/shadow", 10).is_err());
        assert!(x.power("reboot").is_err());
    }
}
