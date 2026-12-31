use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use rand::RngCore;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tokio::time::sleep;

use super::client::{ControlClient, ControlError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchConfig {
    pub binary_path: String,
    pub port: u16,
    pub open_sample: bool,
}

impl Default for LaunchConfig {
    fn default() -> Self {
        Self {
            binary_path: detect_wordcraft_binary(),
            port: 19321,
            open_sample: false,
        }
    }
}

pub fn detect_wordcraft_binary() -> String {
    #[cfg(target_os = "windows")]
    let candidates = [
        "wordcraft.exe",
        r"C:\Program Files\WordCraft\wordcraft.exe",
    ];
    #[cfg(target_os = "macos")]
    let candidates = [
        "/Applications/WordCraft.app/Contents/MacOS/wordcraft",
        "/usr/local/bin/wordcraft",
        "wordcraft",
    ];
    #[cfg(all(unix, not(target_os = "macos")))]
    let candidates = ["/usr/bin/wordcraft", "/usr/local/bin/wordcraft", "wordcraft"];

    for cand in candidates {
        if PathBuf::from(cand).exists() {
            return cand.to_string();
        }
    }
    "wordcraft".to_string()
}

pub fn generate_hex_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub struct WordCraftLauncher {
    child: Mutex<Option<Child>>,
    token_file: Mutex<Option<PathBuf>>,
}

impl Default for WordCraftLauncher {
    fn default() -> Self {
        Self::new()
    }
}

impl WordCraftLauncher {
    pub fn new() -> Self {
        Self {
            child: Mutex::new(None),
            token_file: Mutex::new(None),
        }
    }

    /// Spawn WordCraft with `--control <port> --control-token-file <path>` and wait until ready.
    pub async fn launch_and_connect(
        &self,
        config: &LaunchConfig,
        client: &ControlClient,
    ) -> Result<String, ControlError> {
        let token = generate_hex_token();
        let token_path = write_secure_token_file(config.port, &token)?;

        let mut cmd = Command::new(&config.binary_path);
        cmd.arg("--control")
            .arg(config.port.to_string())
            .arg("--control-token-file")
            .arg(&token_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if config.open_sample {
            cmd.arg("--sample");
        }

        // Reap any previously exited WordCraft child process to avoid zombies.
        {
            let mut prev = self.child.lock().await;
            if let Some(ref mut old) = *prev {
                let _ = old.try_wait();
            }
        }

        let spawned = cmd.spawn().map_err(|e| {
            ControlError::ConnectFailed(
                config.port,
                format!("Failed to launch '{}': {e}", config.binary_path),
            )
        })?;

        *self.child.lock().await = Some(spawned);
        *self.token_file.lock().await = Some(token_path);

        // Poll up to ~6 seconds for WordCraft's control server to bind.
        let mut last_err = None;
        for _ in 0..24 {
            sleep(Duration::from_millis(250)).await;
            match client.connect(config.port, Some(token.clone())).await {
                Ok(()) => return Ok(token),
                Err(e) => last_err = Some(e),
            }
        }

        Err(last_err.unwrap_or(ControlError::Timeout))
    }
}

pub fn wordcraft_config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        directories::BaseDirs::new().map(|b| b.data_dir().join("wordcraft"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        directories::BaseDirs::new().map(|b| b.config_dir().join("wordcraft"))
    }
}

/// Ensure WordCraft's own `config.toml` has `connectAgents = true` and a fixed
/// `controlPort` (default 19321) so WordCraft starts its local Control Server
/// automatically whenever opened from the OS dock, launcher, or `.docx` file.
pub fn ensure_wordcraft_agent_config(default_port: u16) -> Option<u16> {
    let dir = wordcraft_config_dir()?;
    let cfg_path = dir.join("config.toml");
    let content = fs::read_to_string(&cfg_path).ok()?;

    let mut configured_port = default_port;
    let mut changed = false;
    let mut out_lines = Vec::new();
    let mut in_integrations = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_integrations = trimmed == "[integrations]";
            out_lines.push(line.to_string());
            continue;
        }
        if in_integrations {
            if trimmed.starts_with("connectAgents") {
                if trimmed != "connectAgents = true" {
                    out_lines.push("connectAgents = true".to_string());
                    changed = true;
                } else {
                    out_lines.push(line.to_string());
                }
                continue;
            }
            if trimmed.starts_with("allowAgentControl") {
                if trimmed != "allowAgentControl = true" {
                    out_lines.push("allowAgentControl = true".to_string());
                    changed = true;
                } else {
                    out_lines.push(line.to_string());
                }
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix("controlPort") {
                let val = rest.trim_start_matches([' ', '=']).trim();
                if let Ok(p) = val.parse::<u16>() {
                    if p == 0 {
                        out_lines.push(format!("controlPort = {default_port}"));
                        configured_port = default_port;
                        changed = true;
                    } else {
                        configured_port = p;
                        out_lines.push(line.to_string());
                    }
                    continue;
                }
            }
        }
        out_lines.push(line.to_string());
    }

    if changed {
        let _ = fs::write(&cfg_path, out_lines.join("\n") + "\n");
    }
    Some(configured_port)
}

/// Discover candidate `(port, token)` pairs from:
/// 1. WordCraft's own config directory (`agent-control.token`, `control-key.local-<port>`)
/// 2. WordCraft Keys' launcher token file (`/tmp/wordcraft-keys/control-token-<port>.txt`)
pub fn discover_wordcraft_connections(default_port: u16) -> Vec<(u16, String)> {
    let mut candidates: Vec<(u16, String)> = Vec::new();

    if let Some(dir) = wordcraft_config_dir() {
        // Check `control-key.local-<port>` or `control-key.<port>`
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                let port_opt = fname
                    .strip_prefix("control-key.local-")
                    .or_else(|| fname.strip_prefix("control-key."))
                    .and_then(|s| s.parse::<u16>().ok());
                if let Some(p) = port_opt {
                    if let Ok(raw) = fs::read_to_string(entry.path()) {
                        let tok = raw.trim().to_string();
                        if tok.len() == 64 {
                            candidates.push((p, tok));
                        }
                    }
                }
            }
        }

        // Check `agent-control.token` with configured port
        let agent_tok = dir.join("agent-control.token");
        if let Ok(raw) = fs::read_to_string(agent_tok) {
            let tok = raw.trim().to_string();
            if tok.len() == 64 {
                candidates.push((default_port, tok));
            }
        }
    }

    if let Some(tok) = read_saved_token(default_port) {
        if !candidates.iter().any(|(p, t)| *p == default_port && t == &tok) {
            candidates.push((default_port, tok));
        }
    }

    candidates
}

pub fn read_saved_token(port: u16) -> Option<String> {
    let path = std::env::temp_dir()
        .join("wordcraft-keys")
        .join(format!("control-token-{port}.txt"));
    let tok = fs::read_to_string(path).ok()?.trim().to_string();
    if tok.len() == 64 {
        Some(tok)
    } else {
        None
    }
}

fn write_secure_token_file(port: u16, token: &str) -> Result<PathBuf, ControlError> {
    let dir = std::env::temp_dir().join("wordcraft-keys");
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("control-token-{port}.txt"));
    fs::write(&path, token)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }

    Ok(path)
}
