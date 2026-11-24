//! Keyboard and mouse handling.

use std::time::{Duration, Instant};

use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use crate::app::*;
use crate::commands::Cmd;
use crate::doc::Sel;

const DOUBLE_CLICK: Duration = Duration::from_millis(450);

struct Mods {
    ctrl: bool,
    shift: bool,
    alt: bool,
}

fn mods(k: &KeyEvent) -> Mods {
    let m = k.modifiers;
    let upper = matches!(k.code, KeyCode::Char(c) if c.is_ascii_uppercase());
    Mods {
        ctrl: m.contains(KeyModifiers::CONTROL),
        shift: m.contains(KeyModifiers::SHIFT) || upper,
        alt: m.contains(KeyModifiers::ALT) || m.contains(KeyModifiers::META),
    }
}

impl App {
    pub fn handle_event(&mut self, ev: Event) {
        match ev {
            Event::Key(k) if k.kind != KeyEventKind::Release => self.handle_key(k),
            Event::Mouse(m) => self.handle_mouse(m),
            Event::Paste(s) => self.handle_paste(&s),
            Event::Resize(w, h) => self.size = (w, h),
            Event::FocusGained => {
                // Catch changes the watcher may have missed while away.
                for i in 0..self.tabs.len() {
                    self.check_disk(i);
                }
            }
            _ => self.needs_redraw = false,
        }
    }

    fn handle_paste(&mut self, s: &str) {
        let first_line = s.lines().next().unwrap_or("");
        match &mut self.overlay {
            Overlay::Picker(p) => {
                p.input.insert(first_line);
                self.refresh_picker();
                return;
            }
            Overlay::Prompt(p) => {
                p.input.insert(first_line);
                return;
            }
            Overlay::None => {}
            _ => return,
        }
        match self.focus {
            Focus::Find => {
                self.find.query.insert(first_line);
                let o = self.find.origin;
                self.find_from(o);
            }
            Focus::Replace => self.find.replace.insert(first_line),
            Focus::Search => {
                self.psearch.input.insert(first_line);
                self.schedule_search();
            }
            Focus::Editor | Focus::Tree => {
                if !self.tabs.is_empty() {
                    self.focus = Focus::Editor;
                    self.paste_text(s, false);
                }
            }
        }
    }

    pub fn handle_key(&mut self, k: KeyEvent) {
        if !matches!(self.overlay, Overlay::None) {
            return self.overlay_key(k);
        }
        if let Some(cmd) = self.global_cmd(&k) {
            return self.run(cmd);
        }
        match self.focus {
            Focus::Editor => self.editor_key(k),
            Focus::Tree => self.tree_key(k),
            Focus::Find | Focus::Replace => self.find_key(k),
            Focus::Search => self.search_key(k),
        }
    }

    fn global_cmd(&self, k: &KeyEvent) -> Option<Cmd> {
        let m = mods(k);
        Some(match k.code {
            KeyCode::F(1) => Cmd::Palette,
            KeyCode::F(2) => Cmd::RenameFile,
            KeyCode::F(3) if m.shift => Cmd::FindPrev,
            KeyCode::F(3) => Cmd::FindNext,
            KeyCode::PageDown if m.ctrl => Cmd::NextTab,
            KeyCode::PageUp if m.ctrl => Cmd::PrevTab,
            KeyCode::Char(c) if m.ctrl && !m.alt => match c.to_ascii_lowercase() {
                's' if m.shift => Cmd::SaveAs,
                's' => Cmd::Save,
                'p' if m.shift => Cmd::Palette,
                'p' | 'o' => Cmd::QuickOpen,
                'n' => Cmd::NewFile,
                'w' => Cmd::CloseTab,
                'q' => Cmd::Quit,
                'b' => Cmd::ToggleSidebar,
                'e' => Cmd::FocusExplorer,
                'f' if m.shift => Cmd::FindInProject,
                'f' => Cmd::Find,
                'r' | 'h' => Cmd::Replace,
                'g' => Cmd::GoToLine,
                _ => return None,
            },
            // Option+Z on a Mac keyboard types Ω when Option isn't sent as Alt.
            KeyCode::Char('z') | KeyCode::Char('Z') if m.alt => Cmd::ToggleWrap,
            KeyCode::Char('Ω') => Cmd::ToggleWrap,
            _ => return None,
        })
    }

