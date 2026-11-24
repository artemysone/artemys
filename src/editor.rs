//! One open file: the document plus how it's laid out on screen
//! (scrolling, soft wrap, highlighting and git markers).

use std::path::{Path, PathBuf};

use ratatui::layout::Rect;

use crate::doc::{Doc, Sel};
use crate::git::{self, Mark};
use crate::highlight::{self, Highlighter};
use crate::text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VRow {
    pub line: usize,
    pub sub: usize,
    /// Char range within the line shown on this row.
    pub start: usize,
    pub end: usize,
    pub last_of_line: bool,
}

pub struct Editor {
    pub doc: Doc,
    pub scroll_line: usize,
    pub scroll_sub: usize,
    pub scroll_col: usize,
    pub wrap: bool,
    pub hl: Option<Highlighter>,
    pub language: String,
    /// Opened with a single click; the next single-click open replaces it.
    pub preview: bool,
    /// The file changed on disk while there were unsaved edits.
    pub disk_conflict: bool,
    pub missing_on_disk: bool,
    pub git_base: Option<String>,
    /// Modified time and size of the file when we last read or wrote it.
    pub disk_stamp: Option<(std::time::SystemTime, u64)>,
    pub marks: Vec<Mark>,
    marks_version: u64,
    /// Where the text was drawn last frame, for mouse hit testing.
    pub text_area: Rect,
}

impl Editor {
    pub fn new(doc: Doc, wrap: bool) -> Self {
        let mut e = Editor {
            doc,
            scroll_line: 0,
            scroll_sub: 0,
            scroll_col: 0,
            wrap,
            hl: None,
            language: "Plain Text".into(),
            preview: false,
            disk_conflict: false,
            missing_on_disk: false,
            git_base: None,
            disk_stamp: None,
            marks: Vec::new(),
            marks_version: u64::MAX,
            text_area: Rect::new(0, 0, 80, 24),
        };
        e.detect_language();
        e
    }

    pub fn path(&self) -> Option<&Path> {
        self.doc.path.as_deref()
    }

    pub fn title(&self) -> String {
        self.doc
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".into())
    }

    pub fn detect_language(&mut self) {
        let first = self.doc.line(0);
        let path = self.doc.path.clone().unwrap_or_else(|| PathBuf::from("untitled.txt"));
        match highlight::detect(&path, &first) {
            Some(syn) if self.doc.len() < 8 * 1024 * 1024 => {
                self.language = syn.name.clone();
                self.hl = Some(Highlighter::new(syn));
            }
            Some(syn) => {
                self.language = syn.name.clone();
                self.hl = None;
            }
            None => {
                self.language = language_name_fallback(&path);
                self.hl = None;
            }
        }
    }

    pub fn stamp_now(&mut self) {
        self.disk_stamp = self.path().and_then(stamp);
    }

    /// True when the file on disk looks different from when we last saw it.
    pub fn disk_stamp_changed(&self) -> bool {
        match self.path() {
            Some(p) => stamp(p) != self.disk_stamp,
            None => false,
        }
    }

    pub fn set_git_base(&mut self, base: Option<String>) {
        self.git_base = base;
        self.marks.clear();
        self.marks_version = u64::MAX;
    }

    /// Catch up caches after edits. Call before drawing.
    pub fn sync(&mut self) {
        if let Some(line) = self.doc.take_changed_line()
            && let Some(h) = self.hl.as_mut()
        {
            h.invalidate_from(line);
        }
        if self.marks_version != self.doc.version {
            self.marks_version = self.doc.version;
            self.marks = match &self.git_base {
                Some(base) if self.doc.lines() < 50_000 => git::line_marks(base, &self.doc.text()),
                _ => Vec::new(),
            };
        }
    }

    fn tab(&self) -> usize {
        self.doc.tab_width
    }

    fn wrap_width(&self) -> usize {
        (self.text_area.width as usize).saturating_sub(1).max(1)
    }

