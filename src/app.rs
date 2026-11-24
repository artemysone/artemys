//! Application state and everything that changes it, apart from raw key
//! and mouse handling (events.rs) and drawing (ui.rs).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use notify::RecommendedWatcher;
use ratatui::crossterm::event::Event;
use ratatui::layout::Rect;

use crate::clipboard::Clipboard;
use crate::commands::{Cmd, info};
use crate::config::Config;
use crate::doc::{Doc, Sel, comment_prefix};
use crate::editor::Editor;
use crate::fsops;
use crate::git::{self, GitInfo};
use crate::input::Input;
use crate::rex::{Follower, Pane, RexEnv};
use crate::search::{self, FileMatches, Query, SearchEvent};
use crate::theme::Theme;
use crate::tree::Tree;

pub enum Msg {
    Term(Event),
    Fs(Vec<PathBuf>),
    Git(PathBuf, Option<GitInfo>),
    GitBase(PathBuf, Option<String>),
    Index(PathBuf, Vec<String>),
    Search(u64, SearchEvent),
    FollowCwd(String, PathBuf),
    FollowLost(String),
    Panes(Vec<Pane>),
    SyntaxReady,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Focus {
    Editor,
    Tree,
    Find,
    Replace,
    Search,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SideMode {
    Files,
    Search,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Opt {
    Case,
    Word,
    Regex,
}

/// Something on screen that reacts to the mouse.
#[derive(Clone, PartialEq, Debug)]
pub enum Hit {
    Tab(usize),
    TabClose(usize),
    TabBar,
    MenuButton,
    SideFiles,
    SideSearch,
    SideEdge,
    TreeRow(usize),
    TreeEmpty,
    Editor,
    FindInput,
    ReplaceInput,
    FindOpt(Opt),
    FindPrev,
    FindNext,
    FindClose,
    FindReplaceToggle,
    ReplaceOne,
    ReplaceAll,
    BannerReload,
    BannerKeep,
    SearchInput,
    SearchOpt(Opt),
    SearchRow(usize),
    StatusFollow,
    StatusPos,
    StatusWrap,
    StatusIndent,
    StatusHelp,
    Welcome(Cmd),
    PickerInput,
    PickerRow(usize),
    Button(usize),
    MenuItem(usize),
    PromptInput,
    Backdrop,
    Scrollbar,
}

impl Hit {
    /// Short explanation shown in the status bar while hovering.
    pub fn hint(&self) -> Option<&'static str> {
        Some(match self {
            Hit::FindOpt(Opt::Case) | Hit::SearchOpt(Opt::Case) => "Match case",
            Hit::FindOpt(Opt::Word) | Hit::SearchOpt(Opt::Word) => "Match whole words only",
            Hit::FindOpt(Opt::Regex) | Hit::SearchOpt(Opt::Regex) => "Use a regular expression",
            Hit::FindPrev => "Previous match (Shift+Enter)",
            Hit::FindNext => "Next match (Enter)",
            Hit::FindClose => "Close (Esc)",
            Hit::FindReplaceToggle => "Show replace",
            Hit::ReplaceOne => "Replace this match",
            Hit::ReplaceAll => "Replace every match in this file",
            Hit::MenuButton => "All commands (F1)",
            Hit::SideEdge => "Drag to resize the sidebar",
            Hit::StatusFollow => "Click to change which Rex pane to follow",
            Hit::StatusPos => "Go to line (Ctrl+G)",
            Hit::StatusWrap => "Toggle word wrap (Alt+Z)",
            Hit::StatusIndent => "Switch between tabs and spaces for this file",
            Hit::StatusHelp => "All commands (F1)",
            Hit::TabClose(_) => "Close tab (Ctrl+W)",
            Hit::SideFiles => "Files",
            Hit::SideSearch => "Search in project (Ctrl+Shift+F)",
            _ => return None,
        })
    }
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub until: Instant,
}

#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub replace_open: bool,
    pub query: Input,
    pub replace: Input,
    pub case: bool,
    pub word: bool,
    pub regex: bool,
    pub matches: Vec<(usize, usize)>,
    pub error: Option<String>,
    key: Option<(usize, u64, String, bool, bool, bool)>,
    pub origin: usize,
}

impl Find {
    pub fn query(&self) -> Query {
        Query { text: self.query.text.clone(), case_sensitive: self.case, whole_word: self.word, regex: self.regex }
    }

