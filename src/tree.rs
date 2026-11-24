//! The file tree in the sidebar.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    pub is_dir: bool,
    pub expanded: bool,
}

pub struct Tree {
    pub root: PathBuf,
    pub rows: Vec<Row>,
    pub selected: usize,
    pub scroll: usize,
    pub show_hidden: bool,
    expanded: HashSet<PathBuf>,
    children: HashMap<PathBuf, Vec<Entry>>,
}

const ALWAYS_HIDDEN: &[&str] = &[".git", ".DS_Store", ".jj"];

impl Tree {
    pub fn new(root: PathBuf, show_hidden: bool) -> Self {
        let mut t = Tree {
            root: root.clone(),
            rows: Vec::new(),
            selected: 0,
            scroll: 0,
            show_hidden,
            expanded: HashSet::new(),
            children: HashMap::new(),
        };
        t.expanded.insert(root);
        t.refresh();
        t
    }

    fn read_dir(&self, dir: &Path) -> Vec<Entry> {
        let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
        let mut out: Vec<Entry> = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                if ALWAYS_HIDDEN.contains(&name.as_str()) {
                    return None;
                }
                if !self.show_hidden && name.starts_with('.') {
                    return None;
                }
                let path = e.path();
                // Follow symlinks so linked folders still open.
                let is_dir = fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false);
                Some(Entry { path, name, is_dir })
            })
            .collect();
        out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| natural_lower(&a.name).cmp(&natural_lower(&b.name))));
        out
    }

    /// Re-read every expanded folder from disk and rebuild the visible rows.
    pub fn refresh(&mut self) {
        let selected_path = self.rows.get(self.selected).map(|r| r.path.clone());
        self.children.clear();
        self.expanded.retain(|p| p.is_dir());
        self.expanded.insert(self.root.clone());
        let dirs: Vec<PathBuf> = self.expanded.iter().cloned().collect();
        for d in dirs {
            let kids = self.read_dir(&d);
            self.children.insert(d, kids);
        }
        self.rebuild();
        if let Some(p) = selected_path
            && let Some(i) = self.rows.iter().position(|r| r.path == p)
        {
            self.selected = i;
        }
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }

    fn rebuild(&mut self) {
        let mut rows = Vec::new();
        self.push_rows(&self.root.clone(), 0, &mut rows);
        self.rows = rows;
    }

    fn push_rows(&self, dir: &Path, depth: usize, rows: &mut Vec<Row>) {
        let Some(kids) = self.children.get(dir) else { return };
        for e in kids {
            let expanded = e.is_dir && self.expanded.contains(&e.path);
            rows.push(Row { path: e.path.clone(), name: e.name.clone(), depth, is_dir: e.is_dir, expanded });
            if expanded {
                self.push_rows(&e.path, depth + 1, rows);
            }
        }
    }

    pub fn is_expanded(&self, p: &Path) -> bool {
        self.expanded.contains(p)
    }

    pub fn expand(&mut self, p: &Path) {
        if !self.expanded.contains(p) {
            self.expanded.insert(p.to_path_buf());
            let kids = self.read_dir(p);
            self.children.insert(p.to_path_buf(), kids);
            self.rebuild();
        }
    }

    pub fn collapse(&mut self, p: &Path) {
        if p != self.root && self.expanded.remove(p) {
            self.rebuild();
        }
    }

    pub fn toggle(&mut self, p: &Path) {
        if self.expanded.contains(p) { self.collapse(p) } else { self.expand(p) }
    }

    pub fn collapse_all(&mut self) {
        self.expanded.clear();
        self.expanded.insert(self.root.clone());
        self.rebuild();
        self.selected = 0;
        self.scroll = 0;
    }

    /// Expand the folders above `path` and select it.
    pub fn reveal(&mut self, path: &Path) {
        if !path.starts_with(&self.root) {
            return;
        }
        let mut chain = Vec::new();
        let mut p = path.parent();
        while let Some(d) = p {
            if d == self.root || !d.starts_with(&self.root) {
                break;
            }
            chain.push(d.to_path_buf());
            p = d.parent();
        }
        for d in chain.into_iter().rev() {
            if !self.expanded.contains(&d) {
                self.expanded.insert(d.clone());
                let kids = self.read_dir(&d);
                self.children.insert(d, kids);
            }
        }
        self.rebuild();
        if let Some(i) = self.rows.iter().position(|r| r.path == path) {
            self.selected = i;
        }
    }

    pub fn ensure_visible(&mut self, height: usize) {
        if height == 0 {
            return;
        }
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if self.selected >= self.scroll + height {
            self.scroll = self.selected + 1 - height;
        }
        let max = self.rows.len().saturating_sub(height);
        self.scroll = self.scroll.min(max);
    }

    /// The folder new files should go in, based on the selected row.
    pub fn target_dir(&self) -> PathBuf {
        match self.rows.get(self.selected) {
            Some(r) if r.is_dir => r.path.clone(),
            Some(r) => r.path.parent().map(Path::to_path_buf).unwrap_or_else(|| self.root.clone()),
            None => self.root.clone(),
        }
    }

    /// Parent row index of the selected row, used by the Left key.
    pub fn parent_index(&self, i: usize) -> Option<usize> {
        let row = self.rows.get(i)?;
        let parent = row.path.parent()?;
        self.rows.iter().position(|r| r.path == parent)
    }
}

/// Sort key that orders "file2" before "file10".
fn natural_lower(s: &str) -> Vec<(u8, u64, String)> {
    let mut out = Vec::new();
    let mut num = String::new();
    let mut txt = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            if !txt.is_empty() {
                out.push((1, 0, std::mem::take(&mut txt)));
            }
            num.push(ch);
        } else {
            if !num.is_empty() {
                out.push((0, num.parse().unwrap_or(u64::MAX), String::new()));
                num.clear();
            }
            txt.extend(ch.to_lowercase());
        }
    }
    if !num.is_empty() {
        out.push((0, num.parse().unwrap_or(u64::MAX), String::new()));
    }
    if !txt.is_empty() {
        out.push((1, 0, txt));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_dirs_first_and_expands() {
        let dir = std::env::temp_dir().join(format!("artemys-tree-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("b.txt"), "").unwrap();
        fs::write(dir.join("a.txt"), "").unwrap();
        fs::write(dir.join("src/main.rs"), "").unwrap();
        fs::write(dir.join(".hidden"), "").unwrap();
        let mut t = Tree::new(dir.clone(), false);
        let names: Vec<_> = t.rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["src", "a.txt", "b.txt"]);
        t.expand(&dir.join("src"));
        assert_eq!(t.rows[1].name, "main.rs");
        assert_eq!(t.rows[1].depth, 1);
        t.collapse_all();
        t.reveal(&dir.join("src/main.rs"));
        assert_eq!(t.rows[t.selected].name, "main.rs");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn natural_order() {
        let mut v = vec!["file10", "file2", "File1"];
        v.sort_by_key(|s| natural_lower(s));
        assert_eq!(v, ["File1", "file2", "file10"]);
    }
}
