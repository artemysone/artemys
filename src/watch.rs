//! Watches the project folder so open files reload when something else
//! (like an agent) changes them.

use std::path::Path;
use std::sync::mpsc::Sender;

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::app::Msg;

pub fn start(root: &Path, tx: Sender<Msg>) -> Option<RecommendedWatcher> {
    let mut w = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(ev) = res {
            if matches!(ev.kind, EventKind::Access(_)) {
                return;
            }
            if !ev.paths.is_empty() {
                let _ = tx.send(Msg::Fs(ev.paths));
            }
        }
    })
    .ok()?;
    w.watch(root, RecursiveMode::Recursive).ok()?;
    Some(w)
}