    /// Char index where each visual row of `line` starts.
    pub fn row_starts(&self, line: usize) -> Vec<usize> {
        if !self.wrap {
            return vec![0];
        }
        text::wrap_starts(&self.doc.line(line), self.wrap_width(), self.tab())
    }

    fn rows_in(&self, line: usize) -> usize {
        if self.wrap { self.row_starts(line).len() } else { 1 }
    }

    fn step_back(&self, (line, sub): (usize, usize)) -> Option<(usize, usize)> {
        if sub > 0 {
            Some((line, sub - 1))
        } else if line > 0 {
            Some((line - 1, self.rows_in(line - 1) - 1))
        } else {
            None
        }
    }

    fn step_fwd(&self, (line, sub): (usize, usize)) -> Option<(usize, usize)> {
        if sub + 1 < self.rows_in(line) {
            Some((line, sub + 1))
        } else if line + 1 < self.doc.lines() {
            Some((line + 1, 0))
        } else {
            None
        }
    }

    /// The visual row holding char position `pos`.
    pub fn row_of(&self, pos: usize) -> (usize, usize, usize) {
        let (line, col) = self.doc.pos_to_lc(pos);
        let starts = self.row_starts(line);
        let sub = starts.iter().rposition(|&s| s <= col).unwrap_or(0);
        (line, sub, starts[sub])
    }

    pub fn visual_rows(&self, height: usize) -> Vec<VRow> {
        let mut out = Vec::with_capacity(height);
        let mut line = self.scroll_line.min(self.doc.lines().saturating_sub(1));
        let mut sub = self.scroll_sub;
        while out.len() < height && line < self.doc.lines() {
            let len = self.doc.line_len(line);
            let starts = self.row_starts(line);
            let n = starts.len();
            for (i, &s) in starts.iter().enumerate().skip(sub.min(n - 1)) {
                if out.len() >= height {
                    break;
                }
                let e = if i + 1 < n { starts[i + 1] } else { len };
                out.push(VRow { line, sub: i, start: s, end: e, last_of_line: i + 1 == n });
            }
            sub = 0;
            line += 1;
        }
        out
    }

    /// Display column of the cursor relative to its visual row.
    pub fn cursor_screen_col(&self) -> usize {
        let pos = self.doc.sel.head;
        let (line, col) = self.doc.pos_to_lc(pos);
        let t = self.doc.line(line);
        if self.wrap {
            let (_, _, start) = self.row_of(pos);
            let seg: String = t.chars().skip(start).collect();
            text::display_col(&seg, col - start, self.tab())
        } else {
            text::display_col(&t, col, self.tab())
        }
    }

    /// Keep the cursor on screen with a little breathing room.
    pub fn ensure_cursor_visible(&mut self) {
        let h = self.text_area.height as usize;
        if h == 0 {
            return;
        }
        let margin = if h > 10 { 3 } else { 0 };
        let (line, sub, _) = self.row_of(self.doc.sel.head);
        let cur = (line, sub);
        let top = (self.scroll_line, self.scroll_sub);
        if cur < top {
            let mut t = cur;
            for _ in 0..margin {
                match self.step_back(t) {
                    Some(p) => t = p,
                    None => break,
                }
            }
            (self.scroll_line, self.scroll_sub) = t;
        } else {
            // Count rows from the top of the screen to the cursor.
            let limit = h.saturating_sub(1 + margin);
            let mut dist = 0;
            let mut p = top;
            while p < cur && dist <= h {
                match self.step_fwd(p) {
                    Some(n) => p = n,
                    None => break,
                }
                dist += 1;
            }
            if dist > limit {
                let mut t = cur;
                for _ in 0..limit {
                    match self.step_back(t) {
                        Some(n) => t = n,
                        None => break,
                    }
                }
                (self.scroll_line, self.scroll_sub) = t;
            }
        }
        if self.wrap {
            self.scroll_col = 0;
        } else {
            let w = self.text_area.width as usize;
            let col = self.cursor_screen_col();
            let hm = if w > 20 { 4 } else { 0 };
            if col < self.scroll_col + hm.min(col) {
                self.scroll_col = col.saturating_sub(hm);
            } else if col + hm + 1 > self.scroll_col + w {
                self.scroll_col = col + hm + 1 - w;
            }
        }
    }

