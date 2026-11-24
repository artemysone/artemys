use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use artemys::app::{App, Focus, Msg};
use artemys::config::Config;
use artemys::doc::Doc;
use artemys::editor::Editor;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste, EnableFocusChange,
    EnableMouseCapture, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, supports_keyboard_enhancement,
};

const HELP: &str = "artemys: a friendly terminal text editor

Usage:
  artemys [PATH] [options]

PATH can be a folder, a file, or file:line[:column]. Without a PATH,
artemys opens the folder your terminal is in.

Options:
  --follow           Inside Rex, follow the working directory of the
                     other pane in this tab (for example your agent)
  --follow=BLOCK     Follow a specific Rex pane by its block ID
  --no-follow        Don't follow, even if the settings file says so
  -h, --help         Show this help
  -V, --version      Show the version

Settings live in ~/.config/artemys/config.toml (F1 → Open Settings).
";

struct Args {
    path: Option<String>,
    follow: Option<String>,
    no_follow: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args { path: None, follow: None, no_follow: false };
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("artemys {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--follow" => args.follow = Some("auto".into()),
            "--no-follow" => args.no_follow = true,
            s if s.starts_with("--follow=") => args.follow = Some(s["--follow=".len()..].to_string()),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}. Try artemys --help")),
            s => {
                if args.path.is_some() {
                    return Err("give at most one file or folder".into());
                }
                args.path = Some(s.to_string());
            }
        }
    }
    Ok(args)
}

/// Split "file.rs:12:4" into a path and 0-based line and column.
fn split_location(s: &str) -> (PathBuf, Option<(usize, usize)>) {
    if Path::new(s).exists() {
        return (PathBuf::from(s), None);
    }
    let parts: Vec<&str> = s.rsplitn(3, ':').collect();
    let nums: Vec<Option<usize>> = parts.iter().map(|p| p.parse::<usize>().ok()).collect();
    match (parts.len(), nums.as_slice()) {
        (3, [Some(c), Some(l), None]) => (PathBuf::from(parts[2]), Some((l.saturating_sub(1), c.saturating_sub(1)))),
        (2, [Some(l), None]) => (PathBuf::from(parts[1]), Some((l.saturating_sub(1), 0))),
        (3, [Some(l), None, _]) => {
            (PathBuf::from(format!("{}:{}", parts[2], parts[1])), Some((l.saturating_sub(1), 0)))
        }
        _ => (PathBuf::from(s), None),
    }
}

fn restore_terminal(enhanced: bool) {
    let mut out = io::stdout();
    if enhanced {
        let _ = execute!(out, PopKeyboardEnhancementFlags);
    }
    let _ = execute!(
        out,
        DisableMouseCapture,
        DisableBracketedPaste,
        DisableFocusChange,
        SetCursorStyle::DefaultUserShape,
        LeaveAlternateScreen,
        ratatui::crossterm::cursor::Show
    );
    let _ = disable_raw_mode();
}

fn main() {
    if let Err(e) = run() {
        eprintln!("artemys: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let (cfg, cfg_err) = Config::load();
    let cwd = std::env::current_dir().map_err(|e| format!("can't read the current folder: {e}"))?;

    let mut open: Option<(PathBuf, Option<(usize, usize)>)> = None;
    let root = match &args.path {
        None => cwd.clone(),
        Some(p) => {
            let (path, loc) = split_location(p);
            let path = if path.is_absolute() { path } else { cwd.join(path) };
            if path.is_dir() {
                path
            } else {
                let parent = path.parent().map(Path::to_path_buf).unwrap_or_else(|| cwd.clone());
                if !parent.is_dir() {
                    return Err(format!("the folder {} doesn't exist", parent.display()));
                }
                open = Some((path.clone(), loc));
                if path.starts_with(&cwd) { cwd.clone() } else { parent }
            }
        }
    };

    let (tx, rx) = mpsc::channel::<Msg>();
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            artemys::highlight::load();
            let _ = tx.send(Msg::SyntaxReady);
        });
    }

    let follow = if args.no_follow {
        None
    } else {
        args.follow.clone().or_else(|| (cfg.follow == "auto").then(|| "auto".to_string()))
    };
    let mut app = App::new(root, cfg, tx.clone());
    if let Some(e) = cfg_err {
        app.error(e);
    }
    app.start(follow);
    if let Some((path, loc)) = open {
        if path.exists() {
            match loc {
                Some((l, c)) => app.open_at(&path, l, c, None, false),
                None => {
                    app.open_file(&path, false);
                }
            }
        } else {
            // A new file: start empty and create it on the first save.
            let doc = Doc::new("", Some(path.clone()), app.cfg.tab_size, app.cfg.use_tabs);
            app.tabs.push(Editor::new(doc, false));
            app.active = app.tabs.len() - 1;
            app.info(format!(
                "New file: {} is created when you save",
                path.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
        if !app.tabs.is_empty() {
            app.focus = Focus::Editor;
            if let Some(p) = app.ed().and_then(|e| e.doc.path.clone()) {
                app.tree.reveal(&p);
            }
        }
    }

    // Terminal setup.
    enable_raw_mode().map_err(|e| format!("can't set up the terminal: {e}"))?;
    let mut out = io::stdout();
    execute!(
        out,
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableBracketedPaste,
        EnableFocusChange,
        SetCursorStyle::BlinkingBar
    )
    .map_err(|e| e.to_string())?;
    let enhanced = matches!(supports_keyboard_enhancement(), Ok(true));
    if enhanced {
        let _ = execute!(out, PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES));
    }
    app.enhanced_keys = enhanced;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal(enhanced);
        hook(info);
    }));

    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout())).map_err(|e| e.to_string())?;
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            while let Ok(ev) = event::read() {
                if tx.send(Msg::Term(ev)).is_err() {
                    break;
                }
            }
        });
    }

    let result = (|| -> io::Result<()> {
        loop {
            if app.needs_redraw {
                terminal.draw(|f| app.render(f))?;
                app.needs_redraw = false;
                let mut writes = std::mem::take(&mut app.writes);
                writes.append(&mut app.clipboard.pending_osc);
                if !writes.is_empty() {
                    let mut o = io::stdout();
                    for w in writes {
                        o.write_all(w.as_bytes())?;
                    }
                    o.flush()?;
                }
            }
            let wait = app
                .next_deadline()
                .map(|d| d.saturating_duration_since(Instant::now()))
                .unwrap_or(Duration::from_secs(60));
            match rx.recv_timeout(wait) {
                Ok(m) => {
                    app.handle(m);
                    // Handle everything already queued before drawing again.
                    while let Ok(m) = rx.try_recv() {
                        app.handle(m);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            app.tick();
            if app.quit {
                break;
            }
        }
        Ok(())
    })();

    restore_terminal(enhanced);
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations() {
        assert_eq!(split_location("nope.rs:12"), (PathBuf::from("nope.rs"), Some((11, 0))));
        assert_eq!(split_location("nope.rs:12:5"), (PathBuf::from("nope.rs"), Some((11, 4))));
        assert_eq!(split_location("nope.rs"), (PathBuf::from("nope.rs"), None));
    }
}
