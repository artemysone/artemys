//! Drawing. Every frame rebuilds the list of clickable regions (`hits`).

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, BorderType, Borders, Widget};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::app::*;
use crate::commands::{Cmd, HELP};
use crate::git::{FileStatus, Mark};
use crate::text;
use crate::theme::Theme;

type Cursor = Option<(u16, u16)>;

fn clear(buf: &mut Buffer, r: Rect, style: Style) {
    let r = r.intersection(buf.area);
    for y in r.top()..r.bottom() {
        for x in r.left()..r.right() {
            if let Some(c) = buf.cell_mut((x, y)) {
                c.reset();
                c.set_style(style);
            }
        }
    }
}

/// Draw `s` clipped to `max` cells. Returns the cells used.
fn put(buf: &mut Buffer, x: u16, y: u16, s: &str, max: u16, style: Style) -> u16 {
    if max == 0 || y >= buf.area.bottom() || x >= buf.area.right() {
        return 0;
    }
    let max = max.min(buf.area.right() - x);
    let (nx, _) = buf.set_stringn(x, y, s, max as usize, style);
    nx.saturating_sub(x)
}

fn width(s: &str) -> u16 {
    UnicodeWidthStr::width(s) as u16
}

/// Shorten to `w` cells with an ellipsis.
fn fit(s: &str, w: usize) -> String {
    if UnicodeWidthStr::width(s) <= w {
        return s.to_string();
    }
    if w == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for g in s.graphemes(true) {
        let gw = UnicodeWidthStr::width(g);
        if used + gw + 1 > w {
            break;
        }
        out.push_str(g);
        used += gw;
    }
    out.push('…');
    out
}

/// Shorten from the left, for paths where the end matters most.
fn fit_left(s: &str, w: usize) -> String {
    if UnicodeWidthStr::width(s) <= w {
        return s.to_string();
    }
    let gs: Vec<&str> = s.graphemes(true).collect();
    let mut used = 1;
    let mut start = gs.len();
    while start > 0 {
        let gw = UnicodeWidthStr::width(gs[start - 1]);
        if used + gw > w {
            break;
        }
        used += gw;
        start -= 1;
    }
    format!("…{}", gs[start..].concat())
}

fn wrap_words(s: &str, w: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for word in para.split(' ') {
            let need =
                UnicodeWidthStr::width(cur.as_str()) + UnicodeWidthStr::width(word) + usize::from(!cur.is_empty());
            if need > w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        lines.push(cur);
    }
    lines
}