    pub fn current(&self, sel: Sel) -> Option<usize> {
        self.matches.iter().position(|&(a, b)| a == sel.start() && b == sel.end())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SearchRow {
    File(usize),
    Match(usize, usize),
}

#[derive(Default)]
pub struct ProjectSearch {
    pub input: Input,
    pub case: bool,
    pub word: bool,
    pub regex: bool,
    pub results: Vec<FileMatches>,
    pub rows: Vec<SearchRow>,
    pub selected: usize,
    pub scroll: usize,
    pub running: bool,
    pub truncated: bool,
    pub error: Option<String>,
    pub total: usize,
    pub collapsed: HashSet<PathBuf>,
    pub due: Option<Instant>,
    id: u64,
    cancel: Option<Arc<AtomicBool>>,
}

impl ProjectSearch {
    pub fn rebuild_rows(&mut self) {
        self.rows.clear();
        for (i, f) in self.results.iter().enumerate() {
            self.rows.push(SearchRow::File(i));
            if !self.collapsed.contains(&f.path) {
                for j in 0..f.matches.len() {
                    self.rows.push(SearchRow::Match(i, j));
                }
            }
        }
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickMode {
    Files,
    Commands,
    Line,
    Panes,
}

#[derive(Clone, Debug)]
pub enum PickAction {
    Open(PathBuf),
    Cmd(Cmd),
    Line(usize, usize),
    Follow(Pane),
    Nothing,
}

#[derive(Clone, Debug)]
pub struct PickItem {
    pub label: String,
    pub detail: String,
    pub hl: Vec<u32>,
    /// Number of leading chars in `label` drawn dimmer (the folder part of a path).
    pub dim_prefix: usize,
    pub action: PickAction,
}

pub struct Picker {
    pub input: Input,
    pub mode: PickMode,
    pub fixed: bool,
    pub items: Vec<PickItem>,
    pub selected: usize,
    pub scroll: usize,
    pub loading: bool,
    pub panes: Vec<Pane>,
}

#[derive(Clone, Debug)]
pub enum PromptKind {
    NewFile(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf),
    SaveAs(usize),
    OpenFolder,
}

pub struct Prompt {
    pub title: String,
    pub hint: String,
    pub input: Input,
    pub kind: PromptKind,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub enum ConfirmAct {
    Cancel,
    CloseSave(usize),
    CloseDiscard(usize),
    QuitSave,
    QuitDiscard,
    Trash(PathBuf),
    DeleteForever(PathBuf),
    ReloadDiscard(usize),
}

pub struct Confirm {
    pub title: String,
    pub message: String,
    pub buttons: Vec<(String, ConfirmAct)>,
    pub selected: usize,
}

#[derive(Clone, Debug)]
pub enum MenuAct {
    Cmd(Cmd),
    Open(PathBuf),
    NewFileIn(PathBuf),
    NewFolderIn(PathBuf),
    Rename(PathBuf),
    Delete(PathBuf),
    CopyPath(PathBuf),
    CopyRel(PathBuf),
    CloseTab(usize),
    CloseOthers(usize),
}

pub struct MenuItem {
    pub label: String,
    pub keys: String,
    pub act: MenuAct,
    pub sep_before: bool,
}

pub struct Menu {
    pub x: u16,
    pub y: u16,
    pub items: Vec<MenuItem>,
    pub selected: Option<usize>,
}

pub enum Overlay {
    None,
    Picker(Picker),
    Prompt(Prompt),
    Confirm(Confirm),
    Menu(Menu),
    Help { scroll: usize },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelMode {
    Char,
    Word,
    Line,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drag {
    None,
    Select { mode: SelMode, a: usize, b: usize },
    Sidebar,
    Scrollbar,
}

pub struct App {
    pub cfg: Config,
    pub theme: Rc<Theme>,
    pub root: PathBuf,
    pub tabs: Vec<Editor>,
    pub active: usize,
    pub tree: Tree,
    pub git: Option<GitInfo>,
    pub focus: Focus,
    pub sidebar_visible: bool,
    pub side_mode: SideMode,
    pub sidebar_width: u16,
    pub find: Find,
    pub psearch: ProjectSearch,
    pub overlay: Overlay,
    pub clipboard: Clipboard,
    pub toast: Option<Toast>,
    pub index: Vec<String>,
    pub index_stale: bool,
    index_loading: bool,
    pub recent: Vec<PathBuf>,
    pub rex: Option<RexEnv>,
    pub follower: Option<Follower>,
    auto_follow_pending: bool,
    pub tx: Sender<Msg>,
    watcher: Option<RecommendedWatcher>,
    pending_fs: HashSet<PathBuf>,
    fs_due: Option<Instant>,
    git_due: Option<Instant>,
    git_running: bool,
    poll_due: Instant,
    pub quit: bool,
    pub hits: Vec<(Rect, Hit)>,
    pub hover: Option<Hit>,
    pub last_click: Option<(Instant, u16, u16, u8)>,
    pub drag: Drag,
    pub size: (u16, u16),
    pub enhanced_keys: bool,
    pub writes: Vec<String>,
    pub last_title: String,
    pub needs_redraw: bool,
    /// Rows used by the tree and search lists last frame.
    pub list_height: usize,
}

const TOAST_TIME: Duration = Duration::from_millis(3500);
/// How often open files are checked on disk, in case the watcher missed a change.
const POLL_EVERY: Duration = Duration::from_secs(2);

impl App {
    pub fn new(root: PathBuf, cfg: Config, tx: Sender<Msg>) -> App {
        let root = root.canonicalize().unwrap_or(root);
        let tree = Tree::new(root.clone(), cfg.show_hidden);
        let theme = Rc::new(Theme::by_name(&cfg.theme));
        let sidebar_width = cfg.sidebar_width;
        App {
            theme,
            tree,
            root,
            tabs: Vec::new(),
            active: 0,
            git: None,
            focus: Focus::Tree,
            sidebar_visible: true,
            side_mode: SideMode::Files,
            sidebar_width,
            find: Find::default(),
            psearch: ProjectSearch::default(),
            overlay: Overlay::None,
            clipboard: Clipboard::new(),
            toast: None,
            index: Vec::new(),
            index_stale: true,
            index_loading: false,
            recent: Vec::new(),
            rex: None,
            follower: None,
            auto_follow_pending: false,
            tx,
            watcher: None,
            pending_fs: HashSet::new(),
            fs_due: None,
            git_due: None,
            git_running: false,
            poll_due: Instant::now() + POLL_EVERY,
            quit: false,
            hits: Vec::new(),
            hover: None,
            last_click: None,
            drag: Drag::None,
            size: (80, 24),
            enhanced_keys: false,
            writes: Vec::new(),
            last_title: String::new(),
            needs_redraw: true,
            list_height: 10,
            cfg,
        }
    }

    /// Start the background work: file watching, git status, the file index
    /// and (when asked) following a Rex pane.
    pub fn start(&mut self, follow: Option<String>) {
        self.watcher = crate::watch::start(&self.root, self.tx.clone());
        self.git_due = Some(Instant::now());
        self.reindex();
        self.rex = crate::rex::detect();
        match follow.as_deref() {
            Some("off") | None => {}
            Some(target) => {
                if self.rex.is_none() {
                    self.error("Following a pane only works inside Rex.");
                } else if target == "auto" {
                    self.auto_follow_pending = true;
                    self.load_panes();
                } else {
                    self.follow_block(target.to_string());
                }
            }
        }
    }

    // ----- small helpers -----

    pub fn info(&mut self, s: impl Into<String>) {
        self.toast = Some(Toast { text: s.into(), error: false, until: Instant::now() + TOAST_TIME });
    }

    pub fn error(&mut self, s: impl Into<String>) {
        self.toast = Some(Toast { text: s.into(), error: true, until: Instant::now() + TOAST_TIME + TOAST_TIME });
    }

    pub fn ed(&self) -> Option<&Editor> {
        self.tabs.get(self.active)
    }

    pub fn ed_mut(&mut self) -> Option<&mut Editor> {
        self.tabs.get_mut(self.active)
    }

    pub fn rel(&self, p: &Path) -> String {
        match p.strip_prefix(&self.root) {
            Ok(r) if !r.as_os_str().is_empty() => r.to_string_lossy().to_string(),
            _ => tilde(p),
        }
    }

    fn default_wrap(&self, path: Option<&Path>) -> bool {
        match self.cfg.word_wrap.as_str() {
            "on" => true,
            "off" => false,
            _ => {
                let ext =
                    path.and_then(|p| p.extension()).and_then(|e| e.to_str()).unwrap_or("txt").to_ascii_lowercase();
                matches!(ext.as_str(), "md" | "markdown" | "mdx" | "txt" | "text" | "rst" | "adoc" | "org")
                    || path.and_then(|p| p.extension()).is_none()
            }
        }
    }

    /// The folder new files go into: the tree selection when the tree has
    /// focus, otherwise the current file's folder.
    pub fn target_dir(&self) -> PathBuf {
        if self.focus == Focus::Tree && self.sidebar_visible && self.side_mode == SideMode::Files {
            return self.tree.target_dir();
        }
        self.ed()
            .and_then(|e| e.path())
            .and_then(|p| p.parent())
            .filter(|d| d.starts_with(&self.root))
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.root.clone())
    }

    // ----- files -----

    pub fn find_tab(&self, path: &Path) -> Option<usize> {
        self.tabs.iter().position(|t| t.path() == Some(path))
    }

    /// Open a file in a tab. `preview` tabs get replaced by the next preview.
    pub fn open_file(&mut self, path: &Path, preview: bool) -> bool {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if let Some(i) = self.find_tab(&path) {
            self.active = i;
            if !preview {
                self.tabs[i].preview = false;
            }
            self.touch_recent(&path);
            return true;
        }
        let text = match fsops::read_text(&path) {
            Ok(t) => t,
            Err(e) => {
                self.error(e);
                return false;
            }
        };
        let doc = Doc::new(&text, Some(path.clone()), self.cfg.tab_size, self.cfg.use_tabs);
        let mut ed = Editor::new(doc, self.default_wrap(Some(&path)));
        ed.preview = preview;
        ed.stamp_now();
        // Reuse an untouched preview tab so single clicks don't pile up tabs.
        let slot = self.tabs.iter().position(|t| t.preview && !t.doc.is_dirty());
        let idx = match slot {
            Some(i) if preview => {
                self.tabs[i] = ed;
                i
            }
            _ => {
                let at = if self.tabs.is_empty() { 0 } else { self.active + 1 };
                self.tabs.insert(at, ed);
                at
            }
        };
        self.active = idx;
        self.touch_recent(&path);
        self.load_git_base(idx);
        true
    }

    fn touch_recent(&mut self, p: &Path) {
        self.recent.retain(|r| r != p);
        self.recent.insert(0, p.to_path_buf());
        self.recent.truncate(30);
    }

    /// Open a file and put the cursor at a line and column (0-based).
    pub fn open_at(&mut self, path: &Path, line: usize, col: usize, end_col: Option<usize>, preview: bool) {
        if self.open_file(path, preview)
            && let Some(ed) = self.ed_mut()
        {
            let a = ed.doc.lc_to_pos(line, col);
            let b = end_col.map(|c| ed.doc.lc_to_pos(line, c)).unwrap_or(a);
            ed.select_range(a, b);
            ed.ensure_cursor_visible();
            center(ed);
        }
    }

    pub fn save(&mut self, idx: usize) -> bool {
        let Some(ed) = self.tabs.get_mut(idx) else { return false };
        let Some(path) = ed.doc.path.clone() else {
            self.prompt_save_as(idx);
            return false;
        };
        let text = ed.doc.disk_text();
        match std::fs::write(&path, text) {
            Ok(()) => {
                ed.doc.mark_saved();
                ed.stamp_now();
                ed.disk_conflict = false;
                ed.missing_on_disk = false;
                ed.preview = false;
                let name = ed.title();
                self.info(format!("Saved {name}"));
                self.git_due = Some(Instant::now() + Duration::from_millis(150));
                true
            }
            Err(e) => {
                self.error(format!("Couldn't save: {}", fsops::friendly(e)));
                false
            }
        }
    }

    pub fn save_all(&mut self) -> bool {
        let mut ok = true;
        for i in 0..self.tabs.len() {
            if self.tabs[i].doc.is_dirty() {
                ok &= self.save(i);
            }
        }
        ok
    }

    pub fn request_close(&mut self, idx: usize) {
        let Some(ed) = self.tabs.get(idx) else { return };
        if ed.doc.is_dirty() {
            self.overlay = Overlay::Confirm(Confirm {
                title: "Save changes?".into(),
                message: format!("{} has changes that aren't saved yet.", ed.title()),
                buttons: vec![
                    ("Save".into(), ConfirmAct::CloseSave(idx)),
                    ("Don't Save".into(), ConfirmAct::CloseDiscard(idx)),
                    ("Cancel".into(), ConfirmAct::Cancel),
                ],
                selected: 0,
            });
        } else {
            self.close_tab(idx);
        }
    }

    pub fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        self.tabs.remove(idx);
        if self.active > idx || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1);
        }
        if self.tabs.is_empty() {
            self.active = 0;
            self.find.open = false;
            if matches!(self.focus, Focus::Editor | Focus::Find | Focus::Replace) {
                self.focus = Focus::Tree;
            }
        }
    }

    pub fn request_quit(&mut self) {
        let dirty: Vec<String> = self.tabs.iter().filter(|t| t.doc.is_dirty()).map(|t| t.title()).collect();
        if dirty.is_empty() {
            self.quit = true;
            return;
        }
        let message = if dirty.len() == 1 {
            format!("{} has unsaved changes.", dirty[0])
        } else {
            format!("{} files have unsaved changes: {}.", dirty.len(), dirty.join(", "))
        };
        self.overlay = Overlay::Confirm(Confirm {
            title: "Quit artemys?".into(),
            message,
            buttons: vec![
                ("Save All & Quit".into(), ConfirmAct::QuitSave),
                ("Quit Without Saving".into(), ConfirmAct::QuitDiscard),
                ("Cancel".into(), ConfirmAct::Cancel),
            ],
            selected: 0,
        });
    }

    pub fn confirm(&mut self, act: ConfirmAct) {
        self.overlay = Overlay::None;
        match act {
            ConfirmAct::Cancel => {}
            ConfirmAct::CloseSave(i) => {
                if self.save(i) {
                    self.close_tab(i);
                }
            }
            ConfirmAct::CloseDiscard(i) => self.close_tab(i),
            ConfirmAct::QuitSave => {
                if self.save_all() {
                    self.quit = true;
                }
            }
            ConfirmAct::QuitDiscard => self.quit = true,
            ConfirmAct::Trash(p) => match fsops::trash(&p) {
                Ok(()) => {
                    self.after_delete(&p);
                    self.info(format!("Moved {} to the Trash", fsops::display_name(&p)));
                }
                Err(e) => {
                    self.overlay = Overlay::Confirm(Confirm {
                        title: "Couldn't move to Trash".into(),
                        message: format!(
                            "{e} Delete {} permanently instead? This can't be undone.",
                            fsops::display_name(&p)
                        ),
                        buttons: vec![
                            ("Delete Permanently".into(), ConfirmAct::DeleteForever(p)),
                            ("Cancel".into(), ConfirmAct::Cancel),
                        ],
                        selected: 1,
                    });
                }
            },
            ConfirmAct::DeleteForever(p) => match fsops::delete_permanently(&p) {
                Ok(()) => {
                    self.after_delete(&p);
                    self.info(format!("Deleted {}", fsops::display_name(&p)));
                }
                Err(e) => self.error(e),
            },
            ConfirmAct::ReloadDiscard(i) => self.reload_tab(i),
        }
    }

    fn after_delete(&mut self, p: &Path) {
        let mut i = 0;
        while i < self.tabs.len() {
            let under = self.tabs[i].path().is_some_and(|tp| tp.starts_with(p));
            if under && !self.tabs[i].doc.is_dirty() {
                self.close_tab(i);
            } else {
                if under {
                    self.tabs[i].missing_on_disk = true;
                }
                i += 1;
            }
        }
        self.tree.refresh();
        self.index_stale = true;
    }

    pub fn reload_tab(&mut self, i: usize) {
        let Some(path) = self.tabs.get(i).and_then(|t| t.doc.path.clone()) else { return };
        match fsops::read_text(&path) {
            Ok(text) => {
                let ed = &mut self.tabs[i];
                ed.doc.replace_all_text(&text);
                ed.doc.mark_saved();
                ed.stamp_now();
                ed.disk_conflict = false;
                ed.missing_on_disk = false;
                ed.ensure_cursor_visible();
            }
            Err(e) => self.error(e),
        }
    }

    pub fn prompt_save_as(&mut self, idx: usize) {
        let current = self.tabs.get(idx).and_then(|t| t.path()).map(|p| self.rel(p)).unwrap_or_default();
        self.overlay = Overlay::Prompt(Prompt {
            title: "Save as".into(),
            hint: format!("Path inside {}", tilde(&self.root)),
            input: Input::with(&current),
            kind: PromptKind::SaveAs(idx),
            error: None,
        });
    }

    pub fn prompt_new(&mut self, dir: PathBuf, folder: bool) {
        let where_ = if dir == self.root { tilde(&self.root) } else { self.rel(&dir) };
        self.overlay = Overlay::Prompt(Prompt {
            title: if folder { "New folder".into() } else { "New file".into() },
            hint: format!("In {where_}. Use / to make subfolders."),
            input: Input::default(),
            kind: if folder { PromptKind::NewFolder(dir) } else { PromptKind::NewFile(dir) },
            error: None,
        });
    }

    pub fn prompt_rename(&mut self, path: PathBuf) {
        let name = fsops::display_name(&path);
        let mut input = Input::with(&name);
        // Put the cursor before the extension so renaming the stem is quick.
        if let Some(dot) = name.rfind('.').filter(|&d| d > 0) {
            input.cursor = name[..dot].chars().count();
        }
        self.overlay = Overlay::Prompt(Prompt {
            title: format!("Rename {name}"),
            hint: "Type a new name. Use ../ or folder/ to move it.".into(),
            input,
            kind: PromptKind::Rename(path),
            error: None,
        });
    }

    pub fn request_delete(&mut self, path: PathBuf) {
        let name = fsops::display_name(&path);
        let what = if path.is_dir() { "folder" } else { "file" };
        self.overlay = Overlay::Confirm(Confirm {
            title: format!("Delete {name}?"),
            message: format!("The {what} will be moved to the Trash. You can restore it from there."),
            buttons: vec![("Move to Trash".into(), ConfirmAct::Trash(path)), ("Cancel".into(), ConfirmAct::Cancel)],
            selected: 1,
        });
    }

    pub fn submit_prompt(&mut self) {
        let Overlay::Prompt(p) = &self.overlay else { return };
        let text = p.input.text.clone();
        let kind = p.kind.clone();
        let result: Result<(), String> = match kind {
            PromptKind::NewFile(dir) => fsops::resolve_name(&dir, &text).and_then(|path| {
                fsops::create_file(&path)?;
                self.overlay = Overlay::None;
                self.tree.refresh();
                self.tree.reveal(&path);
                self.index_stale = true;
                self.open_file(&path, false);
                self.focus = Focus::Editor;
                Ok(())
            }),
            PromptKind::NewFolder(dir) => fsops::resolve_name(&dir, &text).and_then(|path| {
                fsops::create_dir(&path)?;
                self.overlay = Overlay::None;
                self.tree.refresh();
                self.tree.reveal(&path);
                self.tree.expand(&path);
                Ok(())
            }),
            PromptKind::Rename(from) => {
                let dir = from.parent().map(Path::to_path_buf).unwrap_or_else(|| self.root.clone());
                fsops::resolve_name(&dir, &text).and_then(|to| {
                    fsops::rename(&from, &to)?;
                    self.overlay = Overlay::None;
                    for t in self.tabs.iter_mut() {
                        if let Some(p) = t.doc.path.clone()
                            && let Ok(rest) = p.strip_prefix(&from)
                        {
                            t.doc.path = Some(if rest.as_os_str().is_empty() { to.clone() } else { to.join(rest) });
                            t.detect_language();
                        }
                    }
                    self.tree.refresh();
                    self.tree.reveal(&to);
                    self.index_stale = true;
                    self.info(format!("Renamed to {}", fsops::display_name(&to)));
                    Ok(())
                })
            }
            PromptKind::SaveAs(idx) => fsops::resolve_name(&self.root, &text).and_then(|path| {
                if path.is_dir() {
                    return Err("That's a folder. Add a file name.".into());
                }
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).map_err(fsops::friendly)?;
                }
                self.overlay = Overlay::None;
                if let Some(t) = self.tabs.get_mut(idx) {
                    t.doc.path = Some(path.clone());
                    t.detect_language();
                }
                if self.save(idx) {
                    let canon = path.canonicalize().unwrap_or(path);
                    if let Some(t) = self.tabs.get_mut(idx) {
                        t.doc.path = Some(canon.clone());
                    }
                    self.tree.refresh();
                    self.tree.reveal(&canon);
                    self.index_stale = true;
                    self.load_git_base(idx);
                }
                Ok(())
            }),
            PromptKind::OpenFolder => {
                let p = expand_tilde(text.trim());
                let p = if p.is_absolute() { p } else { self.root.join(p) };
                if p.is_dir() {
                    self.overlay = Overlay::None;
                    self.follower = None;
                    self.set_root(p);
                    Ok(())
                } else {
                    Err("That folder doesn't exist.".into())
                }
            }
        };
        if let Err(e) = result
            && let Overlay::Prompt(p) = &mut self.overlay
        {
            p.error = Some(e);
        }
    }

    pub fn set_root(&mut self, root: PathBuf) {
        let root = root.canonicalize().unwrap_or(root);
        if root == self.root {
            return;
        }
        self.root = root.clone();
        self.tree = Tree::new(root.clone(), self.cfg.show_hidden);
        self.watcher = crate::watch::start(&root, self.tx.clone());
        self.git = None;
        self.git_due = Some(Instant::now());
        self.index.clear();
        self.index_stale = true;
        self.reindex();
        if let Some(c) = self.psearch.cancel.take() {
            c.store(true, Ordering::Relaxed);
        }
        self.psearch.results.clear();
        self.psearch.rows.clear();
        self.psearch.running = false;
        if !self.psearch.input.text.is_empty() {
            self.psearch.due = Some(Instant::now());
        }
    }

    // ----- background work -----

    fn reindex(&mut self) {
        if self.index_loading {
            return;
        }
        self.index_loading = true;
        self.index_stale = false;
        search::spawn_index(self.root.clone(), self.cfg.show_hidden, self.tx.clone());
    }

    pub fn load_git_base(&self, idx: usize) {
        let (Some(g), Some(path)) = (&self.git, self.tabs.get(idx).and_then(|t| t.doc.path.clone())) else { return };
        if !g.is_tracked_candidate(&path) {
            return;
        }
        let root = g.repo_root.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let text = git::head_text(&root, &path);
            let _ = tx.send(Msg::GitBase(path, text));
        });
    }

