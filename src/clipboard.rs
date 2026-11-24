//! Copy and paste. Copies go to the system clipboard tool when one exists and
//! always out through OSC 52, so they work over SSH and remote Rex hosts.

use std::io::Write;
use std::process::{Command, Stdio};

#[derive(Default)]
pub struct Clipboard {
    /// The last thing we copied, used when no system clipboard is reachable.
    pub internal: String,
    /// The last copy was a whole line (copy with nothing selected).
    pub whole_line: bool,
    /// Escape sequences to write to the terminal after the next draw.
    pub pending_osc: Vec<String>,
    pub use_system: bool,
}

fn tools_copy() -> &'static [(&'static str, &'static [&'static str])] {
    if cfg!(target_os = "macos") {
        &[("pbcopy", &[])]
    } else {
        &[("wl-copy", &[]), ("xclip", &["-selection", "clipboard"]), ("xsel", &["--clipboard", "--input"])]
    }
}

fn tools_paste() -> &'static [(&'static str, &'static [&'static str])] {
    if cfg!(target_os = "macos") {
        &[("pbpaste", &[])]
    } else {
        &[
            ("wl-paste", &["--no-newline"]),
            ("xclip", &["-selection", "clipboard", "-o"]),
            ("xsel", &["--clipboard", "--output"]),
        ]
    }
}

impl Clipboard {
    pub fn new() -> Self {
        Clipboard { use_system: true, ..Default::default() }
    }

    pub fn copy(&mut self, text: &str, whole_line: bool) {
        self.internal = text.to_string();
        self.whole_line = whole_line;
        self.pending_osc.push(format!("\x1b]52;c;{}\x07", base64(text.as_bytes())));
        if self.use_system {
            for (cmd, args) in tools_copy() {
                let child = Command::new(cmd)
                    .args(*args)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn();
                if let Ok(mut child) = child {
                    if let Some(mut stdin) = child.stdin.take() {
                        let _ = stdin.write_all(text.as_bytes());
                    }
                    let _ = child.wait();
                    break;
                }
            }
        }
    }

    /// Returns the text to paste and whether it's a whole line we copied.
    pub fn paste(&self) -> (String, bool) {
        if self.use_system {
            for (cmd, args) in tools_paste() {
                if let Ok(out) = Command::new(cmd).args(*args).stdin(Stdio::null()).stderr(Stdio::null()).output()
                    && out.status.success()
                {
                    let s = String::from_utf8_lossy(&out.stdout).to_string();
                    let whole = self.whole_line && s == self.internal;
                    return (s, whole);
                }
            }
        }
        (self.internal.clone(), self.whole_line)
    }
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_reference() {
        assert_eq!(super::base64(b"hello"), "aGVsbG8=");
        assert_eq!(super::base64(b"hi!"), "aGkh");
        assert_eq!(super::base64(b""), "");
    }
}
