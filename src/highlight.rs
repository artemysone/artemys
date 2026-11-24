//! Syntax highlighting with syntect, cached so that typing only re-parses
//! from the edited line down to the bottom of the screen.

use std::path::Path;
use std::sync::OnceLock;

use ratatui::style::Color;
use ropey::Rope;
use syntect::highlighting::{FontStyle, HighlightIterator, HighlightState, Highlighter as SynHighlighter};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};

use crate::theme::{Theme, to_color};

static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

/// Load the syntax definitions. Takes a moment, so `main` calls this on a
/// background thread at startup.
pub fn load() -> &'static SyntaxSet {
    SYNTAXES.get_or_init(two_face::syntax::extra_newlines)
}

pub fn loaded() -> Option<&'static SyntaxSet> {
    SYNTAXES.get()
}

pub fn detect(path: &Path, first_line: &str) -> Option<&'static SyntaxReference> {
    let ss = loaded()?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let by_name = match name {
        "Dockerfile" | "Containerfile" => ss.find_syntax_by_name("Dockerfile"),
        "Makefile" | "makefile" | "GNUmakefile" => ss.find_syntax_by_name("Makefile"),
        "Cargo.lock" => ss.find_syntax_by_extension("toml"),
        ".bashrc" | ".zshrc" | ".profile" | ".bash_profile" | ".zprofile" | ".env" => ss.find_syntax_by_extension("sh"),
        _ => None,
    };
    by_name
        .or_else(|| ss.find_syntax_by_extension(name))
        .or_else(|| match ext {
            "mjs" | "cjs" => ss.find_syntax_by_extension("js"),
            "mts" | "cts" => ss.find_syntax_by_extension("ts"),
            "jsonc" | "json5" => ss.find_syntax_by_extension("json"),
            "mdx" => ss.find_syntax_by_extension("md"),
            _ => ss.find_syntax_by_extension(ext),
        })
        .or_else(|| ss.find_syntax_by_first_line(first_line))
        .filter(|s| s.name != "Plain Text")
}

#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub fg: Color,
    pub bold: bool,
    pub italic: bool,
}

type State = (ParseState, HighlightState);

const STEP: usize = 128;
const MAX_LINE_BYTES: usize = 4000;

pub struct Highlighter {
    pub syntax: &'static SyntaxReference,
    /// State at the start of line `i * STEP`.
    checkpoints: Vec<State>,
    win_start: usize,
    win_base: Option<State>,
    /// Spans for line `win_start + i`, plus the state after that line.
    win: Vec<(Vec<Span>, State)>,
}

impl Highlighter {
    pub fn new(syntax: &'static SyntaxReference) -> Self {
        Highlighter { syntax, checkpoints: Vec::new(), win_start: 0, win_base: None, win: Vec::new() }
    }

    pub fn reset(&mut self) {
        self.checkpoints.clear();
        self.win.clear();
        self.win_base = None;
        self.win_start = 0;
    }

    pub fn invalidate_from(&mut self, line: usize) {
        self.checkpoints.truncate(line / STEP + 1);
        if line <= self.win_start {
            self.win.clear();
            self.win_base = None;
        } else {
            self.win.truncate(line - self.win_start);
        }
    }

    pub fn spans(&self, line: usize) -> Option<&[Span]> {
        if line < self.win_start {
            return None;
        }
        self.win.get(line - self.win_start).map(|(s, _)| s.as_slice())
    }