    fn editor_key(&mut self, k: KeyEvent) {
        let m = mods(&k);
        let pairs = self.cfg.auto_pairs;
        if self.tabs.is_empty() {
            return;
        }
        // Shortcuts that map onto shared commands.
        if let KeyCode::Char(c) = k.code
            && m.ctrl
        {
            let cmd = match c.to_ascii_lowercase() {
                'a' => Some(Cmd::SelectAll),
                'c' => Some(Cmd::Copy),
                'x' => Some(Cmd::Cut),
                'v' => Some(Cmd::Paste),
                'z' if m.shift => Some(Cmd::Redo),
                'z' => Some(Cmd::Undo),
                'y' => Some(Cmd::Redo),
                'l' => Some(Cmd::SelectLine),
                'd' => Some(Cmd::DuplicateLine),
                'k' if m.shift => Some(Cmd::DeleteLine),
                '/' | '7' | '_' => Some(Cmd::ToggleComment),
                ']' => Some(Cmd::Indent),
                '[' => Some(Cmd::Outdent),
                _ => None,
            };
            if let Some(cmd) = cmd {
                return self.edit_cmd(cmd);
            }
            return;
        }
        let find_open = self.find.open;
        let ed = &mut self.tabs[self.active];
        let before = ed.doc.version;
        let vertical = matches!(k.code, KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown);
        if !vertical {
            ed.doc.goal_col = None;
        }
        let d = &mut ed.doc;
        match k.code {
            KeyCode::Char(c) if m.alt => match c {
                'b' => d.set_head(d.word_left_pos(d.sel.head), m.shift),
                'f' => d.set_head(d.word_right_pos(d.sel.head), m.shift),
                _ => {}
            },
            KeyCode::Char(c) => d.type_char(c, pairs),
            KeyCode::Enter => d.newline(),
            KeyCode::Tab => {
                let (l0, l1) = d.sel_lines();
                if l0 != l1 {
                    d.indent_lines();
                } else if d.use_tabs {
                    d.insert("\t");
                } else {
                    let (line, col) = d.pos_to_lc(d.sel.start());
                    let dc = crate::text::display_col(&d.line(line), col, d.tab_width);
                    let n = d.tab_width - dc % d.tab_width;
                    d.insert(&" ".repeat(n));
                }
            }
            KeyCode::BackTab => d.outdent_lines(),
            KeyCode::Backspace if m.ctrl || m.alt => d.delete_word_left(),
            KeyCode::Backspace if k.modifiers.contains(KeyModifiers::SUPER) => d.delete_to_line_start(),
            KeyCode::Backspace => d.backspace(),
            KeyCode::Delete if m.ctrl || m.alt => d.delete_word_right(),
            KeyCode::Delete => d.delete_forward(),
            KeyCode::Left => {
                let p = if m.ctrl || m.alt {
                    d.word_left_pos(d.sel.head)
                } else if !m.shift && !d.sel.is_empty() {
                    d.sel.start()
                } else {
                    d.left_pos(d.sel.head)
                };
                d.set_head(p, m.shift);
            }
            KeyCode::Right => {
                let p = if m.ctrl || m.alt {
                    d.word_right_pos(d.sel.head)
                } else if !m.shift && !d.sel.is_empty() {
                    d.sel.end()
                } else {
                    d.right_pos(d.sel.head)
                };
                d.set_head(p, m.shift);
            }
            KeyCode::Up | KeyCode::Down => {
                let up = k.code == KeyCode::Up;
                if m.alt {
                    d.move_lines(!up);
                } else if m.ctrl {
                    ed.scroll_rows(if up { -1 } else { 1 });
                    return;
                } else {
                    if !m.shift && !d.sel.is_empty() {
                        let p = if up { d.sel.start() } else { d.sel.end() };
                        d.sel = Sel::point(p);
                    }
                    ed.move_vertical(if up { -1 } else { 1 }, m.shift);
                }
            }
            KeyCode::Home => {
                let p = if m.ctrl { 0 } else { d.home_pos(d.sel.head) };
                d.set_head(p, m.shift);
            }
            KeyCode::End => {
                let p = if m.ctrl { d.len() } else { ed.end_pos(ed.doc.sel.head) };
                ed.doc.set_head(p, m.shift);
            }
            KeyCode::PageUp => ed.page(false, m.shift),
            KeyCode::PageDown => ed.page(true, m.shift),
            KeyCode::Esc => {
                if find_open {
                    self.close_find();
                    return;
                }
                let h = d.sel.head;
                d.sel = Sel::point(h);
            }
            _ => return,
        }
        let ed = &mut self.tabs[self.active];
        if ed.doc.version != before {
            ed.preview = false;
        }
        ed.ensure_cursor_visible();
    }

