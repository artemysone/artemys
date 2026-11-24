//! End-to-end tests: a real project folder on disk, the whole app, and a
//! fake terminal. Events go in exactly as a terminal would send them and
//! the assertions read what ends up on screen or on disk.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use artemys::app::{App, Focus, Msg, Overlay};
use artemys::config::Config;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

static INIT: Once = Once::new();

fn init() {
    INIT.call_once(|| {
        let cfg = std::env::temp_dir().join(format!("artemys-test-config-{}", std::process::id()));
        fs::create_dir_all(&cfg).unwrap();
        // SAFETY: set once, before any test thread reads the environment.
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &cfg) };
        artemys::highlight::load();
    });
}

struct H {
    app: App,
    rx: Receiver<Msg>,
    term: Terminal<TestBackend>,
    dir: PathBuf,
}

impl H {
    fn new(name: &str, files: &[(&str, &str)], w: u16, h: u16) -> H {
        init();
        let dir = std::env::temp_dir().join(format!("artemys-e2e-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (p, c) in files {
            let path = dir.join(p);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, c).unwrap();
        }
        let dir = dir.canonicalize().unwrap();
        let (tx, rx) = channel();
        let mut app = App::new(dir.clone(), Config::default(), tx);
        app.clipboard.use_system = false;
        app.start(None);
        let term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let mut h = H { app, rx, term, dir };
        h.settle();
        h
    }

    fn draw(&mut self) {
        let app = &mut self.app;
        self.term.draw(|f| app.render(f)).unwrap();
    }

