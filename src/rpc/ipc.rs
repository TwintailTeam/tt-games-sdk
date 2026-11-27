use std::io::{Read, Write};
use std::path::PathBuf;

use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Handshake = 0,
    Frame = 1,
    Close = 2,
    Ping = 3,
    Pong = 4,
}

impl Opcode {
    fn from_u32(v: u32) -> Option<Opcode> {
        Some(match v {
            0 => Opcode::Handshake,
            1 => Opcode::Frame,
            2 => Opcode::Close,
            3 => Opcode::Ping,
            4 => Opcode::Pong,
            _ => return None,
        })
    }
}

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = std::fs::File;

pub struct Ipc {
    stream: Stream,
}

impl Ipc {
    pub fn connect() -> Result<Ipc> {
        for path in candidates() {
            if let Ok(stream) = open(&path) {
                return Ok(Ipc { stream });
            }
        }
        Err(Error::DiscordNotRunning)
    }

    pub fn send(&mut self, op: Opcode, payload: &serde_json::Value) -> Result<()> {
        let body = serde_json::to_vec(payload)?;
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend_from_slice(&(op as u32).to_le_bytes());
        frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
        frame.extend_from_slice(&body);
        self.stream.write_all(&frame)?;
        self.stream.flush()?;
        Ok(())
    }

    pub fn recv(&mut self) -> Result<(Opcode, serde_json::Value)> {
        let mut header = [0u8; 8];
        self.stream.read_exact(&mut header)?;
        let op = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        let mut body = vec![0u8; len];
        self.stream.read_exact(&mut body)?;
        let op = Opcode::from_u32(op).ok_or(Error::Rpc { code: -1, message: format!("unknown opcode {op}") })?;
        let value = if body.is_empty() { serde_json::Value::Null } else { serde_json::from_slice(&body)? };
        Ok((op, value))
    }

    pub fn shutdown(&mut self) {
        #[cfg(unix)]
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }
}

#[cfg(unix)]
fn open(path: &std::path::Path) -> std::io::Result<Stream> { Stream::connect(path) }

#[cfg(windows)]
fn open(path: &std::path::Path) -> std::io::Result<Stream> {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().access_mode(0x3).open(path)
}

#[cfg(unix)]
const SUBPATHS: [&str; 6] =
    ["", "app/com.discordapp.Discord", "app/com.discordapp.DiscordCanary", "snap.discord", "snap.discord-canary", ".flatpak/dev.vencord.Vesktop/xdg-run"];

#[cfg(unix)]
fn candidates() -> Vec<PathBuf> {
    let snap = std::env::var_os("SNAP").is_some();
    let mut bases: Vec<PathBuf> = Vec::new();
    for key in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        let Some(val) = std::env::var_os(key) else { continue };
        let dir = PathBuf::from(val);
        if snap && key == "XDG_RUNTIME_DIR" {
            if let Some(parent) = dir.parent() {
                bases.push(parent.to_path_buf());
            }
        }
        bases.push(dir);
    }
    bases.push(PathBuf::from("/tmp"));
    bases.dedup();

    let mut out = Vec::new();
    for i in 0..10 {
        for base in &bases {
            for sub in SUBPATHS {
                out.push(base.join(sub).join(format!("discord-ipc-{i}")));
            }
        }
    }
    out
}

#[cfg(windows)]
fn candidates() -> Vec<PathBuf> { (0..10).map(|i| PathBuf::from(format!(r"\\?\pipe\discord-ipc-{i}"))).collect() }