impl App {
    pub fn render(&mut self, f: &mut Frame) {
        let area = f.area();
        self.size = (area.width, area.height);
        self.hits.clear();
        let t = self.theme.clone();
        let mut cursor: Cursor = None;
        {
            let buf = f.buffer_mut();
            clear(buf, area, Style::default().bg(t.bg).fg(t.fg));
            if area.width < 24 || area.height < 6 {
                put(buf, 0, 0, "artemys: pane too small", area.width, Style::default().fg(t.muted));
                return;
            }
            let status = Rect::new(area.x, area.bottom() - 1, area.width, 1);
            let main = Rect::new(area.x, area.y, area.width, area.height - 1);
            let narrow = main.width < 70;
            let (show_side, sw) = if !self.sidebar_visible {
                (false, 0)
            } else if narrow {
                // In a thin pane the sidebar becomes a full-width drawer while it has focus.
                let open = matches!(self.focus, Focus::Tree | Focus::Search) || self.tabs.is_empty();
                (open, if open { main.width } else { 0 })
            } else {
                (true, self.sidebar_width.clamp(14, main.width / 2))
            };
            if show_side {
                self.render_sidebar(buf, Rect::new(main.x, main.y, sw, main.height), &t, &mut cursor, !narrow);
            }
            if sw < main.width {
                self.render_editor_column(
                    buf,
                    Rect::new(main.x + sw, main.y, main.width - sw, main.height),
                    &t,
                    &mut cursor,
                );
            }
            self.render_status(buf, status, &t);
            self.render_overlay(buf, area, &t, &mut cursor);
        }
        if let Some(pos) = cursor {
            f.set_cursor_position(pos);
        }
        let root_name = self.root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into());
        let title = match self.ed() {
            Some(e) => format!("{} — {root_name}", e.title()),
            None => format!("artemys — {root_name}"),
        };
        if title != self.last_title {
            self.writes.push(format!("\x1b]2;{title}\x07"));
            self.last_title = title;
        }
    }

    // ----- sidebar -----

    fn render_sidebar(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor, resizable: bool) {
        clear(buf, area, Style::default().bg(t.panel).fg(t.fg));
        let mut inner = area;
        if resizable {
            let bx = area.right() - 1;
            let edge_style =
                if self.hover == Some(Hit::SideEdge) || self.drag == Drag::Sidebar { t.accent } else { t.border };
            for y in area.top()..area.bottom() {
                put(buf, bx, y, "│", 1, Style::default().fg(edge_style).bg(t.panel));
            }
            self.hits.push((Rect::new(bx, area.y, 1, area.height), Hit::SideEdge));
            inner.width -= 1;
        }
        // Header with the two panel switches.
        let y = inner.y;
        let mut x = inner.x + 1;
        for (label, mode, hit) in
            [(" Files ", SideMode::Files, Hit::SideFiles), (" Search ", SideMode::Search, Hit::SideSearch)]
        {
            let active = self.side_mode == mode;
            let hovered = self.hover.as_ref() == Some(&hit);
            let style = if active {
                Style::default().fg(t.fg).bg(t.hover).add_modifier(Modifier::BOLD)
            } else if hovered {
                Style::default().fg(t.fg).bg(t.hover)
            } else {
                Style::default().fg(t.muted).bg(t.panel)
            };
            let w = put(buf, x, y, label, inner.right().saturating_sub(x), style);
            self.hits.push((Rect::new(x, y, w, 1), hit));
            x += w + 1;
        }
        if self.follower.is_some() && x + 2 < inner.right() {
            put(buf, inner.right().saturating_sub(2), y, "⇄", 1, Style::default().fg(t.accent).bg(t.panel));
            self.hits.push((Rect::new(inner.right().saturating_sub(2), y, 1, 1), Hit::StatusFollow));
        }
        let body = Rect::new(inner.x, inner.y + 1, inner.width, inner.height.saturating_sub(1));
        match self.side_mode {
            SideMode::Files => self.render_tree(buf, body, t),
            SideMode::Search => self.render_search(buf, body, t, cursor),
        }
    }

    fn render_tree(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        if area.height < 2 {
            return;
        }
        let root_name = self.root.file_name().map(|n| n.to_string_lossy().to_uppercase()).unwrap_or_else(|| "/".into());
        let mut header = format!(" {root_name}");
        if let Some(g) = &self.git
            && !g.branch.is_empty()
        {
            header.push_str(&format!("  ⎇ {}", g.branch));
        }
        put(
            buf,
            area.x,
            area.y,
            &fit(&header, area.width as usize),
            area.width,
            Style::default().fg(t.muted).bg(t.panel).add_modifier(Modifier::BOLD),
        );
        self.hits.push((Rect::new(area.x, area.y, area.width, 1), Hit::TreeEmpty));
        let list = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
        self.hits.push((list, Hit::TreeEmpty));
        self.list_height = list.height as usize;
        let max_scroll = self.tree.rows.len().saturating_sub(list.height as usize);
        self.tree.scroll = self.tree.scroll.min(max_scroll);
        if self.tree.rows.is_empty() {
            put(
                buf,
                list.x + 2,
                list.y,
                "This folder is empty",
                list.width.saturating_sub(2),
                Style::default().fg(t.dim).bg(t.panel),
            );
            return;
        }
        let active_path = self.ed().and_then(|e| e.doc.path.clone());
        for (i, row) in self.tree.rows.iter().enumerate().skip(self.tree.scroll).take(list.height as usize) {
            let y = list.y + (i - self.tree.scroll) as u16;
            let selected = i == self.tree.selected && self.focus == Focus::Tree;
            let is_active = active_path.as_deref() == Some(row.path.as_path());
            let hovered = self.hover == Some(Hit::TreeRow(i));
            let bg = if selected {
                t.selection
            } else if is_active {
                t.selection_dim
            } else if hovered {
                t.hover
            } else {
                t.panel
            };
            let rect = Rect::new(list.x, y, list.width, 1);
            clear(buf, rect, Style::default().bg(bg));
            let status = self.git.as_ref().and_then(|g| g.status(&row.path));
            let dir_changed = row.is_dir && self.git.as_ref().is_some_and(|g| g.dir_has_changes(&row.path));
            let color = match status {
                Some(FileStatus::Modified | FileStatus::Renamed) => t.modified,
                Some(FileStatus::Added | FileStatus::Untracked) => t.added,
                Some(FileStatus::Deleted) => t.deleted,
                Some(FileStatus::Conflict) => t.error,
                Some(FileStatus::Ignored) => t.ignored,
                None if dir_changed => t.modified,
                None => t.fg,
            };
            let indent = 1 + row.depth as u16 * 2;
            let mut x = list.x + indent.min(list.width.saturating_sub(4));
            let icon = if row.is_dir { if row.expanded { "▾ " } else { "▸ " } } else { "  " };
            x += put(buf, x, y, icon, list.right().saturating_sub(x), Style::default().fg(t.dim).bg(bg));
            let badge = match status {
                Some(s) if !row.is_dir && !s.letter().is_empty() => s.letter().to_string(),
                _ if dir_changed => "•".into(),
                _ => String::new(),
            };
            let room = list.right().saturating_sub(x + width(&badge) + 2) as usize;
            let mut style = Style::default().fg(color).bg(bg);
            if is_active {
                style = style.add_modifier(Modifier::BOLD);
            }
            put(buf, x, y, &fit(&row.name, room), room as u16, style);
            if !badge.is_empty() {
                let bx = list.right().saturating_sub(1 + width(&badge));
                put(buf, bx, y, &badge, width(&badge), Style::default().fg(color).bg(bg));
            }
            self.hits.push((rect, Hit::TreeRow(i)));
        }
    }

    fn render_search(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        if area.height < 3 {
            return;
        }
        let input = Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), 1);
        let focused = self.focus == Focus::Search;
        let c = self.psearch.input.render(
            buf,
            input,
            Style::default().bg(t.bg).fg(t.fg),
            Style::default().bg(t.selection).fg(t.fg),
            " Search all files…",
            Style::default().bg(t.bg).fg(t.dim),
        );
        if focused && matches!(self.overlay, Overlay::None) {
            *cursor = Some(c);
        }
        self.hits.push((input, Hit::SearchInput));
        // Options and a summary line.
        let y = area.y + 1;
        let mut x = area.x + 1;
        for (label, opt, on) in [
            ("Aa", Opt::Case, self.psearch.case),
            ("W", Opt::Word, self.psearch.word),
            (".*", Opt::Regex, self.psearch.regex),
        ] {
            let hit = Hit::SearchOpt(opt);
            let style = toggle_style(t, on, self.hover.as_ref() == Some(&hit), t.panel);
            let w = put(buf, x, y, &format!(" {label} "), area.right().saturating_sub(x), style);
            self.hits.push((Rect::new(x, y, w, 1), hit));
            x += w + 1;
        }
        let ps = &self.psearch;
        let (summary, color) = if let Some(e) = &ps.error {
            (e.clone(), t.error)
        } else if ps.input.text.is_empty() {
            (String::new(), t.dim)
        } else if ps.running && ps.results.is_empty() {
            ("Searching…".into(), t.dim)
        } else if ps.results.is_empty() && !ps.running {
            ("No results".into(), t.dim)
        } else {
            let files = ps.results.len();
            let more = if ps.truncated { "+" } else { "" };
            (format!("{}{more} in {files} file{}", ps.total, if files == 1 { "" } else { "s" }), t.muted)
        };
        put(
            buf,
            x,
            y,
            &fit(&summary, area.right().saturating_sub(x + 1) as usize),
            area.right().saturating_sub(x),
            Style::default().fg(color).bg(t.panel),
        );
        let list = Rect::new(area.x, area.y + 2, area.width, area.height - 2);
        self.list_height = list.height as usize;
        let max_scroll = self.psearch.rows.len().saturating_sub(list.height as usize);
        self.psearch.scroll = self.psearch.scroll.min(max_scroll);
        if self.psearch.rows.is_empty() && self.psearch.input.text.is_empty() {
            let lines = ["Type to search every file", "in this folder. Results", "open when you click them."];
            for (i, l) in lines.iter().enumerate() {
                put(
                    buf,
                    list.x + 2,
                    list.y + 1 + i as u16,
                    l,
                    list.width.saturating_sub(3),
                    Style::default().fg(t.dim).bg(t.panel),
                );
            }
        }
        for (k, row) in self.psearch.rows.iter().enumerate().skip(self.psearch.scroll).take(list.height as usize) {
            let y = list.y + (k - self.psearch.scroll) as u16;
            let selected = k == self.psearch.selected && focused;
            let hovered = self.hover == Some(Hit::SearchRow(k));
            let bg = if selected {
                t.selection
            } else if hovered {
                t.hover
            } else {
                t.panel
            };
            let rect = Rect::new(list.x, y, list.width, 1);
            clear(buf, rect, Style::default().bg(bg));
            match *row {
                SearchRow::File(i) => {
                    let f = &self.psearch.results[i];
                    let collapsed = self.psearch.collapsed.contains(&f.path);
                    let name = crate::fsops::display_name(&f.path);
                    let dir = f.path.parent().map(|d| self.rel(d)).unwrap_or_default();
                    let dir = if f.path.parent() == Some(self.root.as_path()) { String::new() } else { dir };
                    let count = format!("{}", f.matches.len());
                    let mut x = list.x + 1;
                    x += put(buf, x, y, if collapsed { "▸ " } else { "▾ " }, 2, Style::default().fg(t.dim).bg(bg));
                    let room = list.right().saturating_sub(x + width(&count) + 2);
                    let nw = put(
                        buf,
                        x,
                        y,
                        &fit(&name, room as usize),
                        room,
                        Style::default().fg(t.fg).bg(bg).add_modifier(Modifier::BOLD),
                    );
                    x += nw + 1;
                    let room = list.right().saturating_sub(x + width(&count) + 2);
                    put(buf, x, y, &fit_left(&dir, room as usize), room, Style::default().fg(t.dim).bg(bg));
                    put(
                        buf,
                        list.right().saturating_sub(1 + width(&count)),
                        y,
                        &count,
                        width(&count),
                        Style::default().fg(t.muted).bg(bg),
                    );
                }
                SearchRow::Match(i, j) => {
                    let m = &self.psearch.results[i].matches[j];
                    let num = format!("{:>4} ", m.line + 1);
                    let mut x = list.x + 1;
                    x += put(buf, x, y, &num, 5, Style::default().fg(t.dim).bg(bg));
                    let (a, b) = m.hl;
                    let pre = &m.preview[..a];
                    let mid = &m.preview[a..b];
                    let post = &m.preview[b..];
                    let room = |x: u16| list.right().saturating_sub(x + 1);
                    x += put(buf, x, y, pre, room(x), Style::default().fg(t.muted).bg(bg));
                    x += put(
                        buf,
                        x,
                        y,
                        mid,
                        room(x),
                        Style::default().fg(t.fg).bg(t.find_current).add_modifier(Modifier::BOLD),
                    );
                    put(buf, x, y, post, room(x), Style::default().fg(t.muted).bg(bg));
                }
            }
            self.hits.push((rect, Hit::SearchRow(k)));
        }
    }

    // ----- editor column -----

    fn render_editor_column(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        self.render_tabs(buf, Rect::new(area.x, area.y, area.width, 1), t);
        let mut y = area.y + 1;
        let bottom = area.bottom();
        if self.tabs.is_empty() {
            self.render_welcome(buf, Rect::new(area.x, y, area.width, bottom - y), t);
            return;
        }
        if self.find.open {
            self.refresh_find();
            let rows = if self.find.replace_open { 2 } else { 1 };
            self.render_find(buf, Rect::new(area.x, y, area.width, rows), t, cursor);
            y += rows;
        }
        let (conflict, missing) = self.ed().map(|e| (e.disk_conflict, e.missing_on_disk)).unwrap_or((false, false));
        if conflict || missing {
            self.render_banner(buf, Rect::new(area.x, y, area.width, 1), t, conflict);
            y += 1;
        }
        if y < bottom {
            self.render_text(buf, Rect::new(area.x, y, area.width, bottom - y), t, cursor);
        }
    }

    fn render_tabs(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        clear(buf, area, Style::default().bg(t.panel));
        self.hits.push((area, Hit::TabBar));
        let menu = " ☰ ";
        let mx = area.right() - width(menu);
        let hovered = self.hover == Some(Hit::MenuButton);
        put(
            buf,
            mx,
            area.y,
            menu,
            width(menu),
            Style::default().fg(if hovered { t.fg } else { t.muted }).bg(if hovered { t.hover } else { t.panel }),
        );
        self.hits.push((Rect::new(mx, area.y, width(menu), 1), Hit::MenuButton));
        if self.tabs.is_empty() {
            return;
        }
        let avail = mx.saturating_sub(area.x);
        let titles: Vec<String> = self
            .tabs
            .iter()
            .map(|e| {
                let name = e.title();
                let dup = self.tabs.iter().filter(|o| o.title() == name).count() > 1;
                match (dup, e.path().and_then(|p| p.parent()).and_then(|p| p.file_name())) {
                    (true, Some(parent)) => format!("{name} · {}", parent.to_string_lossy()),
                    _ => name,
                }
            })
            .collect();
        let widths: Vec<u16> = titles.iter().map(|s| (width(&fit(s, 28)) + 4).min(avail)).collect();
        // Scroll the tab strip so the active tab is visible.
        let mut start = 0;
        while start < self.active && widths[start..=self.active].iter().sum::<u16>() > avail {
            start += 1;
        }
        let mut x = area.x;
        for i in start..self.tabs.len() {
            let w = widths[i];
            if x + w > area.x + avail {
                break;
            }
            let e = &self.tabs[i];
            let active = i == self.active;
            let hovered = matches!(self.hover, Some(Hit::Tab(j)) | Some(Hit::TabClose(j)) if j == i);
            let bg = if active {
                t.bg
            } else if hovered {
                t.hover
            } else {
                t.panel
            };
            let mut style = Style::default().bg(bg).fg(if active { t.fg } else { t.muted });
            if e.preview {
                style = style.add_modifier(Modifier::ITALIC);
            }
            let rect = Rect::new(x, area.y, w, 1);
            clear(buf, rect, Style::default().bg(bg));
            put(buf, x + 1, area.y, &fit(&titles[i], 28), w.saturating_sub(4), style);
            let close_hovered = self.hover == Some(Hit::TabClose(i));
            let (sym, color) = if e.doc.is_dirty() && !close_hovered {
                ("●", t.modified)
            } else if active || hovered {
                ("×", if close_hovered { t.fg } else { t.dim })
            } else {
                (" ", t.dim)
            };
            let cx = x + w - 2;
            let cbg = if close_hovered { t.border } else { bg };
            put(buf, cx, area.y, sym, 1, Style::default().fg(color).bg(cbg));
            self.hits.push((rect, Hit::Tab(i)));
            self.hits.push((Rect::new(cx, area.y, 1, 1), Hit::TabClose(i)));
            x += w;
            if x < area.x + avail {
                put(buf, x, area.y, "│", 1, Style::default().fg(t.faint).bg(t.panel));
                x += 1;
            }
        }
    }

    fn render_welcome(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        let mut actions: Vec<(&str, &str, Cmd)> = vec![
            ("Open a file…", "Ctrl+P", Cmd::QuickOpen),
            ("New file…", "Ctrl+N", Cmd::NewFile),
            ("Search in project", "Ctrl+Shift+F", Cmd::FindInProject),
            ("All commands", "F1", Cmd::Palette),
            ("Keyboard shortcuts", "", Cmd::Shortcuts),
            ("Open another folder…", "", Cmd::OpenFolder),
        ];
        if self.rex.is_some() && self.follower.is_none() {
            actions.push(("Follow a Rex pane…", "", Cmd::FollowPane));
        }
        let w = area.width.min(46);
        let h = actions.len() as u16 + 6;
        let x = area.x + (area.width - w) / 2;
        let mut y = area.y + area.height.saturating_sub(h) / 3;
        put(buf, x, y, "artemys", w, Style::default().fg(t.accent).add_modifier(Modifier::BOLD));
        y += 1;
        put(buf, x, y, &fit_left(&tilde(&self.root), w as usize), w, Style::default().fg(t.dim));
        y += 2;
        for (label, keys, cmd) in actions {
            if y >= area.bottom() {
                break;
            }
            let hit = Hit::Welcome(cmd);
            let hovered = self.hover.as_ref() == Some(&hit);
            let bg = if hovered { t.hover } else { t.bg };
            let rect = Rect::new(x, y, w, 1);
            clear(buf, rect, Style::default().bg(bg));
            put(
                buf,
                x + 1,
                y,
                label,
                w.saturating_sub(2),
                Style::default().fg(if hovered { t.fg } else { t.accent }).bg(bg),
            );
            put(buf, x + w - 1 - width(keys), y, keys, width(keys), Style::default().fg(t.dim).bg(bg));
            self.hits.push((rect, hit));
            y += 1;
        }
        y += 1;
        let tip = "Tip: click a file on the left to open it. Right-click anything for more options.";
        for line in wrap_words(tip, w as usize) {
            if y >= area.bottom() {
                break;
            }
            put(buf, x, y, &line, w, Style::default().fg(t.dim));
            y += 1;
        }
    }

    fn render_find(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        clear(buf, area, Style::default().bg(t.panel));
        let y = area.y;
        let input_w = area.width.saturating_sub(36).clamp(8, 40);
        let ix = area.x + 1;
        let ir = Rect::new(ix, y, input_w, 1);
        let c = self.find.query.render(
            buf,
            ir,
            Style::default().bg(t.bg).fg(t.fg),
            Style::default().bg(t.selection).fg(t.fg),
            " Find",
            Style::default().bg(t.bg).fg(t.dim),
        );
        if self.focus == Focus::Find && matches!(self.overlay, Overlay::None) {
            *cursor = Some(c);
        }
        self.hits.push((ir, Hit::FindInput));
        let mut x = ix + input_w + 1;
        let right = area.right();
        for (label, opt, on) in
            [("Aa", Opt::Case, self.find.case), ("W", Opt::Word, self.find.word), (".*", Opt::Regex, self.find.regex)]
        {
            let hit = Hit::FindOpt(opt);
            let style = toggle_style(t, on, self.hover.as_ref() == Some(&hit), t.panel);
            let w = put(buf, x, y, &format!(" {label} "), right.saturating_sub(x), style);
            self.hits.push((Rect::new(x, y, w, 1), hit));
            x += w;
        }
        x += 1;
        let ed_sel = self.ed().map(|e| e.doc.sel).unwrap_or_default();
        let (count, color) = if self.find.error.is_some() {
            ("Invalid pattern".to_string(), t.error)
        } else if self.find.query.text.is_empty() {
            (String::new(), t.dim)
        } else if self.find.matches.is_empty() {
            ("No results".to_string(), t.error)
        } else {
            match self.find.current(ed_sel) {
                Some(i) => (format!("{} of {}", i + 1, self.find.matches.len()), t.muted),
                None => (format!("{} found", self.find.matches.len()), t.muted),
            }
        };
        let cw = put(buf, x, y, &count, right.saturating_sub(x), Style::default().fg(color).bg(t.panel));
        x += cw.max(1) + 1;
        let mut buttons: Vec<(&str, Hit)> = vec![(" ↑ ", Hit::FindPrev), (" ↓ ", Hit::FindNext)];
        if !self.find.replace_open {
            buttons.push((" Replace ", Hit::FindReplaceToggle));
        }
        for (label, hit) in buttons {
            let w = width(label);
            if x + w + 3 > right {
                break;
            }
            let hovered = self.hover.as_ref() == Some(&hit);
            let style =
                Style::default().fg(if hovered { t.fg } else { t.muted }).bg(if hovered { t.hover } else { t.panel });
            put(buf, x, y, label, w, style);
            self.hits.push((Rect::new(x, y, w, 1), hit));
            x += w;
        }
        let close_x = right - 3;
        let hovered = self.hover == Some(Hit::FindClose);
        put(
            buf,
            close_x,
            y,
            " × ",
            3,
            Style::default().fg(if hovered { t.fg } else { t.muted }).bg(if hovered { t.hover } else { t.panel }),
        );
        self.hits.push((Rect::new(close_x, y, 3, 1), Hit::FindClose));
        if self.find.replace_open && area.height > 1 {
            let y = y + 1;
            let rr = Rect::new(ix, y, input_w, 1);
            let c = self.find.replace.render(
                buf,
                rr,
                Style::default().bg(t.bg).fg(t.fg),
                Style::default().bg(t.selection).fg(t.fg),
                " Replace with",
                Style::default().bg(t.bg).fg(t.dim),
            );
            if self.focus == Focus::Replace && matches!(self.overlay, Overlay::None) {
                *cursor = Some(c);
            }
            self.hits.push((rr, Hit::ReplaceInput));
            let mut x = ix + input_w + 1;
            for (label, hit) in [(" Replace ", Hit::ReplaceOne), (" Replace All ", Hit::ReplaceAll)] {
                let w = width(label);
                if x + w > right {
                    break;
                }
                let hovered = self.hover.as_ref() == Some(&hit);
                let style = Style::default().fg(if hovered { t.fg } else { t.muted }).bg(if hovered {
                    t.border
                } else {
                    t.hover
                });
                put(buf, x, y, label, w, style);
                self.hits.push((Rect::new(x, y, w, 1), hit));
                x += w + 1;
            }
        }
    }

    fn render_banner(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, conflict: bool) {
        let style = Style::default().bg(t.warn_bg).fg(t.warn_fg);
        clear(buf, area, style);
        let msg = if conflict {
            " ⚠ File changed on disk. Your edits aren't saved. "
        } else {
            " ⚠ File was deleted on disk. Save to keep your copy. "
        };
        let mut x = area.x;
        if conflict {
            let btns = [(" Use disk version ", Hit::BannerReload), (" Keep mine ", Hit::BannerKeep)];
            let bw: u16 = btns.iter().map(|b| width(b.0) + 1).sum();
            x += put(
                buf,
                x,
                area.y,
                &fit(msg, area.width.saturating_sub(bw) as usize),
                area.width.saturating_sub(bw),
                style,
            );
            for (label, hit) in btns {
                let hovered = self.hover.as_ref() == Some(&hit);
                let bstyle = Style::default().fg(t.on_accent).bg(if hovered { t.fg } else { t.modified });
                let w = put(buf, x, area.y, label, area.right().saturating_sub(x), bstyle);
                self.hits.push((Rect::new(x, area.y, w, 1), hit));
                x += w + 1;
            }
        } else {
            put(buf, x, area.y, msg, area.width, style);
        }
    }

    fn render_text(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        let show_ln = self.cfg.line_numbers;
        let focus_editor = self.focus == Focus::Editor && matches!(self.overlay, Overlay::None);
        let find_open = self.find.open;
        let active = self.active;
        let ed = &mut self.tabs[active];
        let digits = ed.doc.lines().to_string().len().max(3) as u16;
        let gw = if show_ln { digits + 3 } else { 2 };
        let gw = gw.min(area.width / 2);
        let text_area = Rect::new(area.x + gw, area.y, area.width.saturating_sub(gw + 1), area.height);
        let resized = ed.text_area.width != text_area.width || ed.text_area.height != text_area.height;
        ed.text_area = text_area;
        if resized {
            ed.ensure_cursor_visible();
        }
        ed.sync();
        let rows = ed.visual_rows(area.height as usize);
        if let (Some(hl), Some(first), Some(last)) = (ed.hl.as_mut(), rows.first(), rows.last()) {
            hl.prepare(&ed.doc.rope, first.line, last.line, t);
        }
        let ed = &self.tabs[active];
        let matches: &[(usize, usize)] = if find_open { &self.find.matches } else { &[] };
        let sel = ed.doc.sel;
        let (ss, se) = (sel.start(), sel.end());
        let cur_match = if find_open { self.find.current(sel) } else { None };
        let (head_line, head_col) = ed.doc.pos_to_lc(sel.head);
        let tab = ed.doc.tab_width;
        let total_lines = ed.doc.lines();
        let mut line_cache: Option<(usize, String, usize)> = None;
        for (i, r) in rows.iter().enumerate() {
            let y = area.y + i as u16;
            let is_cur = r.line == head_line;
            let row_bg = if is_cur && sel.is_empty() && focus_editor { t.line_hl } else { t.bg };
            clear(buf, Rect::new(text_area.x, y, text_area.width, 1), Style::default().bg(row_bg));
            // Gutter
            if show_ln && r.sub == 0 {
                let n = format!("{:>w$}", r.line + 1, w = digits as usize);
                put(buf, area.x + 1, y, &n, digits, Style::default().fg(if is_cur { t.muted } else { t.dim }).bg(t.bg));
            }
            let mark_x = area.x + gw - 2;
            match ed.marks.get(r.line) {
                Some(Mark::Added) => {
                    put(buf, mark_x, y, "▎", 1, Style::default().fg(t.added).bg(t.bg));
                }
                Some(Mark::Modified) => {
                    put(buf, mark_x, y, "▎", 1, Style::default().fg(t.modified).bg(t.bg));
                }
                Some(Mark::DeletedBelow) if r.last_of_line => {
                    put(buf, mark_x, y, "▁", 1, Style::default().fg(t.deleted).bg(t.bg));
                }
                _ => {}
            }
            // Text
            let (line_start, line_text) = match &line_cache {
                Some((l, s, st)) if *l == r.line => (*st, s.clone()),
                _ => {
                    let s = ed.doc.line(r.line);
                    let st = ed.doc.line_start(r.line);
                    line_cache = Some((r.line, s.clone(), st));
                    (st, s)
                }
            };
            let spans = ed.hl.as_ref().and_then(|h| h.spans(r.line)).unwrap_or(&[]);
            let indent_cols = if r.sub == 0 { text::line_width(text::indent_of(&line_text), tab) } else { 0 };
            let skip = if ed.wrap { 0 } else { ed.scroll_col };
            let mut col = 0usize;
            let mut ci = 0usize;
            let mut span_i = 0usize;
            // First match that could touch this row.
            let row_abs_start = line_start + r.start;
            let mut mi = matches.partition_point(|m| m.1 <= row_abs_start);
            for (bi, g) in line_text.grapheme_indices(true) {
                let gl = g.chars().count();
                if ci < r.start {
                    ci += gl;
                    continue;
                }
                if ci >= r.end {
                    break;
                }
                let w = text::grapheme_width(g, col, tab);
                let abs = line_start + ci;
                let visible = col >= skip;
                let x = text_area.x as usize + col.saturating_sub(skip);
                if x + w > text_area.right() as usize {
                    break;
                }
                if visible {
                    while span_i < spans.len() && spans[span_i].end <= bi {
                        span_i += 1;
                    }
                    while mi < matches.len() && matches[mi].1 <= abs {
                        mi += 1;
                    }
                    let in_match = matches.get(mi).is_some_and(|m| m.0 <= abs && abs < m.1);
                    let bg = if abs >= ss && abs < se {
                        t.selection
                    } else if in_match && Some(mi) == cur_match {
                        t.find_current
                    } else if in_match {
                        t.find_match
                    } else {
                        row_bg
                    };
                    let mut style = Style::default().bg(bg).fg(t.fg);
                    if let Some(sp) = spans.get(span_i).filter(|s| s.start <= bi) {
                        style = style.fg(sp.fg);
                        if sp.bold {
                            style = style.add_modifier(Modifier::BOLD);
                        }
                        if sp.italic {
                            style = style.add_modifier(Modifier::ITALIC);
                        }
                    }
                    let xu = x as u16;
                    if g == "\t" || (g == " " && col < indent_cols) {
                        for k in 0..w {
                            let c = col + k;
                            let guide = c < indent_cols && c.is_multiple_of(tab) && c > 0 && bg == row_bg;
                            let s = if guide { "│" } else { " " };
                            put(buf, xu + k as u16, y, s, 1, style.fg(t.faint));
                        }
                    } else if g.chars().all(char::is_control) {
                        put(buf, xu, y, "�", 1, style.fg(t.error));
                    } else {
                        put(buf, xu, y, g, w as u16, style);
                    }
                }
                col += w;
                ci += gl;
            }
            // Show that the line break is selected.
            if r.last_of_line && r.line + 1 < total_lines {
                let nl = line_start + r.end;
                if nl >= ss && nl < se {
                    let x = text_area.x as usize + col.saturating_sub(skip);
                    if col >= skip && x < text_area.right() as usize {
                        put(buf, x as u16, y, " ", 1, Style::default().bg(t.selection));
                    }
                }
            }
            if focus_editor
                && is_cur
                && head_col >= r.start
                && (head_col < r.end || (r.last_of_line && head_col == r.end))
            {
                let seg: String = line_text.chars().skip(r.start).take(head_col - r.start).collect();
                let c =
                    if ed.wrap { text::line_width(&seg, tab) } else { text::display_col(&line_text, head_col, tab) };
                if c >= skip {
                    let x = text_area.x as usize + c - skip;
                    if x < text_area.right() as usize + 1 {
                        *cursor = Some((x.min(text_area.right() as usize) as u16, y));
                    }
                }
            }
        }
        // Scrollbar
        let sb_x = text_area.right();
        if total_lines > area.height as usize && sb_x < area.right() {
            let h = area.height as usize;
            let thumb = (h * h / total_lines.max(1)).clamp(1, h);
            let top = ((ed.scroll_line * (h - thumb)) / total_lines.saturating_sub(1).max(1)).min(h - thumb);
            for k in 0..h {
                let on = k >= top && k < top + thumb;
                let color = if on { if self.hover == Some(Hit::Scrollbar) { t.dim } else { t.faint } } else { t.bg };
                put(buf, sb_x, area.y + k as u16, "▐", 1, Style::default().fg(color).bg(t.bg));
            }
            self.hits.push((area, Hit::Editor));
            self.hits.push((Rect::new(sb_x, area.y, 1, area.height), Hit::Scrollbar));
        } else {
            self.hits.push((area, Hit::Editor));
        }
    }

    // ----- status bar -----

    fn render_status(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        let base = Style::default().bg(t.panel).fg(t.muted);
        clear(buf, area, base);
        let mut right: Vec<(String, Option<Hit>, Style, u8)> = Vec::new();
        // (text, hit, style, priority: lower is kept first)
        if let Some(f) = &self.follower {
            right.push((
                format!("⇄ {}", fit(&f.title, 18)),
                Some(Hit::StatusFollow),
                Style::default().fg(t.accent).bg(t.panel),
                2,
            ));
        }
        if let Some(e) = self.ed() {
            let (l, c) = e.doc.pos_to_lc(e.doc.sel.head);
            let n = e.doc.sel.end() - e.doc.sel.start();
            let pos = match (n > 0, area.width < 70) {
                (true, false) => format!("Ln {}, Col {} ({n} selected)", l + 1, c + 1),
                (false, false) => format!("Ln {}, Col {}", l + 1, c + 1),
                (true, true) => format!("{}:{} ({n})", l + 1, c + 1),
                (false, true) => format!("{}:{}", l + 1, c + 1),
            };
            right.push((pos, Some(Hit::StatusPos), base, 1));
            right.push((e.language.clone(), None, base, 2));
            let indent = if e.doc.use_tabs { "Tabs".to_string() } else { format!("Spaces: {}", e.doc.tab_width) };
            right.push((indent, Some(Hit::StatusIndent), base, 4));
            right.push((if e.doc.crlf { "CRLF".into() } else { "LF".into() }, None, base, 5));
            right.push((if e.wrap { "Wrap".into() } else { "No Wrap".into() }, Some(Hit::StatusWrap), base, 3));
        }
        right.push(("F1 Commands".into(), Some(Hit::StatusHelp), Style::default().fg(t.fg).bg(t.panel), 0));
        // Left side text.
        let (left, lstyle) = if let Some(toast) = &self.toast {
            (toast.text.clone(), Style::default().fg(if toast.error { t.error } else { t.fg }).bg(t.panel))
        } else if let Some(h) = self.hover.as_ref().and_then(|h| h.hint()) {
            (h.to_string(), Style::default().fg(t.fg).bg(t.panel))
        } else if let Some(e) = self.ed() {
            let name = e.path().map(|p| self.rel(p)).unwrap_or_else(|| "Untitled".into());
            let dirty = if e.doc.is_dirty() { "  ● unsaved" } else { "" };
            (format!("{name}{dirty}"), base)
        } else {
            (String::new(), base)
        };
        // Drop low priority items until everything fits.
        // A message gets more room than the file name does.
        let min_left =
            if self.toast.is_some() { (width(&left) + 2).min(area.width / 2) } else { 16u16.min(area.width / 3) };
        loop {
            let total: u16 = right.iter().map(|r| width(&r.0) + 2).sum();
            if total + min_left <= area.width || right.len() <= 1 {
                break;
            }
            let worst = right.iter().enumerate().max_by_key(|(_, r)| r.3).map(|(i, _)| i).unwrap();
            right.remove(worst);
        }
        let mut x = area.right();
        let mut placed = Vec::new();
        for (text, hit, style, _) in right.iter().rev() {
            let w = width(text) + 2;
            if x < area.x + w {
                break;
            }
            x -= w;
            placed.push((x, w, text.clone(), hit.clone(), *style));
        }
        for (px, w, text, hit, style) in placed {
            let hovered = hit.is_some() && self.hover == hit;
            let st = if hovered { style.bg(t.hover).fg(t.fg) } else { style };
            put(buf, px, area.y, &format!(" {text} "), w, st);
            if let Some(h) = hit {
                self.hits.push((Rect::new(px, area.y, w, 1), h));
            }
        }
        let mut lx = area.x + 1;
        if self.toast.is_none()
            && let Some(g) = &self.git
            && !g.branch.is_empty()
            && area.width > 60
        {
            let b = format!("⎇ {}", fit(&g.branch, 20));
            lx += put(buf, lx, area.y, &b, x.saturating_sub(lx), Style::default().fg(t.muted).bg(t.panel)) + 2;
        }
        let room = x.saturating_sub(lx + 1);
        put(buf, lx, area.y, &fit(&left, room as usize), room, lstyle);
    }

    // ----- overlays -----

    fn render_overlay(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        if matches!(self.overlay, Overlay::None) {
            return;
        }
        self.hits.push((area, Hit::Backdrop));
        match &self.overlay {
            Overlay::Picker(_) => self.render_picker(buf, area, t, cursor),
            Overlay::Prompt(_) => self.render_prompt(buf, area, t, cursor),
            Overlay::Confirm(_) => self.render_confirm(buf, area, t),
            Overlay::Menu(_) => self.render_menu(buf, area, t),
            Overlay::Help { .. } => self.render_help(buf, area, t),
            Overlay::None => {}
        }
    }

    fn panel(&self, buf: &mut Buffer, r: Rect, t: &Theme, title: &str) -> Rect {
        clear(buf, r, Style::default().bg(t.elevated).fg(t.fg));
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border).bg(t.elevated))
            .style(Style::default().bg(t.elevated))
            .title(ratatui::text::Span::styled(
                title.to_string(),
                Style::default().fg(t.muted).add_modifier(Modifier::BOLD),
            ));
        let inner = block.inner(r);
        block.render(r, buf);
        inner
    }

    fn render_picker(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        let w = area.width.saturating_sub(4).clamp(20, 80);
        let x = area.x + (area.width - w) / 2;
        let max_rows = (area.height.saturating_sub(7) as usize).clamp(1, 14);
        let Overlay::Picker(p) = &mut self.overlay else { return };
        let n = p.items.len();
        let rows = n.clamp(1, max_rows);
        if p.selected < p.scroll {
            p.scroll = p.selected;
        } else if p.selected >= p.scroll + rows {
            p.scroll = p.selected + 1 - rows;
        }
        let h = rows as u16 + 5;
        let r = Rect::new(x, area.y + 1, w, h.min(area.height - 1));
        let (title, placeholder) = match p.mode {
            PickMode::Files => (" Open file ", "File name. Type > for commands, : for a line number"),
            PickMode::Commands => (" Commands ", "What do you want to do?"),
            PickMode::Line => (" Go to line ", "Line number"),
            PickMode::Panes => (" Follow a Rex pane ", "Filter panes"),
        };
        let mode = p.mode;
        let scroll = p.scroll;
        let selected = p.selected;
        let items = p.items.clone();
        let input = p.input.clone();
        let inner = self.panel(buf, r, t, title);
        // Input row
        put(buf, inner.x + 1, inner.y, "›", 1, Style::default().fg(t.accent).bg(t.elevated));
        let ir = Rect::new(inner.x + 3, inner.y, inner.width.saturating_sub(4), 1);
        let c = input.render(
            buf,
            ir,
            Style::default().bg(t.elevated).fg(t.fg),
            Style::default().bg(t.selection).fg(t.fg),
            placeholder,
            Style::default().bg(t.elevated).fg(t.dim),
        );
        *cursor = Some(c);
        self.hits.push((Rect::new(inner.x, inner.y, inner.width, 1), Hit::PickerInput));
        let sep = "─".repeat(inner.width as usize);
        put(buf, inner.x, inner.y + 1, &sep, inner.width, Style::default().fg(t.border).bg(t.elevated));
        for (k, item) in items.iter().enumerate().skip(scroll).take(rows) {
            let y = inner.y + 2 + (k - scroll) as u16;
            if y >= inner.bottom().saturating_sub(1) {
                break;
            }
            let hovered = self.hover == Some(Hit::PickerRow(k));
            let bg = if k == selected {
                t.selection
            } else if hovered {
                t.hover
            } else {
                t.elevated
            };
            let rr = Rect::new(inner.x, y, inner.width, 1);
            clear(buf, rr, Style::default().bg(bg));
            // Keep the detail (a shortcut or a folder) to at most half the row.
            let detail = fit_left(&item.detail, (inner.width / 2).saturating_sub(2) as usize);
            let dw = width(&detail);
            let room = inner.width.saturating_sub(dw + 4) as usize;
            let label = if mode == PickMode::Files { fit_left(&item.label, room) } else { fit(&item.label, room) };
            let offset = item.label.chars().count().saturating_sub(label.chars().count());
            let shift = if offset > 0 { offset as isize - 1 } else { 0 };
            let mut lx = inner.x + 1;
            let nothing = matches!(item.action, PickAction::Nothing);
            for (ci, ch) in label.chars().enumerate() {
                let orig = (ci as isize + shift) as u32;
                let s = ch.to_string();
                let mut style = Style::default().bg(bg).fg(if nothing { t.dim } else { t.fg });
                if !nothing && (ci > 0 || offset == 0) && item.hl.contains(&orig) {
                    style = style.fg(t.accent).add_modifier(Modifier::BOLD);
                } else if (orig as usize) < item.dim_prefix {
                    style = style.fg(t.muted);
                }
                lx += put(buf, lx, y, &s, inner.right().saturating_sub(lx), style);
            }
            if dw > 0 {
                put(buf, inner.right().saturating_sub(1 + dw), y, &detail, dw, Style::default().fg(t.dim).bg(bg));
            }
            self.hits.push((rr, Hit::PickerRow(k)));
        }
        let footer_y = inner.bottom() - 1;
        let footer = if n > rows {
            format!("↑↓ to move · Enter to choose · Esc to close · {n} items")
        } else {
            "↑↓ to move · Enter to choose · Esc to close".into()
        };
        put(
            buf,
            inner.x + 1,
            footer_y,
            &fit(&footer, inner.width as usize - 1),
            inner.width - 1,
            Style::default().fg(t.dim).bg(t.elevated),
        );
    }

    fn render_prompt(&mut self, buf: &mut Buffer, area: Rect, t: &Theme, cursor: &mut Cursor) {
        let Overlay::Prompt(p) = &self.overlay else { return };
        let title = format!(" {} ", p.title);
        let hint = p.hint.clone();
        let error = p.error.clone();
        let input = p.input.clone();
        let w = area.width.saturating_sub(4).clamp(24, 64);
        let hint_lines = wrap_words(&hint, w as usize - 4);
        let h = 5 + hint_lines.len() as u16 + u16::from(error.is_some());
        let r =
            Rect::new(area.x + (area.width - w) / 2, area.y + area.height.saturating_sub(h) / 3, w, h.min(area.height));
        let inner = self.panel(buf, r, t, &title);
        let mut y = inner.y;
        for l in &hint_lines {
            put(buf, inner.x + 1, y, l, inner.width - 2, Style::default().fg(t.muted).bg(t.elevated));
            y += 1;
        }
        y += 1;
        let ir = Rect::new(inner.x + 1, y, inner.width - 2, 1);
        let c = input.render(
            buf,
            ir,
            Style::default().bg(t.bg).fg(t.fg),
            Style::default().bg(t.selection).fg(t.fg),
            "",
            Style::default(),
        );
        *cursor = Some(c);
        self.hits.push((ir, Hit::PromptInput));
        y += 1;
        if let Some(e) = error {
            put(
                buf,
                inner.x + 1,
                y,
                &fit(&e, inner.width as usize - 2),
                inner.width - 2,
                Style::default().fg(t.error).bg(t.elevated),
            );
            y += 1;
        }
        let _ = y;
        put(
            buf,
            inner.x + 1,
            inner.bottom() - 1,
            "Enter to confirm · Esc to cancel",
            inner.width - 2,
            Style::default().fg(t.dim).bg(t.elevated),
        );
    }

    fn render_confirm(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        let Overlay::Confirm(c) = &self.overlay else { return };
        let w = area.width.saturating_sub(4).clamp(24, 64);
        let lines = wrap_words(&c.message, w as usize - 4);
        let h = 5 + lines.len() as u16;
        let r =
            Rect::new(area.x + (area.width - w) / 2, area.y + area.height.saturating_sub(h) / 3, w, h.min(area.height));
        let title = format!(" {} ", c.title);
        let buttons: Vec<String> = c.buttons.iter().map(|b| b.0.clone()).collect();
        let selected = c.selected;
        let inner = self.panel(buf, r, t, &title);
        for (i, l) in lines.iter().enumerate() {
            put(buf, inner.x + 1, inner.y + i as u16, l, inner.width - 2, Style::default().fg(t.fg).bg(t.elevated));
        }
        let y = inner.bottom() - 1;
        let total: u16 = buttons.iter().map(|b| width(b) + 3).sum();
        let mut x = inner.right().saturating_sub(total + 1).max(inner.x);
        for (i, b) in buttons.iter().enumerate() {
            let label = format!(" {b} ");
            let hovered = self.hover == Some(Hit::Button(i));
            let style = if i == selected {
                Style::default().fg(t.on_accent).bg(t.accent).add_modifier(Modifier::BOLD)
            } else if hovered {
                Style::default().fg(t.fg).bg(t.border)
            } else {
                Style::default().fg(t.fg).bg(t.hover)
            };
            let bw = put(buf, x, y, &label, inner.right().saturating_sub(x), style);
            self.hits.push((Rect::new(x, y, bw, 1), Hit::Button(i)));
            x += bw + 1;
        }
    }

    fn render_menu(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        let Overlay::Menu(m) = &self.overlay else { return };
        let label_w = m.items.iter().map(|i| width(&i.label)).max().unwrap_or(4);
        let keys_w = m.items.iter().map(|i| width(&i.keys)).max().unwrap_or(0);
        let w = (label_w + keys_w + 6).min(area.width);
        let seps = m.items.iter().filter(|i| i.sep_before).count() as u16;
        let h = (m.items.len() as u16 + seps + 2).min(area.height);
        let x = if m.x + w > area.right() { area.right().saturating_sub(w) } else { m.x };
        let y = if m.y + 1 + h > area.bottom() { m.y.saturating_sub(h) } else { m.y + 1 };
        let items: Vec<(String, String, bool)> =
            m.items.iter().map(|i| (i.label.clone(), i.keys.clone(), i.sep_before)).collect();
        let selected = m.selected;
        let r = Rect::new(x, y, w, h);
        let inner = self.panel(buf, r, t, "");
        let mut yy = inner.y;
        for (i, (label, keys, sep)) in items.iter().enumerate() {
            if *sep && i > 0 {
                put(
                    buf,
                    inner.x,
                    yy,
                    &"─".repeat(inner.width as usize),
                    inner.width,
                    Style::default().fg(t.border).bg(t.elevated),
                );
                yy += 1;
            }
            if yy >= inner.bottom() {
                break;
            }
            let bg = if selected == Some(i) { t.selection } else { t.elevated };
            let rr = Rect::new(inner.x, yy, inner.width, 1);
            clear(buf, rr, Style::default().bg(bg));
            put(buf, inner.x + 1, yy, label, inner.width - 2, Style::default().fg(t.fg).bg(bg));
            if !keys.is_empty() {
                put(
                    buf,
                    inner.right().saturating_sub(1 + width(keys)),
                    yy,
                    keys,
                    width(keys),
                    Style::default().fg(t.dim).bg(bg),
                );
            }
            self.hits.push((rr, Hit::MenuItem(i)));
            yy += 1;
        }
    }

    fn render_help(&mut self, buf: &mut Buffer, area: Rect, t: &Theme) {
        let w = area.width.saturating_sub(2).min(86);
        let h = area.height.saturating_sub(2);
        let r = Rect::new(area.x + (area.width - w) / 2, area.y + 1, w, h);
        let inner = self.panel(buf, r, t, " Keyboard shortcuts ");
        let mut lines: Vec<(String, String, bool)> = Vec::new();
        for (group, rows) in HELP {
            lines.push((group.to_string(), String::new(), true));
            for (k, d) in *rows {
                lines.push((k.to_string(), d.to_string(), false));
            }
            lines.push((String::new(), String::new(), false));
        }
        lines.push((
            "Everything else is in the command palette: press F1 and start typing.".into(),
            String::new(),
            false,
        ));
        let body_h = inner.height.saturating_sub(1) as usize;
        let max_scroll = lines.len().saturating_sub(body_h);
        let scroll = match &mut self.overlay {
            Overlay::Help { scroll } => {
                *scroll = (*scroll).min(max_scroll);
                *scroll
            }
            _ => 0,
        };
        let key_w = 26u16.min(inner.width / 2);
        for (i, (k, d, header)) in lines.iter().skip(scroll).take(body_h).enumerate() {
            let y = inner.y + i as u16;
            if *header {
                put(
                    buf,
                    inner.x + 1,
                    y,
                    k,
                    inner.width - 2,
                    Style::default().fg(t.accent).bg(t.elevated).add_modifier(Modifier::BOLD),
                );
            } else if d.is_empty() {
                put(buf, inner.x + 1, y, k, inner.width - 2, Style::default().fg(t.muted).bg(t.elevated));
            } else {
                put(buf, inner.x + 3, y, k, key_w, Style::default().fg(t.fg).bg(t.elevated));
                put(
                    buf,
                    inner.x + 3 + key_w,
                    y,
                    d,
                    inner.width.saturating_sub(key_w + 4),
                    Style::default().fg(t.muted).bg(t.elevated),
                );
            }
        }
        let more = if max_scroll > 0 {
            "Scroll or use ↑↓ for more · any other key closes"
        } else {
            "Press any key to close"
        };
        put(buf, inner.x + 1, inner.bottom() - 1, more, inner.width - 2, Style::default().fg(t.dim).bg(t.elevated));
    }
}

fn toggle_style(t: &Theme, on: bool, hovered: bool, bg: ratatui::style::Color) -> Style {
    if on {
        Style::default().fg(t.on_accent).bg(t.accent)
    } else if hovered {
        Style::default().fg(t.fg).bg(t.hover)
    } else {
        Style::default().fg(t.muted).bg(bg)
    }
}
