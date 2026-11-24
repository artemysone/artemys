//! Text search (in one file and across the project) and the file index
//! used by quick open.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use ignore::WalkBuilder;
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use regex::{Regex, RegexBuilder};

use crate::app::Msg;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub text: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

impl Query {
    pub fn build(&self) -> Result<Regex, String> {
        if self.text.is_empty() {
            return Err("empty".into());
        }
        let mut pat = if self.regex { self.text.clone() } else { regex::escape(&self.text) };
        if self.whole_word {
            pat = format!(r"\b(?:{pat})\b");
        }
        RegexBuilder::new(&pat)
            .case_insensitive(!self.case_sensitive)
            .multi_line(true)
            .size_limit(1 << 22)
            .build()
            .map_err(|e| {
                let msg = e.to_string();
                msg.lines().last().unwrap_or("invalid pattern").trim().to_string()
            })
    }
}

#[derive(Clone, Debug)]
pub struct LineMatch {
    pub line: usize,
    /// The line's text, trimmed of leading whitespace and shortened.
    pub preview: String,
    /// Byte range of the match within `preview`.
    pub hl: (usize, usize),
    /// Char columns of the match within the original line.
    pub col_start: usize,
    pub col_end: usize,
}

#[derive(Clone, Debug)]
pub struct FileMatches {
    pub path: PathBuf,
    pub matches: Vec<LineMatch>,
}

pub enum SearchEvent {
    Batch(Vec<FileMatches>),
    Done { truncated: bool },
}

const MAX_MATCHES: usize = 5000;
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

fn walker(root: &Path, hidden: bool) -> ignore::Walk {
    WalkBuilder::new(root)
        .hidden(!hidden)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .parents(true)
        .require_git(false)
        .filter_entry(|e| {
            let n = e.file_name();
            n != ".git" && n != "node_modules" && n != ".jj"
        })
        .build()
}

/// Search every text file under `root`, sending results in batches.
pub fn spawn_project_search(root: PathBuf, re: Regex, id: u64, cancel: Arc<AtomicBool>, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let mut batch = Vec::new();
        let mut total = 0;
        let mut truncated = false;
        for entry in walker(&root, true).flatten() {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            if !entry.file_type().is_some_and(|t| t.is_file()) {
                continue;
            }
            let path = entry.path();
            if entry.metadata().map(|m| m.len() > MAX_FILE_BYTES).unwrap_or(true) {
                continue;
            }
            let Ok(bytes) = std::fs::read(path) else { continue };
            if bytes.iter().take(8000).any(|&b| b == 0) {
                continue;
            }
            let text = String::from_utf8_lossy(&bytes);
            let matches = search_text(&text, &re, MAX_MATCHES - total);
            if !matches.is_empty() {
                total += matches.len();
                batch.push(FileMatches { path: path.to_path_buf(), matches });
                if batch.len() >= 20 {
                    let _ = tx.send(Msg::Search(id, SearchEvent::Batch(std::mem::take(&mut batch))));
                }
            }
            if total >= MAX_MATCHES {
                truncated = true;
                break;
            }
        }
        if !batch.is_empty() {
            let _ = tx.send(Msg::Search(id, SearchEvent::Batch(batch)));
        }
        let _ = tx.send(Msg::Search(id, SearchEvent::Done { truncated }));
    });
}