    fn tree_key(&mut self, k: KeyEvent) {
        let m = mods(&k);
        let n = self.tree.rows.len();
        let h = self.list_height.max(1);
        let sel = self.tree.selected;
        match k.code {
            KeyCode::Up => self.tree.selected = sel.saturating_sub(1),
            KeyCode::Down => self.tree.selected = (sel + 1).min(n.saturating_sub(1)),
            KeyCode::Home => self.tree.selected = 0,
            KeyCode::End => self.tree.selected = n.saturating_sub(1),
            KeyCode::PageUp => self.tree.selected = sel.saturating_sub(h),
            KeyCode::PageDown => self.tree.selected = (sel + h).min(n.saturating_sub(1)),
            KeyCode::Enter | KeyCode::Char(' ') => self.activate_tree_row(sel, true),
            KeyCode::Right => {
                if let Some(r) = self.tree.rows.get(sel).cloned() {
                    if r.is_dir {
                        if r.expanded {
                            self.tree.selected = (sel + 1).min(n.saturating_sub(1));
                        } else {
                            self.tree.expand(&r.path);
                        }
                    } else {
                        self.open_file(&r.path, true);
                    }
                }
            }
            KeyCode::Left => {
                if let Some(r) = self.tree.rows.get(sel).cloned() {
                    if r.is_dir && r.expanded {
                        self.tree.collapse(&r.path);
                    } else if let Some(p) = self.tree.parent_index(sel) {
                        self.tree.selected = p;
                    }
                }
            }
            KeyCode::Delete => {
                if let Some(r) = self.tree.rows.get(sel) {
                    let p = r.path.clone();
                    self.request_delete(p);
                }
            }
            KeyCode::Backspace if k.modifiers.contains(KeyModifiers::SUPER) => {
                if let Some(r) = self.tree.rows.get(sel) {
                    let p = r.path.clone();
                    self.request_delete(p);
                }
            }
            KeyCode::Esc | KeyCode::Tab => {
                if !self.tabs.is_empty() {
                    self.focus = Focus::Editor;
                }
            }
            KeyCode::Char(c) if !m.ctrl && !m.alt => {
                // Jump to the next item starting with the typed letter.
                let lc = c.to_lowercase().next().unwrap_or(c);
                let found = (1..=n)
                    .map(|i| (sel + i) % n.max(1))
                    .find(|&i| self.tree.rows[i].name.to_lowercase().starts_with(lc));
                if let Some(i) = found {
                    self.tree.selected = i;
                }
            }
            _ => {}
        }
        self.tree.ensure_visible(h);
    }

    pub fn activate_tree_row(&mut self, i: usize, pin: bool) {
        let Some(r) = self.tree.rows.get(i).cloned() else { return };
        self.tree.selected = i;
        if r.is_dir {
            self.tree.toggle(&r.path);
        } else if self.open_file(&r.path, !pin) {
            self.focus = Focus::Editor;
        }
    }

    fn find_key(&mut self, k: KeyEvent) {
        let m = mods(&k);
        let in_replace = self.focus == Focus::Replace;
        match k.code {
            KeyCode::Esc => return self.close_find(),
            KeyCode::Enter if in_replace && m.ctrl => return self.replace_all(),
            KeyCode::Enter if in_replace => return self.replace_one(),
            KeyCode::Enter => return self.find_next(!m.shift),
            KeyCode::Down => return self.find_next(true),
            KeyCode::Up => return self.find_next(false),
            KeyCode::Tab | KeyCode::BackTab => {
                if self.find.replace_open {
                    self.focus = if in_replace { Focus::Find } else { Focus::Replace };
                }
                return;
            }
            KeyCode::Char(c) if m.alt => {
                match c.to_ascii_lowercase() {
                    'c' => self.find.case = !self.find.case,
                    'w' => self.find.word = !self.find.word,
                    'r' => self.find.regex = !self.find.regex,
                    _ => return,
                }
                let o = self.find.origin;
                return self.find_from(o);
            }
            _ => {}
        }
        if in_replace {
            self.find.replace.key(k);
        } else if self.find.query.key(k) {
            let o = self.find.origin;
            self.find_from(o);
        }
    }