    /// Process background messages until `cond` holds (or time runs out).
    fn wait_for(&mut self, what: &str, cond: impl Fn(&mut H) -> bool) {
        let end = Instant::now() + Duration::from_secs(8);
        loop {
            while let Ok(m) = self.rx.try_recv() {
                self.app.handle(m);
            }
            self.app.tick();
            self.draw();
            if cond(self) {
                return;
            }
            if Instant::now() > end {
                panic!("timed out waiting for: {what}\n{}", self.screen());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn settle(&mut self) {
        let end = Instant::now() + Duration::from_millis(150);
        while Instant::now() < end {
            while let Ok(m) = self.rx.try_recv() {
                self.app.handle(m);
            }
            self.app.tick();
            std::thread::sleep(Duration::from_millis(10));
        }
        self.draw();
    }

    fn screen(&self) -> String {
        let buf = self.term.backend().buffer();
        let mut s = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s
    }

    fn has(&self, text: &str) -> bool {
        self.screen().contains(text)
    }

    /// Screen position of the first occurrence of `text`.
    fn pos_of(&self, text: &str) -> (u16, u16) {
        let buf = self.term.backend().buffer();
        for y in 0..buf.area.height {
            let mut line = String::new();
            let mut cols = Vec::new();
            for x in 0..buf.area.width {
                let sym = buf[(x, y)].symbol();
                for _ in sym.chars() {
                    cols.push(x);
                }
                line.push_str(sym);
            }
            if let Some(b) = line.find(text) {
                let ci = line[..b].chars().count();
                return (cols[ci], y);
            }
        }
        panic!("{text:?} not on screen:\n{}", self.screen());
    }

    fn send(&mut self, ev: Event) {
        self.app.handle(Msg::Term(ev));
        self.app.tick();
        self.draw();
    }

    fn key(&mut self, code: KeyCode, mods: KeyModifiers) {
        self.send(Event::Key(KeyEvent::new(code, mods)));
    }

    fn press(&mut self, code: KeyCode) {
        self.key(code, KeyModifiers::NONE);
    }

    fn ctrl(&mut self, c: char) {
        self.key(KeyCode::Char(c), KeyModifiers::CONTROL);
    }

    fn type_str(&mut self, s: &str) {
        for c in s.chars() {
            if c == '\n' {
                self.press(KeyCode::Enter);
            } else {
                self.key(KeyCode::Char(c), KeyModifiers::NONE);
            }
        }
    }

    fn mouse(&mut self, kind: MouseEventKind, x: u16, y: u16) {
        self.send(Event::Mouse(MouseEvent { kind, column: x, row: y, modifiers: KeyModifiers::NONE }));
    }

    fn click(&mut self, x: u16, y: u16) {
        self.mouse(MouseEventKind::Down(MouseButton::Left), x, y);
        self.mouse(MouseEventKind::Up(MouseButton::Left), x, y);
    }

    fn click_text(&mut self, text: &str) {
        let (x, y) = self.pos_of(text);
        self.click(x, y);
    }

    fn path(&self, p: &str) -> PathBuf {
        self.dir.join(p)
    }

    fn text(&self) -> String {
        self.app.ed().expect("an open file").doc.text()
    }
}

impl Drop for H {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?} failed");
}

#[test]
fn opens_a_file_from_the_tree_and_saves_edits() {
    let mut h =
        H::new("open-save", &[("notes.md", "# Hello\n\nfirst line\n"), ("src/main.rs", "fn main() {}\n")], 100, 30);
    assert!(h.has("notes.md"), "tree lists files");
    assert!(h.has("Open a file"), "welcome screen offers actions");
    h.click_text("notes.md");
    assert!(h.has("# Hello"), "file content visible");
    assert_eq!(h.app.focus, Focus::Editor);
    h.ctrl('a');
    h.type_str("rewritten by a person\n");
    assert!(h.has("●"), "unsaved dot on the tab");
    h.ctrl('s');
    assert_eq!(fs::read_to_string(h.path("notes.md")).unwrap(), "rewritten by a person\n");
    assert!(h.has("Saved notes.md"));
    assert!(!h.app.ed().unwrap().doc.is_dirty());
}

#[test]
fn quick_open_finds_files_by_fuzzy_name() {
    let mut h = H::new(
        "quick-open",
        &[("src/app/main_window.rs", "// window\n"), ("README.md", "readme\n"), ("docs/guide.md", "g\n")],
        100,
        30,
    );
    h.wait_for("file index", |h| h.app.index.len() == 3);
    h.ctrl('p');
    assert!(h.has("Open file"));
    h.type_str("mainwin");
    assert!(h.has("src/app/main_window.rs"));
    h.press(KeyCode::Enter);
    assert!(matches!(h.app.overlay, Overlay::None));
    assert_eq!(h.app.ed().unwrap().title(), "main_window.rs");
    assert!(h.has("// window"));
}

#[test]
fn command_palette_runs_commands_by_name() {
    let mut h = H::new("palette", &[("a.txt", "x\n")], 100, 30);
    h.press(KeyCode::F(1));
    assert!(h.has("Commands"));
    h.type_str("toggle sidebar");
    h.press(KeyCode::Enter);
    assert!(!h.app.sidebar_visible);
    assert!(!h.has("a.txt"), "sidebar hidden");
    // The palette can also go to a line with ':'
    h.app.open_file(&h.path("a.txt"), false);
    h.ctrl('p');
    h.type_str(":1");
    assert!(h.has("Go to line 1"));
    h.press(KeyCode::Esc);
    h.ctrl('g');
    h.type_str(":1");
    assert!(h.has("Go to line 1"), "a doubled colon still works");
}

#[test]
fn reloads_files_changed_by_someone_else() {
    let mut h = H::new("reload", &[("plan.md", "step one\n")], 100, 30);
    h.click_text("plan.md");
    assert!(h.has("step one"));
    // Something else (an agent) rewrites the file.
    fs::write(h.path("plan.md"), "step one\nstep two from the agent\n").unwrap();
    h.wait_for("reload", |h| h.has("step two from the agent"));
    assert!(!h.app.ed().unwrap().doc.is_dirty());
    // Reloading is undoable.
    h.ctrl('z');
    assert_eq!(h.text(), "step one\n");
    h.ctrl('y');

    // With unsaved edits, ask instead of overwriting.
    h.press(KeyCode::End);
    h.type_str("my edit");
    fs::write(h.path("plan.md"), "the agent wrote this\n").unwrap();
    h.wait_for("conflict banner", |h| h.has("File changed on disk"));
    assert!(h.text().contains("my edit"), "edits kept until the person decides");
    h.click_text("Use disk version");
    assert_eq!(h.text(), "the agent wrote this\n");
    assert!(!h.has("File changed on disk"));
}

#[test]
fn find_and_replace_in_file() {
    let mut h = H::new("find", &[("a.txt", "foo bar\nbaz foo\nfoo\n")], 100, 30);
    h.click_text("a.txt");
    h.ctrl('f');
    h.type_str("foo");
    assert!(h.has("1 of 3"), "{}", h.screen());
    h.press(KeyCode::Enter);
    assert!(h.has("2 of 3"));
    h.key(KeyCode::Enter, KeyModifiers::SHIFT);
    assert!(h.has("1 of 3"));
    h.ctrl('r');
    h.type_str("qux");
    h.click_text("Replace All");
    assert_eq!(h.text(), "qux bar\nbaz qux\nqux\n");
    assert!(h.has("Replaced 3 matches"));
    h.press(KeyCode::Esc);
    assert!(!h.app.find.open);
    h.ctrl('z');
    assert_eq!(h.text(), "foo bar\nbaz foo\nfoo\n", "replace all is one undo step");
}

#[test]
fn project_search_opens_results() {
    let mut h = H::new(
        "psearch",
        &[("a.rs", "nothing\n"), ("lib/b.rs", "one\ntwo needle here\n"), ("c.md", "needle\n")],
        100,
        30,
    );
    h.key(KeyCode::Char('F'), KeyModifiers::CONTROL | KeyModifiers::SHIFT);
    assert_eq!(h.app.focus, Focus::Search);
    h.type_str("needle");
    h.wait_for("search results", |h| h.app.psearch.total == 2 && !h.app.psearch.running);
    h.click_text("two needle here");
    let ed = h.app.ed().unwrap();
    assert_eq!(ed.title(), "b.rs");
    assert_eq!(ed.doc.selected_text(), "needle");
    assert_eq!(ed.doc.line_of(ed.doc.sel.head), 1);
}

#[test]
fn mouse_selection_copy_and_paste() {
    let mut h = H::new("mouse", &[("a.txt", "hello world\nsecond\n")], 100, 30);
    h.click_text("a.txt");
    let (x, y) = h.pos_of("hello world");
    // Drag across "hello".
    h.mouse(MouseEventKind::Down(MouseButton::Left), x, y);
    h.mouse(MouseEventKind::Drag(MouseButton::Left), x + 5, y);
    h.mouse(MouseEventKind::Up(MouseButton::Left), x + 5, y);
    assert_eq!(h.app.ed().unwrap().doc.selected_text(), "hello");
    h.ctrl('c');
    assert_eq!(h.app.clipboard.internal, "hello");
    // Double click selects a word.
    h.click(x + 8, y);
    h.click(x + 8, y);
    assert_eq!(h.app.ed().unwrap().doc.selected_text(), "world");
    h.ctrl('v');
    assert_eq!(h.text(), "hello hello\nsecond\n");
    // Paste from the terminal (Cmd+V) arrives as a paste event.
    h.send(Event::Paste("!".into()));
    assert_eq!(h.text(), "hello hello!\nsecond\n");
}

#[test]
fn right_click_menu_and_new_file_prompt() {
    let mut h = H::new("menu", &[("docs/a.md", "a\n")], 100, 30);
    h.click_text("docs");
    assert!(h.has("a.md"), "folder expanded");
    let (x, y) = h.pos_of("a.md");
    h.mouse(MouseEventKind::Down(MouseButton::Right), x, y);
    assert!(h.has("Rename…"));
    h.click_text("New File…");
    assert!(h.has("New file"));
    h.type_str("b.md");
    h.press(KeyCode::Enter);
    assert!(h.path("docs/b.md").exists(), "file created next to the clicked one");
    assert_eq!(h.app.ed().unwrap().title(), "b.md");
    // Rename through the menu.
    let (x, y) = h.pos_of("a.md");
    h.mouse(MouseEventKind::Down(MouseButton::Right), x, y);
    h.click_text("Rename…");
    h.ctrl('u');
    h.type_str("renamed.md");
    h.press(KeyCode::Enter);
    assert!(h.path("docs/renamed.md").exists());
    assert!(!h.path("docs/a.md").exists());
}

#[test]
fn closing_unsaved_tab_asks_first() {
    let mut h = H::new("close", &[("a.txt", "a\n")], 100, 30);
    h.click_text("a.txt");
    h.type_str("x");
    h.ctrl('w');
    assert!(h.has("Save changes?"));
    h.click_text("Cancel");
    assert_eq!(h.app.tabs.len(), 1);
    h.ctrl('w');
    h.click_text("Don't Save");
    assert!(h.app.tabs.is_empty());
    assert_eq!(fs::read_to_string(h.path("a.txt")).unwrap(), "a\n");
}

#[test]
fn quitting_with_unsaved_changes_offers_to_save() {
    let mut h = H::new("quit", &[("a.txt", "a\n")], 100, 30);
    h.click_text("a.txt");
    h.type_str("b");
    h.ctrl('q');
    assert!(!h.app.quit);
    assert!(h.has("Quit artemys?"));
    h.press(KeyCode::Enter);
    assert!(h.app.quit);
    assert_eq!(fs::read_to_string(h.path("a.txt")).unwrap(), "ba\n");
}

#[test]
fn git_changes_show_in_tree_and_gutter() {
    let mut h = H::new("git", &[("a.rs", "fn a() {}\nfn b() {}\n"), ("keep.rs", "x\n")], 100, 30);
    git(&h.dir, &["init", "-q"]);
    git(&h.dir, &["add", "."]);
    git(&h.dir, &["commit", "-q", "-m", "init"]);
    fs::write(h.path("new.rs"), "new\n").unwrap();
    h.app.run(artemys::commands::Cmd::RefreshExplorer);
    h.wait_for("git status", |h| h.app.git.as_ref().is_some_and(|g| g.status(&h.dir.join("new.rs")).is_some()));
    h.click_text("a.rs");
    h.wait_for("git base", |h| h.app.ed().unwrap().git_base.is_some());
    h.press(KeyCode::Down);
    h.press(KeyCode::End);
    h.type_str(" // changed");
    h.draw();
    assert!(h.has("▎"), "changed line marked in the gutter:\n{}", h.screen());
    h.ctrl('s');
    // The sidebar part of a screen row, before its border.
    fn tree_row(h: &H, name: &str) -> String {
        let screen = h.screen();
        let side = screen.lines().map(|l| l.split('│').next().unwrap_or("").trim_end().to_string());
        side.skip(1).find(|s| s.contains(name)).unwrap_or_default()
    }
    h.wait_for("modified badge", |h| tree_row(h, "a.rs").ends_with('M'));
    assert!(tree_row(&h, "new.rs").ends_with('U'), "untracked badge");
    assert!(tree_row(&h, "keep.rs").ends_with("keep.rs"), "unchanged file has no badge");
}

#[test]
fn narrow_pane_uses_a_drawer_for_files() {
    let mut h = H::new("narrow", &[("a.txt", "narrow content\n")], 50, 20);
    assert!(h.has("a.txt"), "files drawer shown when nothing is open");
    h.click_text("a.txt");
    assert!(h.has("narrow content"), "{}", h.screen());
    assert!(!h.has(" Files "), "drawer hides once editing");
    h.ctrl('e');
    assert!(h.has(" Files "), "Ctrl+E brings the files back");
}

#[test]
fn markdown_wraps_and_long_lines_scroll() {
    let long = "word ".repeat(40);
    let mut h =
        H::new("wrap", &[("a.md", &format!("{long}\nend\n")), ("a.rs", &format!("// {}\n", "x".repeat(300)))], 80, 24);
    h.click_text("a.md");
    assert!(h.app.ed().unwrap().wrap);
    let rows = h.app.ed().unwrap().visual_rows(20);
    assert!(rows.len() > 3, "long line wrapped into several rows");
    h.app.open_file(&h.path("a.rs"), false);
    h.app.focus = Focus::Editor;
    h.draw();
    assert!(!h.app.ed().unwrap().wrap);
    h.press(KeyCode::End);
    assert!(h.app.ed().unwrap().scroll_col > 0, "scrolled right to the cursor");
    h.key(KeyCode::Char('z'), KeyModifiers::ALT);
    assert!(h.app.ed().unwrap().wrap, "Alt+Z turns wrap on");
}

#[test]
fn keyboard_only_tree_navigation() {
    let mut h = H::new("tree-keys", &[("b/inner.txt", "inner\n"), ("a.txt", "a\n")], 100, 30);
    assert_eq!(h.app.focus, Focus::Tree);
    h.press(KeyCode::Enter); // expand b
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter); // open inner.txt
    assert_eq!(h.app.ed().unwrap().title(), "inner.txt");
    assert_eq!(h.app.focus, Focus::Editor);
    h.ctrl('e');
    assert_eq!(h.app.focus, Focus::Tree);
    h.press(KeyCode::Char('a'));
    assert_eq!(h.app.tree.rows[h.app.tree.selected].name, "a.txt", "type-ahead jumps to a.txt");
}

#[test]
fn delete_moves_to_trash_after_confirming() {
    let mut h = H::new("delete", &[("junk.txt", "j\n"), ("keep.txt", "k\n")], 100, 30);
    let trash_home = h.dir.join("home");
    fs::create_dir_all(trash_home.join(".Trash")).unwrap();
    let real_home = std::env::var("HOME").unwrap();
    // Point the trash at a folder inside the test project.
    unsafe { std::env::set_var("HOME", &trash_home) };
    h.app.tree.refresh();
    h.draw();
    let (x, y) = h.pos_of("junk.txt");
    h.mouse(MouseEventKind::Down(MouseButton::Right), x, y);
    h.click_text("Delete…");
    assert!(h.has("Move to Trash"));
    h.click_text("Move to Trash");
    unsafe { std::env::set_var("HOME", real_home) };
    assert!(!h.path("junk.txt").exists());
    let in_trash = if cfg!(target_os = "macos") {
        trash_home.join(".Trash/junk.txt")
    } else {
        trash_home.join(".local/share/Trash/files/junk.txt")
    };
    assert!(in_trash.exists(), "file is recoverable from the trash");
}

/// Draw every kind of screen at many pane sizes. Debug builds panic on
/// arithmetic overflow, so this catches layout math that breaks in tiny panes.
#[test]
fn renders_every_screen_at_every_size() {
    use artemys::commands::Cmd;
    let long = format!("{}\n", "a fairly long line of text ".repeat(12));
    let mut h = H::new(
        "sizes",
        &[("src/main.rs", &long.repeat(80)), ("README.md", "# hi\n"), ("a/b/c/deeply_nested_file_name.txt", "x\n")],
        80,
        24,
    );
    h.wait_for("index", |h| h.app.index.len() == 3);
    type Setup = Box<dyn Fn(&mut H)>;
    let setups: Vec<Setup> = vec![
        Box::new(|_| {}),
        Box::new(|h| {
            h.app.open_file(&h.path("src/main.rs"), false);
            h.app.focus = Focus::Editor;
        }),
        Box::new(|h| h.app.run(Cmd::Replace)),
        Box::new(|h| h.app.run(Cmd::QuickOpen)),
        Box::new(|h| h.app.run(Cmd::Palette)),
        Box::new(|h| {
            // A Rex pane whose folder path is longer than the screen.
            if let Overlay::Picker(p) = &mut h.app.overlay {
                for it in p.items.iter_mut() {
                    it.detail = "/very/long/path".repeat(20);
                }
            }
        }),
        Box::new(|h| h.app.run(Cmd::Shortcuts)),
        Box::new(|h| {
            h.app.overlay = Overlay::None;
            h.app.run(Cmd::ThemeLight);
        }),
        Box::new(|h| h.app.run(Cmd::NewFile)),
        Box::new(|h| {
            h.app.ed_mut().unwrap().doc.insert("x");
            h.app.run(Cmd::CloseTab);
        }),
        Box::new(|h| {
            h.app.overlay = Overlay::None;
            h.app.run(Cmd::FindInProject);
            h.app.psearch.input.set("line");
            h.app.run_project_search();
        }),
        Box::new(|h| {
            h.app.ed_mut().unwrap().disk_conflict = true;
            h.app.run(Cmd::ToggleWrap);
        }),
        Box::new(|h| {
            let (x, y) = (5, 5);
            h.mouse(MouseEventKind::Down(MouseButton::Right), x, y);
        }),
    ];
    for setup in &setups {
        setup(&mut h);
        for w in [24u16, 25, 30, 39, 40, 41, 50, 69, 70, 71, 90, 140] {
            for hh in [6u16, 7, 8, 10, 15, 24, 44] {
                h.term.backend_mut().resize(w, hh);
                h.term.resize(ratatui::layout::Rect::new(0, 0, w, hh)).unwrap();
                h.draw();
            }
        }
        h.term.backend_mut().resize(80, 24);
        h.term.resize(ratatui::layout::Rect::new(0, 0, 80, 24)).unwrap();
        h.draw();
    }
}

/// Run with: cargo test --release --test app big_file -- --ignored --nocapture
#[test]
#[ignore]
fn big_file_typing_stays_fast() {
    let body: String =
        (0..20_000).map(|i| format!("    let value_{i} = compute({i}, \"text\"); // note {i}\n")).collect();
    let text = format!("fn main() {{\n{body}}}\n");
    let mut h = H::new("big", &[("big.rs", &text)], 120, 40);
    git(&h.dir, &["init", "-q"]);
    git(&h.dir, &["add", "."]);
    git(&h.dir, &["commit", "-q", "-m", "init"]);
    h.app.run(artemys::commands::Cmd::RefreshExplorer);
    h.wait_for("git", |h| h.app.git.is_some());
    let t = Instant::now();
    h.app.open_file(&h.path("big.rs"), false);
    h.app.focus = Focus::Editor;
    h.draw();
    println!("open + first draw: {:?}", t.elapsed());
    h.wait_for("git base", |h| h.app.ed().unwrap().git_base.is_some());
    h.ctrl('g');
    h.type_str(":15000");
    h.press(KeyCode::Enter);
    let t = Instant::now();
    h.draw();
    println!("jump to line 15000 + draw: {:?}", t.elapsed());
    let t = Instant::now();
    let n = 50;
    for _ in 0..n {
        h.key(KeyCode::Char('x'), KeyModifiers::NONE);
    }
    println!("per keystroke (edit + gutter diff + highlight + draw): {:?}", t.elapsed() / n);
    let t = Instant::now();
    h.ctrl('f');
    h.type_str("value_1");
    println!("find over 20k lines, per keystroke: {:?}", t.elapsed() / 8);
}
