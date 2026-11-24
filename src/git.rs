//! Git status for the file tree and changed-line markers for the gutter.
//! Shells out to the `git` command so there's no libgit2 to build.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileStatus {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Ignored,
    Conflict,
}

impl FileStatus {
    pub fn letter(self) -> &'static str {
        match self {
            FileStatus::Modified => "M",
            FileStatus::Added => "A",
            FileStatus::Deleted => "D",
            FileStatus::Renamed => "R",
            FileStatus::Untracked => "U",
            FileStatus::Ignored => "",
            FileStatus::Conflict => "!",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GitInfo {
    pub repo_root: PathBuf,
    pub branch: String,
    pub head: String,
    files: HashMap<PathBuf, FileStatus>,
    /// Untracked or ignored directories, reported as a whole by git.
    dirs: Vec<(PathBuf, FileStatus)>,
    /// Directories that contain changed files.
    changed_dirs: HashSet<PathBuf>,
}

fn git(dir: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let out =
        Command::new("git").arg("-C").arg(dir).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    out.status.success().then_some(out.stdout)
}

fn git_str(dir: &Path, args: &[&str]) -> Option<String> {
    git(dir, args).map(|b| String::from_utf8_lossy(&b).trim().to_string())
}

/// Read status for the repository containing `dir`. Returns None outside a repo.
pub fn load(dir: &Path) -> Option<GitInfo> {
    let root = PathBuf::from(git_str(dir, &["rev-parse", "--show-toplevel"])?);
    let root = root.canonicalize().unwrap_or(root);
    let branch = git_str(&root, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default();
    let head = git_str(&root, &["rev-parse", "HEAD"]).unwrap_or_default();
    let raw = git(&root, &["status", "--porcelain=v1", "-z", "--ignored=matching"]).unwrap_or_default();
    let mut info = parse_status(&root, &raw);
    info.branch = if branch == "HEAD" { head.chars().take(7).collect() } else { branch };
    info.head = head;
    Some(info)
}

pub fn parse_status(root: &Path, raw: &[u8]) -> GitInfo {
    let mut info = GitInfo { repo_root: root.to_path_buf(), ..Default::default() };
    let mut parts = raw.split(|&b| b == 0).peekable();
    while let Some(entry) = parts.next() {
        if entry.len() < 4 {
            continue;
        }
        let (x, y) = (entry[0] as char, entry[1] as char);
        let rel = String::from_utf8_lossy(&entry[3..]).to_string();
        if x == 'R' || x == 'C' {
            parts.next(); // the old path
        }
        let status = match (x, y) {
            ('?', '?') => FileStatus::Untracked,
            ('!', '!') => FileStatus::Ignored,
            ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D') => FileStatus::Conflict,
            ('A', _) => FileStatus::Added,
            ('R', _) => FileStatus::Renamed,
            ('D', _) | (_, 'D') => FileStatus::Deleted,
            _ => FileStatus::Modified,
        };
        let is_dir = rel.ends_with('/');
        let path = root.join(rel.trim_end_matches('/'));
        if status != FileStatus::Ignored {
            let mut p = path.parent();
            while let Some(d) = p {
                if !d.starts_with(root) {
                    break;
                }
                info.changed_dirs.insert(d.to_path_buf());
                p = d.parent();
            }
        }
        if is_dir {
            info.dirs.push((path, status));
        } else {
            info.files.insert(path, status);
        }
    }
    info
}

impl GitInfo {
    pub fn status(&self, path: &Path) -> Option<FileStatus> {
        if let Some(s) = self.files.get(path) {
            return Some(*s);
        }
        self.dirs.iter().find(|(d, _)| path.starts_with(d)).map(|(_, s)| *s)
    }

    pub fn dir_has_changes(&self, path: &Path) -> bool {
        self.changed_dirs.contains(path)
    }

    pub fn is_tracked_candidate(&self, path: &Path) -> bool {
        path.starts_with(&self.repo_root)
            && !matches!(self.status(path), Some(FileStatus::Untracked | FileStatus::Ignored | FileStatus::Added))
    }
}

/// The file's contents at HEAD, or None if it isn't committed.
pub fn head_text(repo_root: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(repo_root).ok()?;
    let spec = format!("HEAD:{}", rel.to_string_lossy());
    let bytes = git(repo_root, &["show", &spec])?;
    let s = String::from_utf8(bytes).ok()?;
    Some(if s.contains("\r\n") { s.replace("\r\n", "\n") } else { s })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mark {
    #[default]
    None,
    Added,
    Modified,
    /// Lines were removed just below this line.
    DeletedBelow,
}

/// Per-line change markers for `current` compared with `base`.
pub fn line_marks(base: &str, current: &str) -> Vec<Mark> {
    use similar::{Algorithm, DiffTag, TextDiff};
    let diff =
        TextDiff::configure().algorithm(Algorithm::Myers).timeout(Duration::from_millis(60)).diff_lines(base, current);
    let n = current.split('\n').count();
    let mut marks = vec![Mark::None; n];
    for op in diff.ops() {
        let (tag, _old, new) = op.as_tag_tuple();
        match tag {
            DiffTag::Equal => {}
            DiffTag::Insert => {
                for m in marks.iter_mut().take(new.end).skip(new.start) {
                    *m = Mark::Added;
                }
            }
            DiffTag::Replace => {
                for m in marks.iter_mut().take(new.end).skip(new.start) {
                    *m = Mark::Modified;
                }
            }
            DiffTag::Delete => {
                let at = new.start.saturating_sub(1).min(n.saturating_sub(1));
                if marks[at] == Mark::None {
                    marks[at] = Mark::DeletedBelow;
                }
            }
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_porcelain() {
        let raw = b" M src/a.rs\0?? notes/\0!! target/\0R  new.rs\0old.rs\0A  b.rs\0";
        let root = Path::new("/r");
        let g = parse_status(root, raw);
        assert_eq!(g.status(Path::new("/r/src/a.rs")), Some(FileStatus::Modified));
        assert_eq!(g.status(Path::new("/r/notes/x.md")), Some(FileStatus::Untracked));
        assert_eq!(g.status(Path::new("/r/target/debug/x")), Some(FileStatus::Ignored));
        assert_eq!(g.status(Path::new("/r/new.rs")), Some(FileStatus::Renamed));
        assert_eq!(g.status(Path::new("/r/b.rs")), Some(FileStatus::Added));
        assert!(g.dir_has_changes(Path::new("/r/src")));
        assert!(g.dir_has_changes(Path::new("/r")));
        assert!(!g.dir_has_changes(Path::new("/r/target")));
    }

    #[test]
    fn marks_changes() {
        let base = "a\nb\nc\nd\n";
        let cur = "a\nB\nc\nnew\nd\n";
        let m = line_marks(base, cur);
        assert_eq!(m[0], Mark::None);
        assert_eq!(m[1], Mark::Modified);
        assert_eq!(m[3], Mark::Added);
        let m = line_marks("a\nb\nc\n", "a\nc\n");
        assert_eq!(m[0], Mark::DeletedBelow);
    }
}