    fn search_key(&mut self, k: KeyEvent) {
        let m = mods(&k);
        let n = self.psearch.rows.len();
        match k.code {
            KeyCode::Esc => {
                self.focus = if self.tabs.is_empty() { Focus::Tree } else { Focus::Editor };
                if self.tabs.is_empty() {
                    self.side_mode = SideMode::Files;
                }
            }
            KeyCode::Down => {
                self.psearch.selected = (self.psearch.selected + 1).min(n.saturating_sub(1));
                self.preview_search_row();
            }
            KeyCode::Up => {
                self.psearch.selected = self.psearch.selected.saturating_sub(1);
                self.preview_search_row();
            }
            KeyCode::Enter => {
                let i = self.psearch.selected;
                self.open_search_row(i, true);
            }
            KeyCode::Char(c) if m.alt => {
                match c.to_ascii_lowercase() {
                    'c' => self.psearch.case = !self.psearch.case,
                    'w' => self.psearch.word = !self.psearch.word,
                    'r' => self.psearch.regex = !self.psearch.regex,
                    _ => return,
                }
                self.run_project_search();
            }
            _ => {
                if self.psearch.input.key(k) {
                    self.schedule_search();
                }
            }
        }
        let h = self.list_height.max(1);
        let ps = &mut self.psearch;
        if ps.selected < ps.scroll {
            ps.scroll = ps.selected;
        } else if ps.selected >= ps.scroll + h {
            ps.scroll = ps.selected + 1 - h;
        }
    }

    /// Show the selected search match in the editor without leaving the list.
    fn preview_search_row(&mut self) {
        let i = self.psearch.selected;
        if matches!(self.psearch.rows.get(i), Some(SearchRow::Match(..))) {
            self.open_search_row(i, false);
        }
    }