    pub fn scroll_rows(&mut self, rows: isize) {
        let mut p = (self.scroll_line, self.scroll_sub);
        if rows > 0 {
            for _ in 0..rows {
                // Stop once the last line reaches the top of the screen.
                match self.step_fwd(p) {
                    Some(n) => p = n,
                    None => break,
                }
            }
        } else {
            for _ in 0..(-rows) {
                match self.step_back(p) {
                    Some(n) => p = n,
                    None => break,
                }
            }
        }
        (self.scroll_line, self.scroll_sub) = p;
    }

    pub fn scroll_cols(&mut self, cols: isize) {
        if self.wrap {
            return;
        }
        self.scroll_col = (self.scroll_col as isize + cols).max(0) as usize;
    }

    /// Char position under the screen cell (x, y). Clamps to the text.
    pub fn pos_at(&self, x: u16, y: u16) -> usize {
        let a = self.text_area;
        let rows = self.visual_rows(a.height as usize);
        if rows.is_empty() {
            return 0;
        }
        if y < a.y {
            let r = rows[0];
            return self.doc.line_start(r.line) + r.start;
        }
        let idx = (y - a.y) as usize;
        let Some(r) = rows.get(idx).copied() else {
            // Below the last line: end of the document.
            return self.doc.len();
        };
        let rel = x.saturating_sub(a.x) as usize;
        let t = self.doc.line(r.line);
        self.col_in_row(&t, r, rel)
    }

    fn col_in_row(&self, t: &str, r: VRow, target_col: usize) -> usize {
        let base = self.doc.line_start(r.line);
        if self.wrap {
            let seg: String = t.chars().skip(r.start).take(r.end - r.start).collect();
            let mut c = r.start + text::char_at_col(&seg, target_col, self.tab());
            if !r.last_of_line && c >= r.end {
                c = r.end.saturating_sub(1).max(r.start);
            }
            base + c
        } else {
            base + text::char_at_col(t, self.scroll_col + target_col, self.tab())
        }
    }

    /// Move the cursor up or down by visual rows, keeping the column.
    pub fn move_vertical(&mut self, rows: isize, extend: bool) {
        let goal = match self.doc.goal_col {
            Some(g) => g,
            None => self.cursor_screen_col(),
        };
        let (line, sub, _) = self.row_of(self.doc.sel.head);
        let mut p = (line, sub);
        let mut moved = 0;
        let steps = rows.unsigned_abs();
        let mut hit_edge = false;
        for _ in 0..steps {
            let n = if rows < 0 { self.step_back(p) } else { self.step_fwd(p) };
            match n {
                Some(n) => {
                    p = n;
                    moved += 1;
                }
                None => {
                    hit_edge = true;
                    break;
                }
            }
        }
        let pos = if moved == 0 && hit_edge {
            if rows < 0 { 0 } else { self.doc.len() }
        } else {
            let starts = self.row_starts(p.0);
            let len = self.doc.line_len(p.0);
            let start = starts[p.1.min(starts.len() - 1)];
            let end = starts.get(p.1 + 1).copied().unwrap_or(len);
            let r = VRow { line: p.0, sub: p.1, start, end, last_of_line: p.1 + 1 >= starts.len() };
            let t = self.doc.line(p.0);
            if self.wrap {
                self.col_in_row(&t, r, goal)
            } else {
                self.doc.line_start(p.0) + text::char_at_col(&t, goal, self.tab())
            }
        };
        self.doc.set_head(pos, extend);
        self.doc.goal_col = Some(goal);
    }

