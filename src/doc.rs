//! The text document: a rope, one selection, and undo history.
//! Everything here is independent of the screen so it can be unit tested.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ropey::Rope;

use crate::text;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Sel {
    pub anchor: usize,
    pub head: usize,
}

impl Sel {
    pub fn point(p: usize) -> Self {
        Sel { anchor: p, head: p }
    }
    pub fn new(anchor: usize, head: usize) -> Self {
        Sel { anchor, head }
    }
    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }
    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Insert,
    Delete,
    Other,
}

#[derive(Clone, Debug)]
struct Edit {
    at: usize,
    del: String,
    ins: String,
}

#[derive(Clone, Debug)]
struct Group {
    id: u64,
    edits: Vec<Edit>,
    before: Sel,
    after: Sel,
    kind: Kind,
    time: Instant,
}

pub struct Doc {
    pub rope: Rope,
    pub path: Option<PathBuf>,
    pub sel: Sel,
    /// Display column to aim for when moving up and down.
    pub goal_col: Option<usize>,
    pub crlf: bool,
    pub use_tabs: bool,
    pub tab_width: usize,
    /// Bumped on every change to the text.
    pub version: u64,
    /// Smallest line index changed since the last call to `take_changed_line`.
    changed_line: Option<usize>,
    undo: Vec<Group>,
    redo: Vec<Group>,
    next_id: u64,
    saved_id: u64,
}

const COALESCE: Duration = Duration::from_millis(1200);

impl Doc {
    pub fn new(text: &str, path: Option<PathBuf>, tab_width: usize, default_tabs: bool) -> Self {
        let crlf = text.contains("\r\n");
        let normalized = if crlf { text.replace("\r\n", "\n") } else { text.to_string() };
        let use_tabs = detect_tabs(&normalized).unwrap_or(default_tabs);
        Doc {
            rope: Rope::from_str(&normalized),
            path,
            sel: Sel::default(),
            goal_col: None,
            crlf,
            use_tabs,
            tab_width: tab_width.max(1),
            version: 0,
            changed_line: Some(0),
            undo: Vec::new(),
            redo: Vec::new(),
            next_id: 1,
            saved_id: 0,
        }
    }