    /// Make sure spans exist for lines `first..=last`.
    pub fn prepare(&mut self, rope: &Rope, first: usize, last: usize, theme: &Theme) {
        let Some(ss) = loaded() else { return };
        let total = rope.len_lines();
        if total == 0 {
            return;
        }
        let last = last.min(total - 1);
        let first = first.min(last);
        let hl = SynHighlighter::new(&theme.syntax);
        if self.checkpoints.is_empty() {
            self.checkpoints.push((ParseState::new(self.syntax), HighlightState::new(&hl, ScopeStack::new())));
        }
        let win_end = self.win_start + self.win.len();
        let usable =
            self.win_base.is_some() && self.win_start <= first && first <= win_end && first - self.win_start < 1500;
        if !usable {
            // Restart the window at the checkpoint at or before `first`.
            let k = first / STEP;
            self.extend_checkpoints(rope, ss, &hl, k);
            let k = k.min(self.checkpoints.len() - 1);
            self.win_start = k * STEP;
            self.win_base = Some(self.checkpoints[k].clone());
            self.win.clear();
        }
        let mut line = self.win_start + self.win.len();
        let mut state = match self.win.last() {
            Some((_, s)) => s.clone(),
            None => self.win_base.clone().expect("window base"),
        };
        while line <= last {
            let text = line_text(rope, line);
            let spans = highlight_line(&mut state, &text, ss, &hl);
            self.win.push((spans, state.clone()));
            line += 1;
            if line.is_multiple_of(STEP) && line / STEP == self.checkpoints.len() {
                self.checkpoints.push(state.clone());
            }
        }
    }

    /// Parse forward without keeping spans until checkpoint `k` exists.
    fn extend_checkpoints(&mut self, rope: &Rope, ss: &SyntaxSet, hl: &SynHighlighter, k: usize) {
        let total = rope.len_lines();
        while self.checkpoints.len() <= k {
            let idx = self.checkpoints.len() - 1;
            let mut state = self.checkpoints[idx].clone();
            let start = idx * STEP;
            let end = (start + STEP).min(total);
            if start >= total {
                break;
            }
            for l in start..end {
                let text = line_text(rope, l);
                highlight_line(&mut state, &text, ss, hl);
            }
            if end < start + STEP {
                break;
            }
            self.checkpoints.push(state);
        }
    }
}

fn line_text(rope: &Rope, line: usize) -> String {
    let mut s = rope.line(line).to_string();
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s
}

fn highlight_line(state: &mut State, text: &str, ss: &SyntaxSet, hl: &SynHighlighter) -> Vec<Span> {
    if text.len() > MAX_LINE_BYTES {
        return Vec::new();
    }
    let (ps, hs) = state;
    let ops = match ps.parse_line(text, ss) {
        Ok(ops) => ops,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    let mut pos = 0;
    for (style, piece) in HighlightIterator::new(hs, &ops, text, hl) {
        let end = pos + piece.len();
        out.push(Span {
            start: pos,
            end,
            fg: to_color(style.foreground),
            bold: style.font_style.contains(FontStyle::BOLD),
            italic: style.font_style.contains(FontStyle::ITALIC),
        });
        pos = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_rust_and_follows_edits() {
        load();
        let syn = detect(Path::new("x.rs"), "").expect("rust syntax");
        let theme = Theme::dark();
        let rope = Rope::from_str("fn main() {\n    let s = \"hi\";\n}\n");
        let mut h = Highlighter::new(syn);
        h.prepare(&rope, 0, 2, &theme);
        let spans = h.spans(0).unwrap();
        assert!(spans.len() > 1, "fn keyword should get its own span");
        let kw = spans[0];
        assert_eq!((kw.start, kw.end), (0, 2));
        h.invalidate_from(1);
        assert!(h.spans(1).is_none());
        h.prepare(&rope, 0, 2, &theme);
        assert!(h.spans(1).is_some());
    }

    #[test]
    fn detects_common_languages() {
        load();
        for (f, want) in
            [("a.ts", "TypeScript"), ("a.py", "Python"), ("a.md", "Markdown"), ("Cargo.toml", "TOML"), ("a.go", "Go")]
        {
            let s = detect(Path::new(f), "").unwrap_or_else(|| panic!("no syntax for {f}"));
            assert!(s.name.contains(want), "{f} -> {}", s.name);
        }
    }

    #[test]
    fn deep_lines_use_checkpoints() {
        load();
        let syn = detect(Path::new("x.py"), "").unwrap();
        let theme = Theme::dark();
        let text: String = (0..1000).map(|i| format!("x_{i} = {i}\n")).collect();
        let rope = Rope::from_str(&text);
        let mut h = Highlighter::new(syn);
        h.prepare(&rope, 900, 920, &theme);
        assert!(h.spans(910).is_some());
        assert!(h.spans(10).is_none());
    }
}