    pub fn load_panes(&self) {
        let Some(env) = self.rex.clone() else { return };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let panes = env.panes();
            let _ = tx.send(Msg::Panes(panes));
        });
    }

    pub fn follow_pane(&mut self, pane: Pane) {
        let Some(env) = self.rex.clone() else { return };
        self.info(format!("Following {}", pane.title()));
        self.follower = Some(Follower::start(env, &pane, self.tx.clone()));
    }

    fn follow_block(&mut self, block: String) {
        let pane = Pane { block_id: block.clone(), label: block, same_tab: true, program: String::new(), cwd: None };
        self.follow_pane(pane);
    }

    pub fn handle(&mut self, msg: Msg) {
        self.needs_redraw = true;
        match msg {
            Msg::Term(ev) => self.handle_event(ev),
            Msg::Fs(paths) => {
                self.pending_fs.extend(paths);
                self.fs_due.get_or_insert(Instant::now() + Duration::from_millis(120));
                self.needs_redraw = false;
            }
            Msg::Git(root, info) => {
                self.git_running = false;
                if root != self.root {
                    return;
                }
                let head_changed = match (&self.git, &info) {
                    (Some(a), Some(b)) => a.head != b.head,
                    (None, Some(_)) => true,
                    _ => false,
                };
                self.git = info;
                if head_changed {
                    for i in 0..self.tabs.len() {
                        self.load_git_base(i);
                    }
                }
            }
            Msg::GitBase(path, text) => {
                if let Some(i) = self.find_tab(&path) {
                    self.tabs[i].set_git_base(text);
                }
            }
            Msg::Index(root, files) => {
                if root == self.root {
                    self.index = files;
                    self.index_loading = false;
                    if let Overlay::Picker(p) = &self.overlay
                        && p.mode == PickMode::Files
                    {
                        self.refresh_picker();
                    }
                } else {
                    self.index_loading = false;
                }
                if self.index_stale {
                    self.reindex();
                }
            }
            Msg::Search(id, ev) => {
                if id != self.psearch.id {
                    return;
                }
                match ev {
                    SearchEvent::Batch(files) => {
                        for f in files {
                            self.psearch.total += f.matches.len();
                            self.psearch.results.push(f);
                        }
                        self.psearch.rebuild_rows();
                    }
                    SearchEvent::Done { truncated } => {
                        self.psearch.running = false;
                        self.psearch.truncated = truncated;
                    }
                }
            }
            Msg::FollowCwd(block, cwd) => {
                if self.follower.as_ref().map(|f| f.block_id.as_str()) != Some(block.as_str()) {
                    return;
                }
                let cwd = cwd.canonicalize().unwrap_or(cwd);
                if cwd.is_dir() && cwd != self.root {
                    let title = self.follower.as_ref().map(|f| f.title.clone()).unwrap_or_default();
                    self.set_root(cwd.clone());
                    self.info(format!("{title} moved to {}", tilde(&cwd)));
                }
            }
            Msg::FollowLost(block) => {
                if self.follower.as_ref().map(|f| f.block_id.as_str()) == Some(block.as_str()) {
                    self.follower = None;
                    self.error("Stopped following: that Rex pane is gone.");
                }
            }
            Msg::Panes(panes) => {
                if self.auto_follow_pending {
                    self.auto_follow_pending = false;
                    match RexEnv::auto_pick(&panes) {
                        Some(p) => {
                            let p = p.clone();
                            self.follow_pane(p);
                        }
                        None => self.error("No other pane in this Rex tab to follow."),
                    }
                }
                if let Overlay::Picker(p) = &mut self.overlay
                    && p.mode == PickMode::Panes
                {
                    p.panes = panes;
                    p.loading = false;
                    self.refresh_picker();
                }
            }
            Msg::SyntaxReady => {
                for t in self.tabs.iter_mut() {
                    t.detect_language();
                }
            }
        }
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        let poll = (!self.tabs.is_empty()).then_some(self.poll_due);
        [self.fs_due, self.git_due, self.psearch.due, self.toast.as_ref().map(|t| t.until), poll]
            .into_iter()
            .flatten()
            .min()
    }

    /// Run whatever is due: batched file changes, git refresh, search.
    pub fn tick(&mut self) {
        let now = Instant::now();
        if self.fs_due.is_some_and(|d| d <= now) {
            self.fs_due = None;
            let paths: Vec<PathBuf> = self.pending_fs.drain().collect();
            self.apply_fs_changes(paths);
            self.needs_redraw = true;
        }
        if self.git_due.is_some_and(|d| d <= now) && !self.git_running {
            self.git_due = None;
            self.git_running = true;
            let root = self.root.clone();
            let tx = self.tx.clone();
            std::thread::spawn(move || {
                let info = git::load(&root);
                let _ = tx.send(Msg::Git(root, info));
            });
        }
        if self.psearch.due.is_some_and(|d| d <= now) {
            self.psearch.due = None;
            self.run_project_search();
            self.needs_redraw = true;
        }
        if self.poll_due <= now {
            self.poll_due = now + POLL_EVERY;
            for i in 0..self.tabs.len() {
                if self.tabs[i].disk_stamp_changed() {
                    self.check_disk(i);
                    self.needs_redraw = true;
                }
            }
        }
        if self.toast.as_ref().is_some_and(|t| t.until <= now) {
            self.toast = None;
            self.needs_redraw = true;
        }
    }

    fn apply_fs_changes(&mut self, paths: Vec<PathBuf>) {
        let mut tree_dirty = false;
        let mut git_dirty = false;
        for p in &paths {
            if p.components().any(|c| c.as_os_str() == ".git") {
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if matches!(name, "index" | "HEAD" | "ORIG_HEAD") || p.to_string_lossy().contains("/refs/") {
                    git_dirty = true;
                }
                continue;
            }
            tree_dirty = true;
            git_dirty = true;
        }
        if tree_dirty {
            self.tree.refresh();
            self.index_stale = true;
        }
        if git_dirty {
            self.git_due.get_or_insert(Instant::now() + Duration::from_millis(250));
        }
        let changed: HashSet<&PathBuf> = paths.iter().collect();
        for i in 0..self.tabs.len() {
            let Some(path) = self.tabs[i].doc.path.clone() else { continue };
            if changed.contains(&path) || paths.iter().any(|p| path.starts_with(p) && p != &path) {
                self.check_disk(i);
            }
        }
    }

    /// Compare an open file with the disk and reload it if it's safe.
    pub fn check_disk(&mut self, i: usize) {
        let Some(path) = self.tabs[i].doc.path.clone() else { return };
        if !path.exists() {
            if !self.tabs[i].missing_on_disk {
                self.tabs[i].missing_on_disk = true;
                let name = self.tabs[i].title();
                self.error(format!("{name} was deleted or moved on disk"));
            }
            return;
        }
        let Ok(text) = fsops::read_text(&path) else { return };
        let ed = &mut self.tabs[i];
        ed.missing_on_disk = false;
        ed.stamp_now();
        let normalized = if text.contains("\r\n") { text.replace("\r\n", "\n") } else { text.clone() };
        if normalized == ed.doc.text() {
            ed.disk_conflict = false;
            return;
        }
        if ed.doc.is_dirty() {
            ed.disk_conflict = true;
        } else {
            ed.doc.replace_all_text(&text);
            ed.doc.mark_saved();
            let name = ed.title();
            if i == self.active {
                self.info(format!("{name} changed on disk, reloaded"));
            }
        }
    }

    // ----- find in file -----

    pub fn refresh_find(&mut self) {
        if !self.find.open {
            return;
        }
        let Some(ed) = self.tabs.get(self.active) else {
            self.find.matches.clear();
            return;
        };
        let key = (
            self.active,
            ed.doc.version,
            self.find.query.text.clone(),
            self.find.case,
            self.find.word,
            self.find.regex,
        );
        if self.find.key.as_ref() == Some(&key) {
            return;
        }
        self.find.key = Some(key);
        self.find.matches.clear();
        self.find.error = None;
        if self.find.query.text.is_empty() {
            return;
        }
        match self.find.query().build() {
            Ok(re) => {
                let text = ed.doc.text();
                let rope = &ed.doc.rope;
                for m in re.find_iter(&text).take(20_000) {
                    if m.start() == m.end() {
                        continue;
                    }
                    self.find.matches.push((rope.byte_to_char(m.start()), rope.byte_to_char(m.end())));
                }
            }
            Err(e) => self.find.error = Some(e),
        }
    }

    pub fn open_find(&mut self, replace: bool) {
        if self.tabs.is_empty() {
            return;
        }
        let sel_text = self.ed().map(|e| e.doc.selected_text()).unwrap_or_default();
        self.find.open = true;
        self.find.replace_open = replace || self.find.replace_open && self.focus == Focus::Replace;
        if replace {
            self.find.replace_open = true;
        }
        if !sel_text.is_empty() && !sel_text.contains('\n') {
            self.find.query.set(&sel_text);
        }
        self.find.query.select_all();
        self.find.origin = self.ed().map(|e| e.doc.sel.start()).unwrap_or(0);
        self.focus = if replace && !self.find.query.text.is_empty() { Focus::Replace } else { Focus::Find };
        if self.focus == Focus::Replace {
            self.find.replace.select_all();
        }
        self.find.key = None;
        self.refresh_find();
    }

    pub fn close_find(&mut self) {
        self.find.open = false;
        if matches!(self.focus, Focus::Find | Focus::Replace) {
            self.focus = Focus::Editor;
        }
    }

    /// Select the first match at or after `from`, wrapping around.
    pub fn find_from(&mut self, from: usize) {
        self.refresh_find();
        let Some(&(a, b)) = self.find.matches.iter().find(|m| m.0 >= from).or(self.find.matches.first()) else {
            return;
        };
        if let Some(ed) = self.ed_mut() {
            ed.select_range(a, b);
            center_if_offscreen(ed);
        }
    }

    pub fn find_next(&mut self, forward: bool) {
        self.refresh_find();
        let Some(ed) = self.tabs.get(self.active) else { return };
        if self.find.matches.is_empty() {
            return;
        }
        let sel = ed.doc.sel;
        let m = &self.find.matches;
        let target = if forward {
            m.iter().find(|x| x.0 > sel.start() || (x.0 == sel.start() && sel.is_empty())).or(m.first())
        } else {
            m.iter().rev().find(|x| x.0 < sel.start()).or(m.last())
        };
        if let Some(&(a, b)) = target
            && let Some(ed) = self.ed_mut()
        {
            ed.select_range(a, b);
            center_if_offscreen(ed);
        }
    }

    fn replacement_for(&self, matched: &str) -> String {
        let with = self.find.replace.text.clone();
        if self.find.regex
            && let Ok(re) = self.find.query().build()
        {
            return re.replace(matched, with.as_str()).to_string();
        }
        with
    }

    pub fn replace_one(&mut self) {
        self.refresh_find();
        let Some(ed) = self.tabs.get(self.active) else { return };
        let sel = ed.doc.sel;
        if self.find.current(sel).is_none() {
            self.find_next(true);
            return;
        }
        let matched = ed.doc.selected_text();
        let rep = self.replacement_for(&matched);
        let ed = self.ed_mut().unwrap();
        ed.doc.insert(&rep);
        let at = ed.doc.sel.head;
        self.find_from(at);
    }

    pub fn replace_all(&mut self) {
        self.refresh_find();
        let n = self.find.matches.len();
        if n == 0 {
            return;
        }
        let Some(ed) = self.tabs.get(self.active) else { return };
        let changes: Vec<(usize, usize, String)> =
            self.find.matches.iter().map(|&(a, b)| (a, b, self.replacement_for(&ed.doc.slice(a, b)))).collect();
        let ed = self.ed_mut().unwrap();
        ed.doc.replace_each(changes);
        ed.ensure_cursor_visible();
        self.info(format!("Replaced {n} {}", if n == 1 { "match" } else { "matches" }));
    }

    // ----- project search -----

    pub fn open_project_search(&mut self) {
        self.sidebar_visible = true;
        self.side_mode = SideMode::Search;
        self.focus = Focus::Search;
        let sel = self.ed().map(|e| e.doc.selected_text()).unwrap_or_default();
        if !sel.is_empty() && !sel.contains('\n') {
            self.psearch.input.set(&sel);
            self.psearch.due = Some(Instant::now());
        }
        self.psearch.input.select_all();
    }

    pub fn schedule_search(&mut self) {
        self.psearch.due = Some(Instant::now() + Duration::from_millis(180));
    }

    pub fn run_project_search(&mut self) {
        if let Some(c) = self.psearch.cancel.take() {
            c.store(true, Ordering::Relaxed);
        }
        let ps = &mut self.psearch;
        ps.id += 1;
        ps.results.clear();
        ps.rows.clear();
        ps.selected = 0;
        ps.scroll = 0;
        ps.total = 0;
        ps.truncated = false;
        ps.error = None;
        ps.running = false;
        if ps.input.text.is_empty() {
            return;
        }
        let q = Query { text: ps.input.text.clone(), case_sensitive: ps.case, whole_word: ps.word, regex: ps.regex };
        match q.build() {
            Ok(re) => {
                let cancel = Arc::new(AtomicBool::new(false));
                ps.cancel = Some(cancel.clone());
                ps.running = true;
                search::spawn_project_search(self.root.clone(), re, ps.id, cancel, self.tx.clone());
            }
            Err(e) => ps.error = Some(e),
        }
    }

    pub fn open_search_row(&mut self, i: usize, focus_editor: bool) {
        let Some(row) = self.psearch.rows.get(i).copied() else { return };
        self.psearch.selected = i;
        match row {
            SearchRow::File(f) => {
                let path = self.psearch.results[f].path.clone();
                if !self.psearch.collapsed.remove(&path) {
                    self.psearch.collapsed.insert(path);
                }
                self.psearch.rebuild_rows();
            }
            SearchRow::Match(f, m) => {
                let file = &self.psearch.results[f];
                let path = file.path.clone();
                let lm = file.matches[m].clone();
                self.open_at(&path, lm.line, lm.col_start, Some(lm.col_end), true);
                if focus_editor {
                    self.focus = Focus::Editor;
                }
            }
        }
    }

    // ----- picker -----

    pub fn open_picker(&mut self, prefix: &str) {
        if self.index_stale {
            self.reindex();
        }
        let mut p = Picker {
            input: Input::with(prefix),
            mode: PickMode::Files,
            fixed: false,
            items: Vec::new(),
            selected: 0,
            scroll: 0,
            loading: false,
            panes: Vec::new(),
        };
        p.mode = mode_for(&p.input.text);
        self.overlay = Overlay::Picker(p);
        self.refresh_picker();
    }

    pub fn open_pane_picker(&mut self) {
        if self.rex.is_none() {
            self.error("Following a pane only works when artemys runs inside Rex.");
            return;
        }
        self.overlay = Overlay::Picker(Picker {
            input: Input::default(),
            mode: PickMode::Panes,
            fixed: true,
            items: Vec::new(),
            selected: 0,
            scroll: 0,
            loading: true,
            panes: Vec::new(),
        });
        self.refresh_picker();
        self.load_panes();
    }

    pub fn refresh_picker(&mut self) {
        let Overlay::Picker(p) = &self.overlay else { return };
        let raw = p.input.text.clone();
        let mode = if p.fixed { p.mode } else { mode_for(&raw) };
        let query = match mode {
            PickMode::Commands | PickMode::Line if !p.fixed => raw[1..].trim().to_string(),
            _ => raw.trim().to_string(),
        };
        let items = match mode {
            PickMode::Files => self.file_items(&query),
            PickMode::Commands => self.command_items(&query),
            PickMode::Line => self.line_items(&query),
            PickMode::Panes => {
                pane_items(&p.panes, &query, p.loading, self.follower.as_ref().map(|f| f.block_id.as_str()))
            }
        };
        if let Overlay::Picker(p) = &mut self.overlay {
            p.mode = mode;
            p.items = items;
            p.selected = 0;
            p.scroll = 0;
        }
    }

    fn file_items(&self, query: &str) -> Vec<PickItem> {
        let mk = |rel: &str, hl: Vec<u32>, detail: String| {
            let dim = rel.rfind('/').map(|i| rel[..=i].chars().count()).unwrap_or(0);
            PickItem {
                label: rel.to_string(),
                detail,
                hl,
                dim_prefix: dim,
                action: PickAction::Open(self.root.join(rel)),
            }
        };
        if query.is_empty() {
            let mut out = Vec::new();
            let mut seen = HashSet::new();
            for p in &self.recent {
                if let Ok(rel) = p.strip_prefix(&self.root) {
                    let rel = rel.to_string_lossy().to_string();
                    let open = self.find_tab(p).is_some();
                    seen.insert(rel.clone());
                    out.push(mk(&rel, Vec::new(), if open { "open".into() } else { "recent".into() }));
                }
            }
            for rel in self.index.iter().filter(|r| !seen.contains(*r)).take(200) {
                out.push(mk(rel, Vec::new(), String::new()));
            }
            if out.is_empty() && self.index_loading {
                out.push(PickItem {
                    label: "Looking for files…".into(),
                    detail: String::new(),
                    hl: vec![],
                    dim_prefix: 0,
                    action: PickAction::Nothing,
                });
            }
            return out;
        }
        let res = search::fuzzy(query, &self.index, true, 200);
        if res.is_empty() {
            return vec![PickItem {
                label: format!("No files match \"{query}\""),
                detail: String::new(),
                hl: vec![],
                dim_prefix: 0,
                action: PickAction::Nothing,
            }];
        }
        res.into_iter().map(|(i, hl)| mk(&self.index[i], hl, String::new())).collect()
    }

    fn command_items(&self, query: &str) -> Vec<PickItem> {
        let available: Vec<&crate::commands::CmdInfo> = crate::commands::ALL
            .iter()
            .filter(|c| match c.cmd {
                Cmd::StopFollowing => self.follower.is_some(),
                Cmd::FollowPane => self.rex.is_some(),
                _ => true,
            })
            .collect();
        if query.is_empty() {
            return available.iter().map(|c| cmd_item(c, Vec::new())).collect();
        }
        let hay: Vec<String> = available.iter().map(|c| format!("{} {}", c.title, c.aliases)).collect();
        let title_len = |i: usize| available[i].title.chars().count() as u32;
        search::fuzzy(query, &hay, false, 100)
            .into_iter()
            .map(|(i, hl)| cmd_item(available[i], hl.into_iter().filter(|&h| h < title_len(i)).collect()))
            .collect()
    }

    fn line_items(&self, query: &str) -> Vec<PickItem> {
        let total = self.ed().map(|e| e.doc.lines()).unwrap_or(0);
        if total == 0 {
            return vec![PickItem {
                label: "Open a file first".into(),
                detail: String::new(),
                hl: vec![],
                dim_prefix: 0,
                action: PickAction::Nothing,
            }];
        }
        // Accept "::12" too, since Ctrl+G already types the first colon.
        let mut parts = query.trim_start_matches(':').split([':', ',']);
        let line = parts.next().and_then(|s| s.trim().parse::<usize>().ok());
        let col = parts.next().and_then(|s| s.trim().parse::<usize>().ok()).unwrap_or(1);
        match line {
            Some(l) if l >= 1 => {
                let l = l.min(total);
                vec![PickItem {
                    label: format!("Go to line {l}{}", if col > 1 { format!(", column {col}") } else { String::new() }),
                    detail: String::new(),
                    hl: vec![],
                    dim_prefix: 0,
                    action: PickAction::Line(l - 1, col - 1),
                }]
            }
            _ => vec![PickItem {
                label: format!("Type a line number between 1 and {total}"),
                detail: String::new(),
                hl: vec![],
                dim_prefix: 0,
                action: PickAction::Nothing,
            }],
        }
    }

    pub fn pick(&mut self, i: usize) {
        let Overlay::Picker(p) = &self.overlay else { return };
        let Some(item) = p.items.get(i) else { return };
        let action = item.action.clone();
        match action {
            PickAction::Nothing => {}
            PickAction::Open(path) => {
                self.overlay = Overlay::None;
                if self.open_file(&path, false) {
                    self.focus = Focus::Editor;
                    self.tree.reveal(&path.canonicalize().unwrap_or(path));
                }
            }
            PickAction::Cmd(c) => {
                self.overlay = Overlay::None;
                self.run(c);
            }
            PickAction::Line(l, c) => {
                self.overlay = Overlay::None;
                if let Some(ed) = self.ed_mut() {
                    let pos = ed.doc.lc_to_pos(l, c);
                    ed.select_range(pos, pos);
                    center(ed);
                }
                self.focus = Focus::Editor;
            }
            PickAction::Follow(pane) => {
                self.overlay = Overlay::None;
                if let Some(cwd) = pane.cwd.clone() {
                    let cwd = cwd.canonicalize().unwrap_or(cwd);
                    if cwd.is_dir() {
                        self.set_root(cwd);
                    }
                }
                self.follow_pane(pane);
            }
        }
    }

    // ----- clipboard -----

    pub fn copy(&mut self, cut: bool) {
        let Some(ed) = self.tabs.get_mut(self.active) else { return };
        if ed.doc.sel.is_empty() {
            // Nothing selected: copy or cut the whole line.
            let line = ed.doc.line_of(ed.doc.sel.head);
            let text = format!("{}\n", ed.doc.line(line));
            if cut {
                ed.doc.delete_lines();
                ed.ensure_cursor_visible();
            }
            self.clipboard.copy(&text, true);
        } else {
            let text = ed.doc.selected_text();
            if cut {
                ed.doc.insert("");
                ed.ensure_cursor_visible();
            }
            self.clipboard.copy(&text, false);
        }
    }

    pub fn paste_text(&mut self, text: &str, whole_line: bool) {
        let Some(ed) = self.tabs.get_mut(self.active) else { return };
        if whole_line && ed.doc.sel.is_empty() {
            let line = ed.doc.line_of(ed.doc.sel.head);
            let s = ed.doc.line_start(line);
            let head = ed.doc.sel.head;
            ed.doc.sel = Sel::point(s);
            ed.doc.insert(text);
            ed.doc.sel = Sel::point(head + text.chars().count());
        } else {
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            ed.doc.insert(&text);
        }
        ed.preview = false;
        ed.ensure_cursor_visible();
    }

    pub fn paste(&mut self) {
        let (text, whole) = self.clipboard.paste();
        if !text.is_empty() {
            self.paste_text(&text, whole);
        }
    }

    // ----- commands -----

    pub fn run(&mut self, cmd: Cmd) {
        let has_tab = !self.tabs.is_empty();
        match cmd {
            Cmd::Save => {
                if has_tab {
                    self.save(self.active);
                }
            }
            Cmd::SaveAs => {
                if has_tab {
                    self.prompt_save_as(self.active);
                }
            }
            Cmd::SaveAll => {
                if self.save_all() {
                    self.info("Saved all files");
                }
            }
            Cmd::NewFile => {
                let d = self.target_dir();
                self.prompt_new(d, false);
            }
            Cmd::NewFolder => {
                let d = self.target_dir();
                self.prompt_new(d, true);
            }
            Cmd::QuickOpen => self.open_picker(""),
            Cmd::Palette => self.open_picker(">"),
            Cmd::GoToLine => {
                if has_tab {
                    self.open_picker(":");
                }
            }
            Cmd::CloseTab => {
                if has_tab {
                    self.request_close(self.active);
                }
            }
            Cmd::CloseOtherTabs => self.close_others(self.active),
            Cmd::NextTab | Cmd::PrevTab => {
                if self.tabs.len() > 1 {
                    let n = self.tabs.len();
                    self.active = if cmd == Cmd::NextTab { (self.active + 1) % n } else { (self.active + n - 1) % n };
                }
            }
            Cmd::Find => self.open_find(false),
            Cmd::Replace => self.open_find(true),
            Cmd::FindNext => self.find_next(true),
            Cmd::FindPrev => self.find_next(false),
            Cmd::FindInProject => self.open_project_search(),
            Cmd::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
                if !self.sidebar_visible && matches!(self.focus, Focus::Tree | Focus::Search) {
                    self.focus = Focus::Editor;
                }
            }
            Cmd::FocusExplorer => {
                if self.focus == Focus::Tree && has_tab {
                    self.focus = Focus::Editor;
                } else {
                    self.sidebar_visible = true;
                    self.side_mode = SideMode::Files;
                    self.focus = Focus::Tree;
                }
            }
            Cmd::RevealInExplorer => {
                if let Some(p) = self.ed().and_then(|e| e.doc.path.clone()) {
                    self.sidebar_visible = true;
                    self.side_mode = SideMode::Files;
                    self.tree.reveal(&p);
                    self.focus = Focus::Tree;
                }
            }
            Cmd::RefreshExplorer => {
                self.tree.refresh();
                self.git_due = Some(Instant::now());
                self.index_stale = true;
                self.reindex();
            }
            Cmd::CollapseFolders => self.tree.collapse_all(),
            Cmd::ToggleHidden => {
                self.cfg.show_hidden = !self.cfg.show_hidden;
                self.tree.show_hidden = self.cfg.show_hidden;
                self.tree.refresh();
                self.index_stale = true;
                let shown = self.cfg.show_hidden;
                self.info(if shown { "Showing hidden files" } else { "Hiding hidden files" });
                let _ = Config::save_value("show_hidden", if shown { "true" } else { "false" });
            }
            Cmd::RenameFile => {
                let target = if self.focus == Focus::Tree {
                    self.tree.rows.get(self.tree.selected).map(|r| r.path.clone())
                } else {
                    self.ed().and_then(|e| e.doc.path.clone())
                };
                if let Some(p) = target {
                    self.prompt_rename(p);
                }
            }
            Cmd::DeleteFile => {
                let target = if self.focus == Focus::Tree {
                    self.tree.rows.get(self.tree.selected).map(|r| r.path.clone())
                } else {
                    self.ed().and_then(|e| e.doc.path.clone())
                };
                if let Some(p) = target {
                    self.request_delete(p);
                }
            }
            Cmd::ReloadFile => {
                if let Some(ed) = self.ed() {
                    if ed.doc.is_dirty() {
                        let name = ed.title();
                        self.overlay = Overlay::Confirm(Confirm {
                            title: "Reload from disk?".into(),
                            message: format!(
                                "Your unsaved changes to {name} will be replaced with the version on disk. You can still undo it."
                            ),
                            buttons: vec![
                                ("Reload".into(), ConfirmAct::ReloadDiscard(self.active)),
                                ("Cancel".into(), ConfirmAct::Cancel),
                            ],
                            selected: 0,
                        });
                    } else {
                        self.reload_tab(self.active);
                    }
                }
            }
            Cmd::CopyPath | Cmd::CopyRelativePath => {
                if let Some(p) = self.ed().and_then(|e| e.doc.path.clone()) {
                    let s = if cmd == Cmd::CopyPath { p.to_string_lossy().to_string() } else { self.rel(&p) };
                    self.clipboard.copy(&s, false);
                    self.info(format!("Copied {s}"));
                }
            }
            Cmd::OpenFolder => {
                self.overlay = Overlay::Prompt(Prompt {
                    title: "Open folder".into(),
                    hint: "Type a folder path. ~ means your home folder.".into(),
                    input: Input::with(&tilde(&self.root)),
                    kind: PromptKind::OpenFolder,
                    error: None,
                });
            }
            Cmd::FollowPane => self.open_pane_picker(),
            Cmd::StopFollowing => {
                if self.follower.take().is_some() {
                    self.info("Stopped following");
                }
            }
            Cmd::ThemeDark | Cmd::ThemeLight => {
                let name = if cmd == Cmd::ThemeDark { "dark" } else { "light" };
                self.theme = Rc::new(Theme::by_name(name));
                self.cfg.theme = name.into();
                for t in self.tabs.iter_mut() {
                    if let Some(h) = t.hl.as_mut() {
                        h.reset();
                    }
                }
                let _ = Config::save_value("theme", &format!("\"{name}\""));
            }
            Cmd::OpenSettings => match Config::ensure_file() {
                Ok(p) => {
                    self.open_file(&p, false);
                    self.focus = Focus::Editor;
                }
                Err(e) => self.error(format!("Couldn't create the settings file: {}", fsops::friendly(e))),
            },
            Cmd::Shortcuts => self.overlay = Overlay::Help { scroll: 0 },
            Cmd::Quit => self.request_quit(),
            Cmd::ToggleWrap => {
                if let Some(ed) = self.ed_mut() {
                    ed.wrap = !ed.wrap;
                    ed.scroll_sub = 0;
                    ed.scroll_col = 0;
                    ed.ensure_cursor_visible();
                }
            }
            Cmd::Undo
            | Cmd::Redo
            | Cmd::Cut
            | Cmd::Copy
            | Cmd::Paste
            | Cmd::SelectAll
            | Cmd::SelectLine
            | Cmd::ToggleComment
            | Cmd::DuplicateLine
            | Cmd::DeleteLine
            | Cmd::MoveLineUp
            | Cmd::MoveLineDown
            | Cmd::Indent
            | Cmd::Outdent => {
                if has_tab {
                    self.edit_cmd(cmd);
                }
            }
        }
    }

    pub fn close_others(&mut self, keep: usize) {
        let mut i = self.tabs.len();
        while i > 0 {
            i -= 1;
            if i != keep && !self.tabs[i].doc.is_dirty() {
                self.tabs.remove(i);
                if i < keep {
                    self.active = self.active.saturating_sub(1);
                }
            }
        }
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
    }

    /// Commands that change the text in the current editor.
    pub fn edit_cmd(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Copy => return self.copy(false),
            Cmd::Cut => return self.copy(true),
            Cmd::Paste => return self.paste(),
            _ => {}
        }
        let Some(ed) = self.tabs.get_mut(self.active) else { return };
        let before = ed.doc.version;
        let prefix = comment_prefix(ed.doc.path.as_deref());
        match cmd {
            Cmd::Undo => {
                if !ed.doc.undo() {
                    return self.info("Nothing to undo");
                }
            }
            Cmd::Redo => {
                if !ed.doc.redo() {
                    return self.info("Nothing to redo");
                }
            }
            Cmd::SelectAll => ed.doc.select_all(),
            Cmd::SelectLine => ed.doc.select_line(),
            Cmd::ToggleComment => ed.doc.toggle_comment(prefix),
            Cmd::DuplicateLine => ed.doc.duplicate_lines(),
            Cmd::DeleteLine => ed.doc.delete_lines(),
            Cmd::MoveLineUp => ed.doc.move_lines(false),
            Cmd::MoveLineDown => ed.doc.move_lines(true),
            Cmd::Indent => ed.doc.indent_lines(),
            Cmd::Outdent => ed.doc.outdent_lines(),
            _ => {}
        }
        if ed.doc.version != before {
            ed.preview = false;
        }
        ed.ensure_cursor_visible();
    }

    pub fn shortcut_label(cmd: Cmd) -> &'static str {
        info(cmd).keys
    }
}