pub fn search_text(text: &str, re: &Regex, limit: usize) -> Vec<LineMatch> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if out.len() >= limit {
            break;
        }
        if line.len() > 10_000 {
            continue;
        }
        for m in re.find_iter(line) {
            if m.start() == m.end() {
                continue;
            }
            out.push(make_preview(i, line, m.start(), m.end()));
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

fn make_preview(line_no: usize, line: &str, bs: usize, be: usize) -> LineMatch {
    let col_start = line[..bs].chars().count();
    let col_end = col_start + line[bs..be].chars().count();
    let lead = line.len() - line.trim_start().len();
    // Keep some context before the match but not a whole long line.
    let mut start = lead.min(bs);
    if bs - start > 40 {
        start = bs - 30;
        while !line.is_char_boundary(start) {
            start -= 1;
        }
    }
    let mut end = (be + 120).min(line.len());
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    let preview = line[start..end].to_string();
    LineMatch { line: line_no, preview, hl: (bs - start, be - start), col_start, col_end }
}

/// List the files under `root` for quick open, as paths relative to it.
pub fn spawn_index(root: PathBuf, hidden: bool, tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let mut files = Vec::new();
        for entry in walker(&root, hidden).flatten() {
            if entry.file_type().is_some_and(|t| t.is_file())
                && let Ok(rel) = entry.path().strip_prefix(&root)
            {
                files.push(rel.to_string_lossy().to_string());
                if files.len() >= 200_000 {
                    break;
                }
            }
        }
        let _ = tx.send(Msg::Index(root, files));
    });
}

/// Fuzzy-match `query` against `items`, best first, with matched char indices.
pub fn fuzzy(query: &str, items: &[String], paths: bool, limit: usize) -> Vec<(usize, Vec<u32>)> {
    let cfg = if paths {
        Config::DEFAULT.match_paths()
    } else {
        // Command names: what people type first is usually how the name starts.
        let mut c = Config::DEFAULT;
        c.prefer_prefix = true;
        c
    };
    let mut matcher = Matcher::new(cfg);
    let pat = Pattern::new(query, CaseMatching::Smart, Normalization::Smart, AtomKind::Fuzzy);
    let mut buf = Vec::new();
    let mut scored: Vec<(u32, usize)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, s)| pat.score(Utf32Str::new(s, &mut buf), &mut matcher).map(|sc| (sc, i)))
        .collect();
    // Higher score first; shorter strings win ties.
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| items[a.1].len().cmp(&items[b.1].len())));
    scored.truncate(limit);
    scored
        .into_iter()
        .map(|(_, i)| {
            let mut idx = Vec::new();
            pat.indices(Utf32Str::new(&items[i], &mut buf), &mut matcher, &mut idx);
            idx.sort_unstable();
            idx.dedup();
            (i, idx)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_query_escapes_regex() {
        let q = Query { text: "a.b".into(), ..Default::default() };
        let re = q.build().unwrap();
        assert!(re.is_match("xa.b"));
        assert!(!re.is_match("axb"));
    }

    #[test]
    fn whole_word_and_case() {
        let q = Query { text: "foo".into(), whole_word: true, ..Default::default() };
        let re = q.build().unwrap();
        assert!(re.is_match("a FOO b"));
        assert!(!re.is_match("foobar"));
        let q = Query { text: "Foo".into(), case_sensitive: true, ..Default::default() };
        assert!(!q.build().unwrap().is_match("foo"));
    }

    #[test]
    fn bad_regex_reports_error() {
        let q = Query { text: "(".into(), regex: true, ..Default::default() };
        assert!(q.build().is_err());
    }

    #[test]
    fn finds_lines_with_columns() {
        let re = Query { text: "needle".into(), ..Default::default() }.build().unwrap();
        let m = search_text("hay\n  a needle here\n", &re, 10);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].line, 1);
        assert_eq!((m[0].col_start, m[0].col_end), (4, 10));
        assert_eq!(&m[0].preview[m[0].hl.0..m[0].hl.1], "needle");
    }

    #[test]
    fn fuzzy_ranks_paths() {
        let items: Vec<String> =
            ["src/main.rs", "src/app.rs", "README.md", "docs/main_notes.md"].iter().map(|s| s.to_string()).collect();
        let r = fuzzy("main", &items, true, 10);
        assert_eq!(items[r[0].0], "src/main.rs");
        assert!(r.iter().all(|(i, _)| items[*i].contains("main")));
        assert_eq!(fuzzy("srcapp", &items, true, 10)[0].0, 1);
    }

    #[test]
    fn commands_prefer_names_that_start_with_the_query() {
        let items: Vec<String> =
            ["Stop Following Rex Pane", "Follow a Rex Pane…"].iter().map(|s| s.to_string()).collect();
        assert_eq!(fuzzy("follow", &items, false, 10)[0].0, 1);
    }
}