    fn overlay_key(&mut self, k: KeyEvent) {
        let m = mods(&k);
        match &mut self.overlay {
            Overlay::None => {}
            Overlay::Picker(p) => {
                let n = p.items.len();
                match k.code {
                    KeyCode::Esc => self.overlay = Overlay::None,
                    KeyCode::Up => p.selected = p.selected.checked_sub(1).unwrap_or(n.saturating_sub(1)),
                    KeyCode::Down => p.selected = if p.selected + 1 >= n { 0 } else { p.selected + 1 },
                    KeyCode::Char('p') | KeyCode::Char('k') if m.ctrl => p.selected = p.selected.saturating_sub(1),
                    KeyCode::Char('n') | KeyCode::Char('j') if m.ctrl => {
                        p.selected = (p.selected + 1).min(n.saturating_sub(1))
                    }
                    KeyCode::PageUp => p.selected = p.selected.saturating_sub(10),
                    KeyCode::PageDown => p.selected = (p.selected + 10).min(n.saturating_sub(1)),
                    KeyCode::Enter => {
                        let i = p.selected;
                        self.pick(i);
                    }
                    _ => {
                        if p.input.key(k) {
                            self.refresh_picker();
                        }
                    }
                }
            }
            Overlay::Prompt(p) => match k.code {
                KeyCode::Esc => self.overlay = Overlay::None,
                KeyCode::Enter => self.submit_prompt(),
                _ => {
                    if p.input.key(k) {
                        p.error = None;
                    }
                }
            },
            Overlay::Confirm(c) => {
                let n = c.buttons.len();
                match k.code {
                    KeyCode::Esc => self.overlay = Overlay::None,
                    KeyCode::Left | KeyCode::BackTab | KeyCode::Up => c.selected = (c.selected + n - 1) % n,
                    KeyCode::Right | KeyCode::Tab | KeyCode::Down => c.selected = (c.selected + 1) % n,
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        let act = c.buttons[c.selected].1.clone();
                        self.confirm(act);
                    }
                    KeyCode::Char(ch) if !m.ctrl => {
                        // First letter of a button presses it, like a dialog on a desktop.
                        let lc = ch.to_ascii_lowercase();
                        if let Some(b) = c.buttons.iter().find(|b| b.0.to_ascii_lowercase().starts_with(lc)) {
                            let act = b.1.clone();
                            self.confirm(act);
                        }
                    }
                    _ => {}
                }
            }
            Overlay::Menu(menu) => {
                let n = menu.items.len();
                match k.code {
                    KeyCode::Esc => self.overlay = Overlay::None,
                    KeyCode::Up => menu.selected = Some(menu.selected.map_or(n - 1, |s| (s + n - 1) % n)),
                    KeyCode::Down => menu.selected = Some(menu.selected.map_or(0, |s| (s + 1) % n)),
                    KeyCode::Enter => {
                        if let Some(i) = menu.selected {
                            self.run_menu(i);
                        }
                    }
                    _ => {}
                }
            }
            Overlay::Help { scroll } => match k.code {
                KeyCode::Up => *scroll = scroll.saturating_sub(1),
                KeyCode::Down => *scroll += 1,
                KeyCode::PageUp => *scroll = scroll.saturating_sub(10),
                KeyCode::PageDown => *scroll += 10,
                _ => self.overlay = Overlay::None,
            },
        }
    }

    pub fn run_menu(&mut self, i: usize) {
        let Overlay::Menu(menu) = &self.overlay else { return };
        let Some(item) = menu.items.get(i) else { return };
        let act = item.act.clone();
        self.overlay = Overlay::None;
        match act {
            MenuAct::Cmd(c) => self.run(c),
            MenuAct::Open(p) => {
                if self.open_file(&p, false) {
                    self.focus = Focus::Editor;
                }
            }
            MenuAct::NewFileIn(d) => self.prompt_new(d, false),
            MenuAct::NewFolderIn(d) => self.prompt_new(d, true),
            MenuAct::Rename(p) => self.prompt_rename(p),
            MenuAct::Delete(p) => self.request_delete(p),
            MenuAct::CopyPath(p) => {
                let s = p.to_string_lossy().to_string();
                self.clipboard.copy(&s, false);
                self.info(format!("Copied {s}"));
            }
            MenuAct::CopyRel(p) => {
                let s = self.rel(&p);
                self.clipboard.copy(&s, false);
                self.info(format!("Copied {s}"));
            }
            MenuAct::CloseTab(i) => self.request_close(i),
            MenuAct::CloseOthers(i) => {
                self.active = i;
                self.close_others(i);
            }
        }
    }

    // ----- mouse -----

    pub fn hit_at(&self, x: u16, y: u16) -> Option<(Rect, Hit)> {
        self.hits.iter().rev().find(|(r, _)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height).cloned()
    }

    pub fn handle_mouse(&mut self, m: MouseEvent) {
        let (x, y) = (m.column, m.row);
        let hit = self.hit_at(x, y);
        let h = hit.as_ref().map(|(_, h)| h.clone());
        match m.kind {
            MouseEventKind::Moved => {
                if let (Overlay::Menu(menu), Some(Hit::MenuItem(i))) = (&mut self.overlay, &h) {
                    menu.selected = Some(*i);
                }
                if h == self.hover {
                    self.needs_redraw = false;
                }
                self.hover = h;
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let now = Instant::now();
                let count = match self.last_click {
                    Some((t, lx, ly, c)) if now.duration_since(t) < DOUBLE_CLICK && lx.abs_diff(x) <= 1 && ly == y => {
                        (c % 3) + 1
                    }
                    _ => 1,
                };
                self.last_click = Some((now, x, y, count));
                if let Some((rect, hit)) = hit {
                    self.click(rect, hit, x, y, count, m.modifiers.contains(KeyModifiers::SHIFT));
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => self.drag_to(x, y),
            MouseEventKind::Up(MouseButton::Left) => {
                if self.drag == Drag::Sidebar {
                    let _ = crate::config::Config::save_value("sidebar_width", &self.sidebar_width.to_string());
                }
                self.drag = Drag::None;
            }
            MouseEventKind::Down(MouseButton::Right) => self.context_menu(h, x, y),
            MouseEventKind::ScrollUp => self.wheel(h, -3, m.modifiers.contains(KeyModifiers::SHIFT)),
            MouseEventKind::ScrollDown => self.wheel(h, 3, m.modifiers.contains(KeyModifiers::SHIFT)),
            MouseEventKind::ScrollLeft => self.wheel(h, -3, true),
            MouseEventKind::ScrollRight => self.wheel(h, 3, true),
            _ => self.needs_redraw = false,
        }
    }

    fn click(&mut self, rect: Rect, hit: Hit, x: u16, y: u16, count: u8, shift: bool) {
        if !matches!(hit, Hit::MenuItem(_)) && matches!(self.overlay, Overlay::Menu(_)) {
            self.overlay = Overlay::None;
            if matches!(hit, Hit::Backdrop) {
                return;
            }
        }
        match hit {
            Hit::Backdrop => {
                if matches!(self.overlay, Overlay::Picker(_) | Overlay::Help { .. }) {
                    self.overlay = Overlay::None;
                }
            }
            Hit::Tab(i) => {
                self.active = i;
                self.focus = Focus::Editor;
                if count >= 2 {
                    self.tabs[i].preview = false;
                }
            }
            Hit::TabClose(i) => self.request_close(i),
            Hit::TabBar => {}
            Hit::MenuButton | Hit::StatusHelp => self.run(Cmd::Palette),
            Hit::SideFiles => {
                self.side_mode = SideMode::Files;
                self.focus = Focus::Tree;
            }
            Hit::SideSearch => self.open_project_search(),
            Hit::SideEdge => self.drag = Drag::Sidebar,
            Hit::Scrollbar => {
                self.drag = Drag::Scrollbar;
                self.scroll_to_y(y);
            }
            Hit::TreeRow(i) => {
                self.focus = Focus::Tree;
                let is_dir = self.tree.rows.get(i).is_some_and(|r| r.is_dir);
                if is_dir {
                    self.tree.selected = i;
                    if count == 1 {
                        self.activate_tree_row(i, false);
                    }
                } else {
                    self.activate_tree_row(i, count >= 2);
                }
            }
            Hit::TreeEmpty => self.focus = Focus::Tree,
            Hit::Editor => self.editor_click(x, y, count, shift),
            Hit::FindInput => {
                self.focus = Focus::Find;
                self.find.query.click(x - rect.x, rect.width);
            }
            Hit::ReplaceInput => {
                self.focus = Focus::Replace;
                self.find.replace.click(x - rect.x, rect.width);
            }
            Hit::FindOpt(o) => {
                match o {
                    Opt::Case => self.find.case = !self.find.case,
                    Opt::Word => self.find.word = !self.find.word,
                    Opt::Regex => self.find.regex = !self.find.regex,
                }
                let origin = self.find.origin;
                self.find_from(origin);
            }
            Hit::FindPrev => self.find_next(false),
            Hit::FindNext => self.find_next(true),
            Hit::FindClose => self.close_find(),
            Hit::FindReplaceToggle => {
                self.find.replace_open = !self.find.replace_open;
                self.focus = if self.find.replace_open { Focus::Replace } else { Focus::Find };
            }
            Hit::ReplaceOne => self.replace_one(),
            Hit::ReplaceAll => self.replace_all(),
            Hit::BannerReload => {
                let i = self.active;
                self.reload_tab(i);
            }
            Hit::BannerKeep => {
                if let Some(ed) = self.ed_mut() {
                    ed.disk_conflict = false;
                }
            }
            Hit::SearchInput => {
                self.focus = Focus::Search;
                self.psearch.input.click(x - rect.x, rect.width);
            }
            Hit::SearchOpt(o) => {
                match o {
                    Opt::Case => self.psearch.case = !self.psearch.case,
                    Opt::Word => self.psearch.word = !self.psearch.word,
                    Opt::Regex => self.psearch.regex = !self.psearch.regex,
                }
                self.focus = Focus::Search;
                self.run_project_search();
            }
            Hit::SearchRow(i) => self.open_search_row(i, true),
            Hit::StatusFollow => self.run(Cmd::FollowPane),
            Hit::StatusPos => self.run(Cmd::GoToLine),
            Hit::StatusWrap => self.run(Cmd::ToggleWrap),
            Hit::StatusIndent => {
                if let Some(ed) = self.ed_mut() {
                    ed.doc.use_tabs = !ed.doc.use_tabs;
                }
            }
            Hit::Welcome(c) => self.run(c),
            Hit::PickerInput => {
                if let Overlay::Picker(p) = &mut self.overlay {
                    p.input.click(x - rect.x, rect.width);
                }
            }
            Hit::PickerRow(i) => self.pick(i),
            Hit::Button(i) => {
                if let Overlay::Confirm(c) = &self.overlay
                    && let Some(b) = c.buttons.get(i)
                {
                    let act = b.1.clone();
                    self.confirm(act);
                }
            }
            Hit::MenuItem(i) => self.run_menu(i),
            Hit::PromptInput => {
                if let Overlay::Prompt(p) = &mut self.overlay {
                    p.input.click(x - rect.x, rect.width);
                }
            }
        }
    }

    fn editor_click(&mut self, x: u16, y: u16, count: u8, shift: bool) {
        self.focus = Focus::Editor;
        let Some(ed) = self.tabs.get_mut(self.active) else { return };
        let pos = ed.pos_at(x, y);
        ed.doc.goal_col = None;
        if shift && count == 1 {
            ed.doc.sel.head = pos;
            let a = ed.doc.sel.anchor;
            self.drag = Drag::Select { mode: SelMode::Char, a, b: a };
            return;
        }
        match count {
            2 => {
                ed.doc.select_word_at(pos);
                self.drag = Drag::Select { mode: SelMode::Word, a: ed.doc.sel.start(), b: ed.doc.sel.end() };
            }
            3 => {
                ed.doc.select_line_at(pos);
                self.drag = Drag::Select { mode: SelMode::Line, a: ed.doc.sel.start(), b: ed.doc.sel.end() };
            }
            _ => {
                ed.doc.sel = Sel::point(pos);
                self.drag = Drag::Select { mode: SelMode::Char, a: pos, b: pos };
            }
        }
    }

    fn drag_to(&mut self, x: u16, y: u16) {
        match self.drag {
            Drag::None => self.needs_redraw = false,
            Drag::Scrollbar => self.scroll_to_y(y),
            Drag::Sidebar => {
                let max = self.size.0.saturating_sub(20).max(14);
                self.sidebar_width = (x + 1).clamp(14, max);
            }
            Drag::Select { mode, a, b } => {
                let Some(ed) = self.tabs.get_mut(self.active) else { return };
                let area = ed.text_area;
                if area.height == 0 {
                    return;
                }
                // Dragging past the top or bottom edge scrolls.
                if y < area.y {
                    ed.scroll_rows(-1);
                } else if y >= area.y + area.height {
                    ed.scroll_rows(1);
                }
                let cy = y.clamp(area.y, area.y + area.height - 1);
                let cx = x.max(area.x);
                let pos = ed.pos_at(cx, cy);
                let d = &mut ed.doc;
                match mode {
                    SelMode::Char => d.sel.head = pos,
                    SelMode::Word => {
                        let save = d.sel;
                        d.select_word_at(pos);
                        let (ws, we) = (d.sel.start(), d.sel.end());
                        d.sel = save;
                        d.sel = if ws < a { Sel::new(b, ws) } else { Sel::new(a, we.max(b)) };
                    }
                    SelMode::Line => {
                        let line = d.line_of(pos);
                        let ls = d.line_start(line);
                        let le = if line + 1 < d.lines() { d.line_start(line + 1) } else { d.len() };
                        d.sel = if ls < a { Sel::new(b, ls) } else { Sel::new(a, le.max(b)) };
                    }
                }
            }
        }
    }

    /// Jump the editor so the scrollbar thumb sits under the mouse.
    fn scroll_to_y(&mut self, y: u16) {
        let Some(ed) = self.ed_mut() else { return };
        let a = ed.text_area;
        if a.height == 0 {
            return;
        }
        let rel = y.saturating_sub(a.y).min(a.height - 1) as usize;
        let total = ed.doc.lines();
        let line = rel * total.saturating_sub(1) / (a.height as usize - 1).max(1);
        ed.scroll_line = line.saturating_sub(a.height as usize / 2).min(total.saturating_sub(1));
        ed.scroll_sub = 0;
    }

    fn wheel(&mut self, hit: Option<Hit>, rows: isize, horizontal: bool) {
        match (&mut self.overlay, &hit) {
            (Overlay::Picker(p), Some(Hit::PickerRow(_) | Hit::PickerInput)) => {
                let n = p.items.len();
                p.selected = (p.selected as isize + rows.signum()).clamp(0, n.saturating_sub(1) as isize) as usize;
                return;
            }
            (Overlay::Help { scroll }, _) => {
                *scroll = (*scroll as isize + rows).max(0) as usize;
                return;
            }
            (Overlay::None, _) => {}
            _ => return,
        }
        match hit {
            Some(Hit::Editor) | Some(Hit::Scrollbar) | Some(Hit::Tab(_)) | Some(Hit::TabBar) => {
                if let Some(ed) = self.ed_mut() {
                    if horizontal {
                        ed.scroll_cols(rows * 2);
                    } else {
                        ed.scroll_rows(rows);
                    }
                }
            }
            Some(Hit::TreeRow(_)) | Some(Hit::TreeEmpty) => {
                let max = self.tree.rows.len().saturating_sub(self.list_height);
                self.tree.scroll = (self.tree.scroll as isize + rows).clamp(0, max as isize) as usize;
            }
            Some(Hit::SearchRow(_)) => {
                let max = self.psearch.rows.len().saturating_sub(self.list_height);
                self.psearch.scroll = (self.psearch.scroll as isize + rows).clamp(0, max as isize) as usize;
            }
            _ => self.needs_redraw = false,
        }
    }

    fn context_menu(&mut self, hit: Option<Hit>, x: u16, y: u16) {
        let item = |label: &str, keys: &str, act: MenuAct, sep: bool| MenuItem {
            label: label.into(),
            keys: keys.into(),
            act,
            sep_before: sep,
        };
        let cmd = |c: Cmd, sep: bool| {
            let i = crate::commands::info(c);
            MenuItem {
                label: i.title.trim_end_matches('…').to_string(),
                keys: i.keys.into(),
                act: MenuAct::Cmd(c),
                sep_before: sep,
            }
        };
        let items: Vec<MenuItem> = match hit {
            Some(Hit::Editor) => {
                if self.tabs.is_empty() {
                    return;
                }
                // Right-clicking outside the selection moves the cursor first.
                if let Some(ed) = self.ed_mut() {
                    let pos = ed.pos_at(x, y);
                    if pos < ed.doc.sel.start() || pos > ed.doc.sel.end() {
                        ed.doc.sel = Sel::point(pos);
                    }
                }
                self.focus = Focus::Editor;
                vec![
                    cmd(Cmd::Cut, false),
                    cmd(Cmd::Copy, false),
                    cmd(Cmd::Paste, false),
                    cmd(Cmd::SelectAll, true),
                    cmd(Cmd::ToggleComment, false),
                    cmd(Cmd::Find, true),
                    cmd(Cmd::FindInProject, false),
                    cmd(Cmd::GoToLine, false),
                    cmd(Cmd::CopyRelativePath, true),
                    cmd(Cmd::RevealInExplorer, false),
                ]
            }
            Some(Hit::TreeRow(i)) => {
                let Some(r) = self.tree.rows.get(i).cloned() else { return };
                self.tree.selected = i;
                self.focus = Focus::Tree;
                let dir = if r.is_dir { r.path.clone() } else { r.path.parent().unwrap_or(&self.root).to_path_buf() };
                let mut v = Vec::new();
                if !r.is_dir {
                    v.push(item("Open", "Enter", MenuAct::Open(r.path.clone()), false));
                }
                v.push(item("New File…", "", MenuAct::NewFileIn(dir.clone()), !r.is_dir));
                v.push(item("New Folder…", "", MenuAct::NewFolderIn(dir), false));
                v.push(item("Rename…", "F2", MenuAct::Rename(r.path.clone()), true));
                v.push(item("Delete…", "Delete", MenuAct::Delete(r.path.clone()), false));
                v.push(item("Copy Path", "", MenuAct::CopyPath(r.path.clone()), true));
                v.push(item("Copy Relative Path", "", MenuAct::CopyRel(r.path), false));
                v
            }
            Some(Hit::TreeEmpty) | Some(Hit::SideFiles) => {
                self.focus = Focus::Tree;
                vec![
                    item("New File…", "", MenuAct::NewFileIn(self.root.clone()), false),
                    item("New Folder…", "", MenuAct::NewFolderIn(self.root.clone()), false),
                    cmd(Cmd::RefreshExplorer, true),
                    cmd(Cmd::CollapseFolders, false),
                    cmd(Cmd::ToggleHidden, false),
                    cmd(Cmd::OpenFolder, true),
                ]
            }
            Some(Hit::Tab(i)) | Some(Hit::TabClose(i)) => {
                self.active = i;
                let path = self.tabs.get(i).and_then(|t| t.doc.path.clone());
                let mut v = vec![
                    item("Close", "Ctrl+W", MenuAct::CloseTab(i), false),
                    item("Close Others", "", MenuAct::CloseOthers(i), false),
                ];
                if let Some(p) = path {
                    v.push(item("Copy Path", "", MenuAct::CopyPath(p.clone()), true));
                    v.push(item("Copy Relative Path", "", MenuAct::CopyRel(p), false));
                    v.push(cmd(Cmd::RevealInExplorer, false));
                }
                v
            }
            _ => {
                self.needs_redraw = false;
                return;
            }
        };
        self.overlay = Overlay::Menu(Menu { x, y, items, selected: None });
    }
}
