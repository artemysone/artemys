//! Integration with the Rex terminal multiplexer: find the other panes in
//! this tab and follow one pane's working directory.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde_json::Value;

use crate::app::Msg;

#[derive(Clone, Debug)]
pub struct RexEnv {
    pub session: String,
    pub block: String,
    pub bin: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Pane {
    pub block_id: String,
    pub label: String,
    pub same_tab: bool,
    pub program: String,
    pub cwd: Option<PathBuf>,
}

impl Pane {
    pub fn is_shell(&self) -> bool {
        matches!(self.program.as_str(), "zsh" | "bash" | "fish" | "sh" | "nu" | "login" | "dash" | "tcsh" | "")
    }

    pub fn title(&self) -> String {
        if self.program.is_empty() || self.program == self.label {
            self.label.clone()
        } else {
            format!("{} ({})", self.program, self.label)
        }
    }
}

/// Returns the Rex connection details when running inside a Rex pane.
pub fn detect() -> Option<RexEnv> {
    let session = std::env::var("REX_SESSION").ok().filter(|s| !s.is_empty())?;
    let block = std::env::var("REX_BLOCK").ok().filter(|s| !s.is_empty())?;
    let bin = find_bin()?;
    Some(RexEnv { session, block, bin })
}

fn find_bin() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("REX_BIN_DIR") {
        let p = PathBuf::from(dir).join("rex");
        if p.is_file() {
            return Some(p);
        }
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join("rex")).find(|p| p.is_file())
}

impl RexEnv {
    fn json(&self, args: &[&str]) -> Option<Value> {
        let out = Command::new(&self.bin)
            .args(args)
            .arg("--timeout")
            .arg("3s")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        serde_json::from_slice(&out.stdout).ok()
    }

    /// The working directory of the program in front in a pane.
    /// The outer None means Rex couldn't be reached or the pane is gone.
    pub fn pane_cwd(&self, block: &str) -> Option<Option<PathBuf>> {
        let v = self.json(&["block", "call", "-s", &self.session, "-b", block, "process"])?;
        Some(process_cwd(&v).or_else(|| {
            let v = self.json(&["block", "call", "-s", &self.session, "-b", block, "pwd"])?;
            first_path(&v)
        }))
    }

    /// Other terminal panes in this session, the ones in our tab first.
    pub fn panes(&self) -> Vec<Pane> {
        let Some(v) = self.json(&["block", "ls", "-s", &self.session, "--json"]) else { return Vec::new() };
        let blocks = v.get("blocks").and_then(Value::as_array).cloned().unwrap_or_default();
        let my_window = blocks
            .iter()
            .find(|b| b.get("block_id").and_then(Value::as_str) == Some(self.block.as_str()))
            .and_then(|b| b.get("window_id").and_then(Value::as_str))
            .map(str::to_string);
        let mut panes: Vec<Pane> = blocks
            .iter()
            .filter_map(|b| {
                let id = b.get("block_id")?.as_str()?.to_string();
                if id == self.block {
                    return None;
                }
                let flavor = b.get("flavor").and_then(Value::as_str).unwrap_or("");
                if !flavor.contains("terminal") {
                    return None;
                }
                let label = b.get("label").and_then(Value::as_str).unwrap_or("pane").to_string();
                let same_tab =
                    my_window.is_some() && b.get("window_id").and_then(Value::as_str) == my_window.as_deref();
                let proc = self.json(&["block", "call", "-s", &self.session, "-b", &id, "process"]);
                let program = proc
                    .as_ref()
                    .and_then(|p| p.pointer("/foreground/name"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let cwd = proc.as_ref().and_then(process_cwd);
                Some(Pane { block_id: id, label, same_tab, program, cwd })
            })
            .collect();
        panes.sort_by_key(|p| (!p.same_tab, p.is_shell()));
        panes
    }

    /// Pick a pane to follow automatically: an agent in our tab if there is one.
    pub fn auto_pick(panes: &[Pane]) -> Option<&Pane> {
        let same: Vec<&Pane> = panes.iter().filter(|p| p.same_tab).collect();
        same.iter().find(|p| !p.is_shell()).or_else(|| same.first()).copied()
    }
}

fn process_cwd(v: &Value) -> Option<PathBuf> {
    v.pointer("/foreground/cwd")
        .and_then(Value::as_str)
        .or_else(|| v.pointer("/ancestors/0/cwd").and_then(Value::as_str))
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

fn first_path(v: &Value) -> Option<PathBuf> {
    match v {
        Value::String(s) if s.starts_with('/') => Some(PathBuf::from(s)),
        Value::Object(m) => m.values().find_map(first_path),
        _ => None,
    }
}

/// Polls a pane's directory and reports changes until stopped.
pub struct Follower {
    pub block_id: String,
    pub title: String,
    stop: Arc<AtomicBool>,
}

impl Follower {
    pub fn start(env: RexEnv, pane: &Pane, tx: Sender<Msg>) -> Follower {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let block = pane.block_id.clone();
        std::thread::spawn(move || {
            let mut last: Option<PathBuf> = None;
            let mut failures = 0;
            while !flag.load(Ordering::Relaxed) {
                match env.pane_cwd(&block) {
                    Some(Some(cwd)) => {
                        failures = 0;
                        if last.as_ref() != Some(&cwd) {
                            last = Some(cwd.clone());
                            if tx.send(Msg::FollowCwd(block.clone(), cwd)).is_err() {
                                return;
                            }
                        }
                    }
                    Some(None) => {}
                    None => {
                        failures += 1;
                        if failures >= 3 {
                            let _ = tx.send(Msg::FollowLost(block.clone()));
                            return;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(1500));
            }
        });
        Follower { block_id: pane.block_id.clone(), title: pane.title(), stop }
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_cwd_from_process_reply() {
        let v: Value =
            serde_json::from_str(r#"{"foreground":{"name":"claude","cwd":"/work/app"},"ancestors":[{"cwd":"/x"}]}"#)
                .unwrap();
        assert_eq!(process_cwd(&v), Some(PathBuf::from("/work/app")));
        let v: Value = serde_json::from_str(r#"{"foreground":{"name":"zsh"},"ancestors":[{"cwd":"/x"}]}"#).unwrap();
        assert_eq!(process_cwd(&v), Some(PathBuf::from("/x")));
    }

    #[test]
    fn auto_pick_prefers_agents_in_same_tab() {
        let p = |id: &str, same: bool, prog: &str| Pane {
            block_id: id.into(),
            label: "shell".into(),
            same_tab: same,
            program: prog.into(),
            cwd: None,
        };
        let panes = vec![p("a", true, "zsh"), p("b", true, "claude"), p("c", false, "codex")];
        assert_eq!(RexEnv::auto_pick(&panes).unwrap().block_id, "b");
        let panes = vec![p("c", false, "codex")];
        assert!(RexEnv::auto_pick(&panes).is_none());
    }
}