fn mode_for(text: &str) -> PickMode {
    if text.starts_with('>') {
        PickMode::Commands
    } else if text.starts_with(':') {
        PickMode::Line
    } else {
        PickMode::Files
    }
}

fn cmd_item(c: &crate::commands::CmdInfo, hl: Vec<u32>) -> PickItem {
    PickItem {
        label: c.title.to_string(),
        detail: c.keys.to_string(),
        hl,
        dim_prefix: 0,
        action: PickAction::Cmd(c.cmd),
    }
}

fn pane_items(panes: &[Pane], query: &str, loading: bool, following: Option<&str>) -> Vec<PickItem> {
    if loading && panes.is_empty() {
        return vec![PickItem {
            label: "Looking for Rex panes…".into(),
            detail: String::new(),
            hl: vec![],
            dim_prefix: 0,
            action: PickAction::Nothing,
        }];
    }
    if panes.is_empty() {
        return vec![PickItem {
            label: "No other terminal panes in this session".into(),
            detail: String::new(),
            hl: vec![],
            dim_prefix: 0,
            action: PickAction::Nothing,
        }];
    }
    let labels: Vec<String> = panes
        .iter()
        .map(|p| {
            let mark = if Some(p.block_id.as_str()) == following { " (following)" } else { "" };
            let tab = if p.same_tab { "" } else { " · other tab" };
            format!("{}{tab}{mark}", p.title())
        })
        .collect();
    let order: Vec<(usize, Vec<u32>)> = if query.is_empty() {
        (0..panes.len()).map(|i| (i, vec![])).collect()
    } else {
        search::fuzzy(query, &labels, false, 50)
    };
    order
        .into_iter()
        .map(|(i, hl)| PickItem {
            label: labels[i].clone(),
            detail: panes[i].cwd.as_deref().map(tilde).unwrap_or_default(),
            hl,
            dim_prefix: 0,
            action: PickAction::Follow(panes[i].clone()),
        })
        .collect()
}

fn center(ed: &mut Editor) {
    let h = ed.text_area.height as usize;
    let (line, _, _) = ed.row_of(ed.doc.sel.head);
    ed.scroll_line = line.saturating_sub(h / 3);
    ed.scroll_sub = 0;
    ed.ensure_cursor_visible();
}

fn center_if_offscreen(ed: &mut Editor) {
    let h = ed.text_area.height as usize;
    let line = ed.doc.line_of(ed.doc.sel.head);
    if line < ed.scroll_line || line >= ed.scroll_line + h {
        center(ed);
    }
}

pub fn tilde(p: &Path) -> String {
    if let Ok(home) = std::env::var("HOME")
        && let Ok(rest) = p.strip_prefix(&home)
    {
        return if rest.as_os_str().is_empty() { "~".into() } else { format!("~/{}", rest.to_string_lossy()) };
    }
    p.to_string_lossy().to_string()
}

pub fn expand_tilde(s: &str) -> PathBuf {
    if let Some(rest) = s.strip_prefix("~")
        && let Ok(home) = std::env::var("HOME")
    {
        return PathBuf::from(home).join(rest.trim_start_matches('/'));
    }
    PathBuf::from(s)
}