    pub fn empty() -> Self {
        Doc::new("", None, 4, false)
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// Text as it should be written to disk (restores CRLF endings).
    pub fn disk_text(&self) -> String {
        let t = self.rope.to_string();
        if self.crlf { t.replace('\n', "\r\n") } else { t }
    }

    pub fn len(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn is_empty(&self) -> bool {
        self.rope.len_chars() == 0
    }

    pub fn lines(&self) -> usize {
        self.rope.len_lines()
    }

    /// One line's text without its trailing newline.
    pub fn line(&self, i: usize) -> String {
        if i >= self.rope.len_lines() {
            return String::new();
        }
        let mut s = self.rope.line(i).to_string();
        if s.ends_with('\n') {
            s.pop();
        }
        s
    }

    pub fn line_start(&self, i: usize) -> usize {
        self.rope.line_to_char(i.min(self.rope.len_lines()))
    }

    pub fn line_len(&self, i: usize) -> usize {
        self.line(i).chars().count()
    }

    pub fn line_end(&self, i: usize) -> usize {
        self.line_start(i) + self.line_len(i)
    }

    pub fn line_of(&self, pos: usize) -> usize {
        self.rope.char_to_line(pos.min(self.len()))
    }

    /// (line, column in chars)
    pub fn pos_to_lc(&self, pos: usize) -> (usize, usize) {
        let pos = pos.min(self.len());
        let l = self.rope.char_to_line(pos);
        (l, pos - self.rope.line_to_char(l))
    }

    pub fn lc_to_pos(&self, line: usize, col: usize) -> usize {
        let line = line.min(self.lines().saturating_sub(1));
        self.line_start(line) + col.min(self.line_len(line))
    }

    pub fn slice(&self, a: usize, b: usize) -> String {
        let a = a.min(self.len());
        let b = b.min(self.len()).max(a);
        self.rope.slice(a..b).to_string()
    }

    pub fn char_at(&self, pos: usize) -> Option<char> {
        (pos < self.len()).then(|| self.rope.char(pos))
    }

    pub fn selected_text(&self) -> String {
        self.slice(self.sel.start(), self.sel.end())
    }

    pub fn is_dirty(&self) -> bool {
        self.top_id() != self.saved_id
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    fn top_id(&self) -> u64 {
        self.undo.last().map(|g| g.id).unwrap_or(0)
    }

    pub fn mark_saved(&mut self) {
        self.saved_id = self.top_id();
    }

    pub fn take_changed_line(&mut self) -> Option<usize> {
        self.changed_line.take()
    }

    fn note_change(&mut self, pos: usize) {
        let l = self.rope.char_to_line(pos.min(self.len()));
        self.changed_line = Some(self.changed_line.map_or(l, |c| c.min(l)));
        self.version += 1;
    }

    pub fn indent_unit(&self) -> String {
        if self.use_tabs { "\t".into() } else { " ".repeat(self.tab_width) }
    }

    // ----- the one place text changes -----

    /// Apply non-overlapping replacements `(start, end, text)` given in original
    /// coordinates, then set the selection. Recorded as one undo step.
    fn apply(&mut self, mut changes: Vec<(usize, usize, String)>, after: Sel, kind: Kind) {
        changes.retain(|(a, b, t)| a != b || !t.is_empty());
        if changes.is_empty() {
            self.sel = after;
            return;
        }
        changes.sort_by_key(|c| std::cmp::Reverse(c.0));
        let before = self.sel;
        let mut edits = Vec::with_capacity(changes.len());
        for (a, b, t) in changes {
            let a = a.min(self.len());
            let b = b.min(self.len()).max(a);
            let del = self.rope.slice(a..b).to_string();
            self.rope.remove(a..b);
            self.rope.insert(a, &t);
            self.note_change(a);
            edits.push(Edit { at: a, del, ins: t });
        }
        let after = clamp_sel(after, self.len());
        self.sel = after;
        self.goal_col = None;
        self.redo.clear();
        let now = Instant::now();
        let id = self.next_id;
        self.next_id += 1;
        if let Some(top) = self.undo.last_mut() {
            let can_merge = kind != Kind::Other
                && top.kind == kind
                && top.after == before
                && now.duration_since(top.time) < COALESCE
                && top.edits.len() + edits.len() < 400
                && !edits.iter().any(|e| e.ins.contains('\n'))
                && top.id != self.saved_id;
            if can_merge {
                top.edits.extend(edits);
                top.after = after;
                top.time = now;
                top.id = id;
                return;
            }
        }
        self.undo.push(Group { id, edits, before, after, kind, time: now });
        if self.undo.len() > 2000 {
            self.undo.remove(0);
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(g) = self.undo.pop() else { return false };
        for e in g.edits.iter().rev() {
            let end = e.at + e.ins.chars().count();
            self.rope.remove(e.at..end.min(self.len()));
            self.rope.insert(e.at, &e.del);
            self.note_change(e.at);
        }
        self.sel = clamp_sel(g.before, self.len());
        self.goal_col = None;
        self.redo.push(g);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(g) = self.redo.pop() else { return false };
        for e in g.edits.iter() {
            let end = e.at + e.del.chars().count();
            self.rope.remove(e.at..end.min(self.len()));
            self.rope.insert(e.at, &e.ins);
            self.note_change(e.at);
        }
        self.sel = clamp_sel(g.after, self.len());
        self.goal_col = None;
        self.undo.push(g);
        true
    }

    // ----- editing commands -----

    /// Replace the selection with `s` (used for paste and plain inserts).
    pub fn insert(&mut self, s: &str) {
        let (a, b) = (self.sel.start(), self.sel.end());
        let after = Sel::point(a + s.chars().count());
        let kind = if s.chars().count() == 1 && b == a { Kind::Insert } else { Kind::Other };
        self.apply(vec![(a, b, s.to_string())], after, kind);
    }

    /// Type one character, with bracket and quote pairing.
    pub fn type_char(&mut self, c: char, pairs: bool) {
        let (a, b) = (self.sel.start(), self.sel.end());
        let next = self.char_at(b);
        let prev = if a > 0 { self.char_at(a - 1) } else { None };
        if pairs {
            if let Some(close) = closing_for(c) {
                if a != b {
                    // Wrap the selection.
                    let inner = self.selected_text();
                    let n = inner.chars().count();
                    let text = format!("{c}{inner}{close}");
                    self.apply(vec![(a, b, text)], Sel::new(a + 1, a + 1 + n), Kind::Other);
                    return;
                }
                let next_ok = next.is_none_or(|n| n.is_whitespace() || ")]}>,;:".contains(n));
                let is_quote = c == close;
                let prev_ok = !is_quote || prev.is_none_or(|p| !(p.is_alphanumeric() || p == c));
                if next_ok && prev_ok {
                    self.apply(vec![(a, a, format!("{c}{close}"))], Sel::point(a + 1), Kind::Insert);
                    return;
                }
            }
            if a == b && next == Some(c) && is_closer(c) && self.closer_was_auto(a) {
                self.sel = Sel::point(a + 1);
                return;
            }
        }
        self.insert(&c.to_string());
    }

    /// Typing a closer when the same closer is next to the cursor just steps
    /// over it, as long as there is a matching opener earlier on the line.
    fn closer_was_auto(&self, pos: usize) -> bool {
        let Some(c) = self.char_at(pos) else { return false };
        let (line, col) = self.pos_to_lc(pos);
        let before: String = self.line(line).chars().take(col).collect();
        match c {
            '"' | '\'' | '`' => before.chars().filter(|&x| x == c).count() % 2 == 1,
            _ => {
                let open = match c {
                    ')' => '(',
                    ']' => '[',
                    '}' => '{',
                    _ => return false,
                };
                before.contains(open)
            }
        }
    }

    /// Insert a newline, keeping the current indentation and indenting after
    /// an opening bracket or a trailing colon.
    pub fn newline(&mut self) {
        let (a, b) = (self.sel.start(), self.sel.end());
        let (line, col) = self.pos_to_lc(a);
        let text = self.line(line);
        let indent = text::indent_of(&text).to_string();
        let before: String = text.chars().take(col).collect();
        let trimmed = before.trim_end();
        let prev = trimmed.chars().last();
        let next = self.char_at(b);
        let opens = matches!(prev, Some('{' | '[' | '('));
        let colon = prev == Some(':') && self.is_python();
        let unit = self.indent_unit();
        if opens && matches!((prev, next), (Some('{'), Some('}')) | (Some('['), Some(']')) | (Some('('), Some(')'))) {
            let ins = format!("\n{indent}{unit}\n{indent}");
            let cursor = a + 1 + indent.chars().count() + unit.chars().count();
            self.apply(vec![(a, b, ins)], Sel::point(cursor), Kind::Other);
            return;
        }
        let extra = if opens || colon { unit } else { String::new() };
        // Don't carry indentation when the cursor sits inside it.
        let indent = if col < indent.chars().count() { indent.chars().take(col).collect() } else { indent };
        let ins = format!("\n{indent}{extra}");
        let n = ins.chars().count();
        self.apply(vec![(a, b, ins)], Sel::point(a + n), Kind::Other);
    }

    fn is_python(&self) -> bool {
        self.path.as_ref().and_then(|p| p.extension()).is_some_and(|e| e == "py" || e == "pyi")
    }

    pub fn backspace(&mut self) {
        let (a, b) = (self.sel.start(), self.sel.end());
        if a != b {
            self.apply(vec![(a, b, String::new())], Sel::point(a), Kind::Other);
            return;
        }
        if a == 0 {
            return;
        }
        let (line, col) = self.pos_to_lc(a);
        // Delete an empty auto-pair in one go.
        if let (Some(p), Some(n)) = (self.char_at(a - 1), self.char_at(a))
            && closing_for(p) == Some(n)
        {
            self.apply(vec![(a - 1, a + 1, String::new())], Sel::point(a - 1), Kind::Delete);
            return;
        }
        let text = self.line(line);
        let start = if col == 0 {
            a - 1
        } else {
            let lead = text::indent_of(&text).chars().count();
            if col <= lead && !self.use_tabs && text.chars().take(col).all(|c| c == ' ') {
                // Remove spaces back to the previous indent stop.
                let w = self.tab_width;
                let target = (col - 1) / w * w;
                self.line_start(line) + target
            } else {
                self.line_start(line) + text::prev_boundary(&text, col)
            }
        };
        self.apply(vec![(start, a, String::new())], Sel::point(start), Kind::Delete);
    }

    pub fn delete_forward(&mut self) {
        let (a, b) = (self.sel.start(), self.sel.end());
        if a != b {
            self.apply(vec![(a, b, String::new())], Sel::point(a), Kind::Other);
            return;
        }
        if a >= self.len() {
            return;
        }
        let (line, col) = self.pos_to_lc(a);
        let text = self.line(line);
        let end =
            if col >= text.chars().count() { a + 1 } else { self.line_start(line) + text::next_boundary(&text, col) };
        self.apply(vec![(a, end, String::new())], Sel::point(a), Kind::Delete);
    }

    pub fn delete_word_left(&mut self) {
        if !self.sel.is_empty() {
            return self.backspace();
        }
        let a = self.sel.head;
        let to = self.word_left_pos(a);
        self.apply(vec![(to, a, String::new())], Sel::point(to), Kind::Other);
    }

    pub fn delete_word_right(&mut self) {
        if !self.sel.is_empty() {
            return self.delete_forward();
        }
        let a = self.sel.head;
        let to = self.word_right_pos(a);
        self.apply(vec![(a, to, String::new())], Sel::point(a), Kind::Other);
    }

    pub fn delete_to_line_start(&mut self) {
        if !self.sel.is_empty() {
            return self.backspace();
        }
        let a = self.sel.head;
        let s = self.line_start(self.line_of(a));
        let to = if s == a && a > 0 { a - 1 } else { s };
        self.apply(vec![(to, a, String::new())], Sel::point(to), Kind::Other);
    }

    /// Replace the whole text, e.g. after the file changed on disk.
    /// Keeps the cursor on the same line and column when possible. Undoable.
    pub fn replace_all_text(&mut self, new_text: &str) {
        let new_text = if new_text.contains("\r\n") { new_text.replace("\r\n", "\n") } else { new_text.to_string() };
        let old = self.text();
        if old == new_text {
            return;
        }
        // Only replace the part that changed, so undo and highlighting stay cheap.
        let pre = common_prefix_chars(&old, &new_text);
        let old_chars = old.chars().count();
        let new_chars = new_text.chars().count();
        let suf = common_suffix_chars(&old, &new_text).min(old_chars - pre).min(new_chars - pre);
        let ins: String = new_text.chars().skip(pre).take(new_chars - pre - suf).collect();
        let (line, col) = self.pos_to_lc(self.sel.head);
        self.apply(vec![(pre, old_chars - suf, ins)], Sel::point(0), Kind::Other);
        self.sel = Sel::point(self.lc_to_pos(line, col));
    }

    pub fn indent_lines(&mut self) {
        let (l0, l1) = self.sel_lines();
        let unit = self.indent_unit();
        let n = unit.chars().count();
        let mut changes = Vec::new();
        for l in l0..=l1 {
            if self.line_len(l) == 0 && l0 != l1 {
                continue;
            }
            let s = self.line_start(l);
            changes.push((s, s, unit.clone()));
        }
        let added_before = |p: usize, doc: &Doc| -> usize {
            let pl = doc.line_of(p);
            (l0..=pl.min(l1)).filter(|&l| doc.line_len(l) > 0 || l0 == l1).count() * n
        };
        let anchor = self.sel.anchor + added_before(self.sel.anchor, self);
        let head = self.sel.head + added_before(self.sel.head, self);
        self.apply(changes, Sel::new(anchor, head), Kind::Other);
    }

    pub fn outdent_lines(&mut self) {
        let (l0, l1) = self.sel_lines();
        let mut changes = Vec::new();
        let mut removed: Vec<(usize, usize)> = Vec::new(); // (line, count)
        for l in l0..=l1 {
            let text = self.line(l);
            let cnt = if text.starts_with('\t') {
                1
            } else {
                text.chars().take(self.tab_width).take_while(|&c| c == ' ').count()
            };
            if cnt > 0 {
                let s = self.line_start(l);
                changes.push((s, s + cnt, String::new()));
                removed.push((l, cnt));
            }
        }
        let shift = |p: usize, doc: &Doc| -> usize {
            let (pl, pc) = doc.pos_to_lc(p);
            let mut total = 0;
            for &(l, c) in &removed {
                if l < pl {
                    total += c;
                } else if l == pl {
                    total += c.min(pc);
                }
            }
            p - total
        };
        let anchor = shift(self.sel.anchor, self);
        let head = shift(self.sel.head, self);
        self.apply(changes, Sel::new(anchor, head), Kind::Other);
    }

    /// Lines covered by the selection. A selection ending at column 0 of a
    /// line doesn't include that line.
    pub fn sel_lines(&self) -> (usize, usize) {
        let (a, b) = (self.sel.start(), self.sel.end());
        let l0 = self.line_of(a);
        let mut l1 = self.line_of(b);
        if b > a && l1 > l0 && self.pos_to_lc(b).1 == 0 {
            l1 -= 1;
        }
        (l0, l1)
    }

    pub fn toggle_comment(&mut self, prefix: &str) {
        let (l0, l1) = self.sel_lines();
        let lines: Vec<String> = (l0..=l1).map(|l| self.line(l)).collect();
        let non_blank: Vec<&String> = lines.iter().filter(|t| !t.trim().is_empty()).collect();
        if non_blank.is_empty() {
            return;
        }
        let all_commented = non_blank.iter().all(|t| t.trim_start().starts_with(prefix));
        let min_indent = non_blank.iter().map(|t| text::indent_of(t).chars().count()).min().unwrap_or(0);
        let mut changes = Vec::new();
        for (i, t) in lines.iter().enumerate() {
            if t.trim().is_empty() {
                continue;
            }
            let s = self.line_start(l0 + i);
            if all_commented {
                let ind = text::indent_of(t).chars().count();
                let rest: String = t.chars().skip(ind).collect();
                let mut n = prefix.chars().count();
                if rest[prefix.len()..].starts_with(' ') {
                    n += 1;
                }
                changes.push((s + ind, s + ind + n, String::new()));
            } else {
                changes.push((s + min_indent, s + min_indent, format!("{prefix} ")));
            }
        }
        let old_sel = self.sel;
        let (head_line, head_col) = self.pos_to_lc(old_sel.head);
        // Work out where the cursor ends up on its own line.
        let mut new_col = head_col as isize;
        for &(a, b, ref t) in &changes {
            let (cl, cc) = self.pos_to_lc(a);
            if cl == head_line && cc <= head_col {
                let removed = (b - a).min(head_col - cc) as isize;
                new_col += t.chars().count() as isize - removed;
            }
        }
        self.apply(changes, old_sel, Kind::Other);
        if old_sel.is_empty() {
            self.sel = Sel::point(self.lc_to_pos(head_line, new_col.max(0) as usize));
        } else {
            // Select the touched lines so repeated toggles keep working.
            self.sel = Sel::new(self.line_start(l0), self.line_end(l1));
        }
    }

    pub fn duplicate_lines(&mut self) {
        let (l0, l1) = self.sel_lines();
        let s = self.line_start(l0);
        let e = self.line_end(l1);
        let block = self.slice(s, e);
        let n = block.chars().count() + 1;
        let after = Sel::new(self.sel.anchor + n, self.sel.head + n);
        self.apply(vec![(e, e, format!("\n{block}"))], after, Kind::Other);
    }

    pub fn delete_lines(&mut self) {
        let (l0, l1) = self.sel_lines();
        let s = self.line_start(l0);
        let last = self.lines() - 1;
        let (a, b) = if l1 < last {
            (s, self.line_start(l1 + 1))
        } else if l0 > 0 {
            (s - 1, self.line_end(l1))
        } else {
            (s, self.line_end(l1))
        };
        let col = self.pos_to_lc(self.sel.head).1;
        self.apply(vec![(a, b, String::new())], Sel::point(a), Kind::Other);
        let line = self.line_of(a.min(self.len())).min(l0);
        let line = if l1 >= last && l0 > 0 { l0 - 1 } else { line };
        self.sel = Sel::point(self.lc_to_pos(line, col));
    }

    pub fn move_lines(&mut self, down: bool) {
        let (l0, l1) = self.sel_lines();
        let last = self.lines() - 1;
        if (down && l1 >= last) || (!down && l0 == 0) {
            return;
        }
        let (anchor_lc, head_lc) = (self.pos_to_lc(self.sel.anchor), self.pos_to_lc(self.sel.head));
        let block: Vec<String> = (l0..=l1).map(|l| self.line(l)).collect();
        let (s, e, new_text, shift): (usize, usize, String, isize) = if down {
            let other = self.line(l1 + 1);
            let s = self.line_start(l0);
            let e = self.line_end(l1 + 1);
            (s, e, format!("{other}\n{}", block.join("\n")), 1)
        } else {
            let other = self.line(l0 - 1);
            let s = self.line_start(l0 - 1);
            let e = self.line_end(l1);
            (s, e, format!("{}\n{other}", block.join("\n")), -1)
        };
        self.apply(vec![(s, e, new_text)], self.sel, Kind::Other);
        let mv = |(l, c): (usize, usize)| ((l as isize + shift) as usize, c);
        let (al, ac) = mv(anchor_lc);
        let (hl, hc) = mv(head_lc);
        self.sel = Sel::new(self.lc_to_pos(al, ac), self.lc_to_pos(hl, hc));
    }

    /// Apply several replacements as one undo step. The cursor stays on the
    /// same line and column.
    pub fn replace_each(&mut self, changes: Vec<(usize, usize, String)>) {
        let (line, col) = self.pos_to_lc(self.sel.head);
        self.apply(changes, Sel::point(0), Kind::Other);
        self.sel = Sel::point(self.lc_to_pos(line, col));
    }

    // ----- movement (horizontal; vertical lives in the editor view) -----

    pub fn set_head(&mut self, pos: usize, extend: bool) {
        let pos = pos.min(self.len());
        if extend {
            self.sel.head = pos;
        } else {
            self.sel = Sel::point(pos);
        }
    }

    pub fn left_pos(&self, pos: usize) -> usize {
        if pos == 0 {
            return 0;
        }
        let (line, col) = self.pos_to_lc(pos);
        if col == 0 {
            return pos - 1;
        }
        self.line_start(line) + text::prev_boundary(&self.line(line), col)
    }

    pub fn right_pos(&self, pos: usize) -> usize {
        if pos >= self.len() {
            return self.len();
        }
        let (line, col) = self.pos_to_lc(pos);
        let t = self.line(line);
        if col >= t.chars().count() {
            return pos + 1;
        }
        self.line_start(line) + text::next_boundary(&t, col)
    }

    pub fn word_left_pos(&self, pos: usize) -> usize {
        let (line, col) = self.pos_to_lc(pos);
        if col == 0 {
            return pos.saturating_sub(1);
        }
        let chars: Vec<char> = self.line(line).chars().collect();
        self.line_start(line) + text::word_left(&chars, col)
    }

    pub fn word_right_pos(&self, pos: usize) -> usize {
        let (line, col) = self.pos_to_lc(pos);
        let chars: Vec<char> = self.line(line).chars().collect();
        if col >= chars.len() {
            return (pos + 1).min(self.len());
        }
        self.line_start(line) + text::word_right(&chars, col)
    }

    /// Home goes to the first non-blank character, then to column 0.
    pub fn home_pos(&self, pos: usize) -> usize {
        let (line, col) = self.pos_to_lc(pos);
        let t = self.line(line);
        let ind = text::indent_of(&t).chars().count();
        let s = self.line_start(line);
        if col == ind { s } else { s + ind }
    }

    pub fn select_all(&mut self) {
        self.sel = Sel::new(0, self.len());
    }

    pub fn select_word_at(&mut self, pos: usize) {
        let (line, col) = self.pos_to_lc(pos);
        let chars: Vec<char> = self.line(line).chars().collect();
        let (s, e) = text::word_at(&chars, col);
        let base = self.line_start(line);
        self.sel = Sel::new(base + s, base + e);
    }

    pub fn select_line_at(&mut self, pos: usize) {
        let line = self.line_of(pos);
        let s = self.line_start(line);
        let e = if line + 1 < self.lines() { self.line_start(line + 1) } else { self.len() };
        self.sel = Sel::new(s, e);
    }

    /// Extend a line selection one more line down (Ctrl+L repeatedly).
    pub fn select_line(&mut self) {
        let (l0, l1) = self.sel_lines();
        let full = self.sel.start() == self.line_start(l0)
            && (self.sel.end() == self.line_start((l1 + 1).min(self.lines())) || self.sel.end() == self.len())
            && !self.sel.is_empty();
        let target = if full { (l1 + 1).min(self.lines() - 1) } else { l1 };
        let e = if target + 1 < self.lines() { self.line_start(target + 1) } else { self.len() };
        self.sel = Sel::new(self.line_start(l0), e);
    }
}

fn clamp_sel(s: Sel, len: usize) -> Sel {
    Sel::new(s.anchor.min(len), s.head.min(len))
}

fn closing_for(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        _ => None,
    }
}

fn is_closer(c: char) -> bool {
    matches!(c, ')' | ']' | '}' | '"' | '\'' | '`')
}

fn common_prefix_chars(a: &str, b: &str) -> usize {
    a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count()
}

fn common_suffix_chars(a: &str, b: &str) -> usize {
    a.chars().rev().zip(b.chars().rev()).take_while(|(x, y)| x == y).count()
}

/// Look at leading whitespace to decide whether a file is indented with tabs.
fn detect_tabs(text: &str) -> Option<bool> {
    let (mut tabs, mut spaces) = (0, 0);
    for line in text.lines().take(500) {
        if line.starts_with('\t') {
            tabs += 1;
        } else if line.starts_with("  ") {
            spaces += 1;
        }
    }
    if tabs == 0 && spaces == 0 { None } else { Some(tabs > spaces) }
}

/// Line comment marker for a file, if the language has one.
pub fn comment_prefix(path: Option<&Path>) -> &'static str {
    let ext = path.and_then(|p| p.extension()).and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let name = path.and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or("");
    match ext.as_str() {
        "py" | "pyi" | "rb" | "sh" | "bash" | "zsh" | "fish" | "toml" | "yaml" | "yml" | "pl" | "r" | "conf"
        | "ini" | "cfg" | "nix" | "ex" | "exs" | "jl" | "tf" | "cmake" | "ps1" | "dockerfile" | "mk" => "#",
        "sql" | "lua" | "hs" | "elm" | "ada" => "--",
        "lisp" | "clj" | "cljs" | "el" | "scm" | "asm" => ";",
        "vim" => "\"",
        "erl" | "hrl" | "tex" => "%",
        _ => match name {
            "Dockerfile" | "Makefile" | "makefile" | "Gemfile" | "Rakefile" | ".gitignore" | ".env" => "#",
            _ => "//",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(s: &str) -> Doc {
        Doc::new(s, None, 4, false)
    }

    #[test]
    fn insert_and_undo_redo() {
        let mut d = doc("hello");
        d.sel = Sel::point(5);
        d.insert(" world");
        assert_eq!(d.text(), "hello world");
        assert!(d.is_dirty());
        d.undo();
        assert_eq!(d.text(), "hello");
        assert!(!d.is_dirty());
        d.redo();
        assert_eq!(d.text(), "hello world");
    }

    #[test]
    fn typing_coalesces_into_one_undo() {
        let mut d = doc("");
        for c in "abc".chars() {
            d.type_char(c, true);
        }
        assert_eq!(d.text(), "abc");
        d.undo();
        assert_eq!(d.text(), "");
    }

    #[test]
    fn dirty_tracking_across_save() {
        let mut d = doc("x");
        d.sel = Sel::point(1);
        d.type_char('y', false);
        d.mark_saved();
        assert!(!d.is_dirty());
        d.type_char('z', false);
        assert!(d.is_dirty());
        d.undo();
        assert!(!d.is_dirty(), "undo back to saved state is clean");
        d.undo();
        assert!(d.is_dirty());
    }

    #[test]
    fn auto_pairs() {
        let mut d = doc("");
        d.type_char('(', true);
        assert_eq!(d.text(), "()");
        assert_eq!(d.sel.head, 1);
        d.type_char(')', true);
        assert_eq!(d.text(), "()");
        assert_eq!(d.sel.head, 2);
        let mut d = doc("don");
        d.sel = Sel::point(3);
        d.type_char('\'', true);
        assert_eq!(d.text(), "don'");
        let mut d = doc("");
        d.type_char('[', true);
        d.backspace();
        assert_eq!(d.text(), "");
    }

    #[test]
    fn wrap_selection_in_quotes() {
        let mut d = doc("word");
        d.select_all();
        d.type_char('"', true);
        assert_eq!(d.text(), "\"word\"");
        assert_eq!(d.selected_text(), "word");
    }

    #[test]
    fn newline_keeps_indent_and_splits_braces() {
        let mut d = doc("    foo");
        d.sel = Sel::point(7);
        d.newline();
        assert_eq!(d.text(), "    foo\n    ");
        let mut d = doc("fn x() {}");
        d.sel = Sel::point(8);
        d.newline();
        assert_eq!(d.text(), "fn x() {\n    \n}");
        assert_eq!(d.pos_to_lc(d.sel.head), (1, 4));
    }

    #[test]
    fn backspace_removes_indent_stop() {
        let mut d = doc("        x");
        d.sel = Sel::point(8);
        d.backspace();
        assert_eq!(d.text(), "    x");
    }

    #[test]
    fn indent_and_outdent() {
        let mut d = doc("a\nb\nc");
        d.sel = Sel::new(0, 3);
        d.indent_lines();
        assert_eq!(d.text(), "    a\n    b\nc");
        d.outdent_lines();
        assert_eq!(d.text(), "a\nb\nc");
    }

    #[test]
    fn comments_toggle() {
        let mut d = doc("  a\n  b");
        d.select_all();
        d.toggle_comment("//");
        assert_eq!(d.text(), "  // a\n  // b");
        d.select_all();
        d.toggle_comment("//");
        assert_eq!(d.text(), "  a\n  b");
    }

    #[test]
    fn line_ops() {
        let mut d = doc("one\ntwo\nthree");
        d.sel = Sel::point(5);
        d.duplicate_lines();
        assert_eq!(d.text(), "one\ntwo\ntwo\nthree");
        d.delete_lines();
        assert_eq!(d.text(), "one\ntwo\nthree");
        d.sel = Sel::point(5);
        d.move_lines(true);
        assert_eq!(d.text(), "one\nthree\ntwo");
        assert_eq!(d.line_of(d.sel.head), 2);
        d.move_lines(false);
        assert_eq!(d.text(), "one\ntwo\nthree");
    }

    #[test]
    fn delete_last_line() {
        let mut d = doc("one\ntwo");
        d.sel = Sel::point(5);
        d.delete_lines();
        assert_eq!(d.text(), "one");
    }

    #[test]
    fn crlf_round_trip() {
        let d = doc("a\r\nb\r\n");
        assert_eq!(d.text(), "a\nb\n");
        assert_eq!(d.disk_text(), "a\r\nb\r\n");
    }

    #[test]
    fn reload_keeps_cursor_and_is_undoable() {
        let mut d = doc("line one\nline two\n");
        d.sel = Sel::point(d.lc_to_pos(1, 3));
        d.replace_all_text("line one\nNEW\nline two\n");
        assert_eq!(d.text(), "line one\nNEW\nline two\n");
        assert_eq!(d.pos_to_lc(d.sel.head), (1, 3));
        d.undo();
        assert_eq!(d.text(), "line one\nline two\n");
    }

    #[test]
    fn word_movement_and_deletion() {
        let mut d = doc("let foo_bar = 1;");
        d.sel = Sel::point(d.len());
        d.delete_word_left();
        assert_eq!(d.text(), "let foo_bar = 1");
        assert_eq!(d.word_left_pos(11), 4);
        assert_eq!(d.word_right_pos(4), 11);
    }

    #[test]
    fn select_line_grows() {
        let mut d = doc("a\nb\nc");
        d.select_line();
        assert_eq!(d.selected_text(), "a\n");
        d.select_line();
        assert_eq!(d.selected_text(), "a\nb\n");
    }

    #[test]
    fn detects_tabs() {
        let d = Doc::new("\tfoo\n\tbar", None, 4, false);
        assert!(d.use_tabs);
        assert_eq!(d.indent_unit(), "\t");
    }
}