    pub fn page(&mut self, down: bool, extend: bool) {
        let h = (self.text_area.height as isize - 2).max(1);
        let rows = if down { h } else { -h };
        self.scroll_rows(rows);
        self.move_vertical(rows, extend);
    }

    /// Line-end for End: end of the visual row when wrapping.
    pub fn end_pos(&self, pos: usize) -> usize {
        let (line, col) = self.doc.pos_to_lc(pos);
        if self.wrap {
            let starts = self.row_starts(line);
            let sub = starts.iter().rposition(|&s| s <= col).unwrap_or(0);
            if let Some(&next) = starts.get(sub + 1) {
                let target = self.doc.line_start(line) + next - 1;
                if target != pos {
                    return target;
                }
            }
        }
        self.doc.line_end(line)
    }

    pub fn select_range(&mut self, a: usize, b: usize) {
        self.doc.sel = Sel::new(a, b);
        self.ensure_cursor_visible();
    }
}

fn stamp(p: &Path) -> Option<(std::time::SystemTime, u64)> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.modified().ok()?, m.len()))
}

fn language_name_fallback(path: &Path) -> String {
    match path.extension().and_then(|e| e.to_str()) {
        Some("txt") | None => "Plain Text".into(),
        Some(e) => e.to_uppercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ed(text: &str, wrap: bool, w: u16, h: u16) -> Editor {
        let mut e = Editor::new(Doc::new(text, None, 4, false), wrap);
        e.text_area = Rect::new(10, 2, w, h);
        e
    }

    #[test]
    fn click_maps_to_text() {
        let e = ed("hello\nworld", false, 40, 10);
        assert_eq!(e.pos_at(10, 2), 0);
        assert_eq!(e.pos_at(13, 3), 9);
        assert_eq!(e.pos_at(30, 3), 11);
        assert_eq!(e.pos_at(12, 9), 11);
    }

    #[test]
    fn wrapped_rows_and_vertical_motion() {
        let mut e = ed("aaaa bbbb cccc\nx", true, 7, 10);
        let rows = e.visual_rows(10);
        assert_eq!(rows.len(), 4);
        assert_eq!((rows[1].start, rows[1].end), (5, 10));
        e.doc.sel = Sel::point(1);
        e.move_vertical(1, false);
        assert_eq!(e.doc.sel.head, 6);
        e.move_vertical(1, false);
        assert_eq!(e.doc.sel.head, 11);
        e.move_vertical(1, false);
        assert_eq!(e.doc.sel.head, 16);
        e.move_vertical(-3, false);
        assert_eq!(e.doc.sel.head, 1);
    }

    #[test]
    fn keeps_goal_column_across_short_lines() {
        let mut e = ed("long line here\nab\nanother long", false, 40, 10);
        e.doc.sel = Sel::point(10);
        e.move_vertical(1, false);
        assert_eq!(e.doc.pos_to_lc(e.doc.sel.head), (1, 2));
        e.move_vertical(1, false);
        assert_eq!(e.doc.pos_to_lc(e.doc.sel.head), (2, 10));
    }

    #[test]
    fn scrolls_to_cursor() {
        let text: String = (0..100).map(|i| format!("line {i}\n")).collect();
        let mut e = ed(&text, false, 40, 20);
        e.doc.sel = Sel::point(e.doc.lc_to_pos(50, 0));
        e.ensure_cursor_visible();
        assert!(e.scroll_line > 30 && e.scroll_line <= 50);
        let rows = e.visual_rows(20);
        assert!(rows.iter().any(|r| r.line == 50));
        e.doc.sel = Sel::point(0);
        e.ensure_cursor_visible();
        assert_eq!(e.scroll_line, 0);
    }

    #[test]
    fn horizontal_scroll() {
        let mut e = ed(&"x".repeat(200), false, 40, 5);
        e.doc.sel = Sel::point(150);
        e.ensure_cursor_visible();
        assert!(e.scroll_col > 100);
        assert!(e.pos_at(10, 2) > 100);
    }
}
