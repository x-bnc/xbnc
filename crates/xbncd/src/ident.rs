//! Ident (RFC 1413) through oidentd.
//!
//! IRC servers ask the ident server of the bouncer's machine who owns each
//! connection. oidentd answers with the system user of the process (`xbnc`)
//! unless that user's `~/.oidentd.conf` says otherwise. With `[ident]` set,
//! xBNC keeps that file up to date: one rule per open connection to an IRC
//! server, keyed by its local port, that replies with the ident (user name)
//! set for that network. Each socket is bound first, its rule written, and
//! only then connected, so the rule is there before the server can ask.
//! oidentd must allow the `xbnc` user to spoof (`scripts/ident.sh` sets it).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tracing::warn;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentConfig {
    /// The `.oidentd.conf` in the home directory of the user xBNC runs as
    /// (`/var/lib/xbnc/.oidentd.conf` for the installer's `xbnc` user).
    pub oidentd_file: PathBuf,
}

impl IdentConfig {
    pub fn validate(&self) -> anyhow::Result<()> {
        let name = self.oidentd_file.file_name().and_then(|n| n.to_str());
        if !self.oidentd_file.is_absolute() || name != Some(".oidentd.conf") {
            anyhow::bail!("ident.oidentd_file must be an absolute path ending in /.oidentd.conf");
        }
        Ok(())
    }
}

/// The open connections and their idents, mirrored to the oidentd file.
#[derive(Clone, Default)]
pub struct IdentFile {
    inner: Option<Arc<Inner>>,
}

/// Rules by (local port, connection number): the number keeps apart an
/// IPv4 and an IPv6 connection that happen to get the same port.
type Rules = BTreeMap<(u16, u64), String>;

struct Inner {
    path: PathBuf,
    rules: Mutex<Rules>,
    next: std::sync::atomic::AtomicU64,
}

/// Keeps the rule of one connection while it is alive.
pub struct IdentGuard {
    inner: Option<Arc<Inner>>,
    key: (u16, u64),
}

impl Drop for IdentGuard {
    fn drop(&mut self) {
        if let Some(inner) = &self.inner {
            let mut rules = inner.rules.lock().unwrap_or_else(|e| e.into_inner());
            if rules.remove(&self.key).is_some() {
                inner.write(&rules);
            }
        }
    }
}

/// What an ident may contain in the reply: no quotes, spaces or anything
/// the oidentd parser treats specially. Other characters are dropped.
pub fn clean_ident(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || "._-^`|[]".contains(*c))
        .take(32)
        .collect()
}

impl IdentFile {
    /// Off unless `[ident]` is set. Starts the file empty, so rules left by
    /// a previous run (whose ports are closed now) go away.
    pub fn new(cfg: Option<&IdentConfig>) -> Self {
        let Some(cfg) = cfg else {
            return Self::default();
        };
        let inner = Arc::new(Inner {
            path: cfg.oidentd_file.clone(),
            rules: Mutex::new(BTreeMap::new()),
            next: Default::default(),
        });
        inner.write(&BTreeMap::new());
        Self { inner: Some(inner) }
    }

    pub fn enabled(&self) -> bool {
        self.inner.is_some()
    }

    /// Adds the rule for a connection from local `port`. The rule goes when
    /// the guard is dropped. Without `[ident]`, or with an ident that has no
    /// usable characters, nothing is written.
    pub fn register(&self, port: u16, ident: &str) -> IdentGuard {
        let ident = clean_ident(ident);
        match &self.inner {
            Some(inner) if !ident.is_empty() => {
                let key = (
                    port,
                    inner
                        .next
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                );
                let mut rules = inner.rules.lock().unwrap_or_else(|e| e.into_inner());
                rules.insert(key, ident);
                inner.write(&rules);
                IdentGuard {
                    inner: Some(inner.clone()),
                    key,
                }
            }
            _ => IdentGuard {
                inner: None,
                key: (port, 0),
            },
        }
    }
}

impl Inner {
    /// Replaces the file in one step (write a temporary file, then rename),
    /// so oidentd never reads half of it. Readable by everyone: oidentd reads
    /// it with its own unprivileged user, and it only holds idents.
    fn write(&self, rules: &Rules) {
        if let Err(e) = write_atomic(&self.path, &render(rules)) {
            warn!(file = %self.path.display(), error = %e, "cannot write the oidentd file");
        }
    }
}

fn render(rules: &Rules) -> String {
    let mut out = String::from("# Written by xBNC ([ident] in xbnc.toml): one rule per connection to an IRC server.\n# Changes are overwritten.\n");
    for ((port, _), ident) in rules {
        out.push_str(&format!("lport {port} {{\n\treply \"{ident}\"\n}}\n"));
    }
    out
}

fn write_atomic(path: &Path, body: &str) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("conf.tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(body.as_bytes())?;
        f.sync_all()?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o644))?;
    }
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idents_are_cleaned() {
        assert_eq!(clean_ident("luis"), "luis");
        assert_eq!(clean_ident("~lu\"is }{ x"), "luisx");
        assert_eq!(clean_ident("a_b-c.d[1]"), "a_b-c.d[1]");
        assert_eq!(clean_ident("\"{}"), "");
        assert_eq!(clean_ident(&"x".repeat(80)).len(), 32);
    }

    #[test]
    fn file_follows_the_connections() {
        let dir = std::env::temp_dir().join(format!("xbnc-ident-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(".oidentd.conf");
        std::fs::write(&path, "lport 1 {\n\treply \"stale\"\n}\n").unwrap();
        let f = IdentFile::new(Some(&IdentConfig {
            oidentd_file: path.clone(),
        }));
        let read = || std::fs::read_to_string(&path).unwrap();
        assert!(!read().contains("stale"), "a new run starts empty");
        let a = f.register(40001, "luis");
        let b = f.register(40002, "ana");
        let none = f.register(40003, "\"\"");
        assert!(read().contains("lport 40001 {\n\treply \"luis\"\n}"));
        assert!(read().contains("lport 40002 {\n\treply \"ana\"\n}"));
        assert!(!read().contains("40003"));
        drop(a);
        assert!(!read().contains("luis"));
        assert!(read().contains("ana"));
        drop(none);
        drop(b);
        assert!(!read().contains("lport"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o644);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn off_without_config() {
        let f = IdentFile::new(None);
        assert!(!f.enabled());
        let _g = f.register(1, "luis");
    }

    #[test]
    fn config_needs_the_oidentd_file() {
        let ok = IdentConfig {
            oidentd_file: "/var/lib/xbnc/.oidentd.conf".into(),
        };
        assert!(ok.validate().is_ok());
        for bad in ["relative/.oidentd.conf", "/var/lib/xbnc/other.conf"] {
            let c = IdentConfig {
                oidentd_file: bad.into(),
            };
            assert!(c.validate().is_err(), "{bad}");
        }
    }
}
