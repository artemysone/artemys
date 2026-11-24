//! File operations used by the sidebar: create, rename, move to trash.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Check a user-typed name and resolve it inside `dir`. Allows "sub/dir/file.txt".
pub fn resolve_name(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Type a name first.".into());
    }
    if name.contains('\0') {
        return Err("That name has an invalid character.".into());
    }
    let p = Path::new(name);
    let full = if p.is_absolute() { p.to_path_buf() } else { dir.join(p) };
    if full.components().any(|c| matches!(c, std::path::Component::ParentDir)) && !p.is_absolute() {
        // Allow "../x" but normalize it so the result is predictable.
        return Ok(normalize(&full));
    }
    Ok(full)
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

pub fn create_file(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Err(format!("{} already exists.", display_name(path)));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(friendly)?;
    }
    fs::write(path, "").map_err(friendly)
}

pub fn create_dir(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Err(format!("{} already exists.", display_name(path)));
    }
    fs::create_dir_all(path).map_err(friendly)
}

pub fn rename(from: &Path, to: &Path) -> Result<(), String> {
    if from == to {
        return Ok(());
    }
    if to.exists() && !same_file_case_change(from, to) {
        return Err(format!("{} already exists.", display_name(to)));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(friendly)?;
    }
    fs::rename(from, to).map_err(friendly)
}

fn same_file_case_change(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Move a file or folder to the system trash so it can be recovered.
/// Returns Err if there's no trash on this system.
pub fn trash(path: &Path) -> Result<(), String> {
    let home = std::env::var("HOME").map_err(|_| "No home folder found.".to_string())?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "item".into());
    if cfg!(target_os = "macos") {
        let dir = PathBuf::from(home).join(".Trash");
        let dest = unique(&dir, &name);
        return fs::rename(path, &dest).map_err(friendly);
    }
    // freedesktop.org trash
    let base =
        std::env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(&home).join(".local/share"));
    let files = base.join("Trash/files");
    let info = base.join("Trash/info");
    fs::create_dir_all(&files).map_err(friendly)?;
    fs::create_dir_all(&info).map_err(friendly)?;
    let dest = unique(&files, &name);
    let dest_name = dest.file_name().unwrap().to_string_lossy().to_string();
    let abs = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let stamp = format_time(secs);
    let body = format!("[Trash Info]\nPath={}\nDeletionDate={stamp}\n", abs.to_string_lossy());
    fs::write(info.join(format!("{dest_name}.trashinfo")), body).map_err(friendly)?;
    fs::rename(path, &dest).map_err(friendly)
}

fn unique(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    for i in 2.. {
        let p = dir.join(format!("{name} {i}"));
        if !p.exists() {
            return p;
        }
    }
    unreachable!()
}

fn format_time(secs: u64) -> String {
    // UTC timestamp in the YYYY-MM-DDThh:mm:ss form the trash spec uses.
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if mo <= 2 { 1 } else { 0 };
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}")
}

pub fn delete_permanently(path: &Path) -> Result<(), String> {
    if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }.map_err(friendly)
}

pub fn display_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.to_string_lossy().to_string())
}

pub fn friendly(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::PermissionDenied => "You don't have permission to do that here.".into(),
        io::ErrorKind::NotFound => "That file or folder no longer exists.".into(),
        io::ErrorKind::AlreadyExists => "Something with that name already exists.".into(),
        _ => e.to_string(),
    }
}

/// Read a file for editing. Refuses binary and very large files with a
/// message a person can act on.
pub fn read_text(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(friendly)?;
    if meta.is_dir() {
        return Err("That's a folder.".into());
    }
    if meta.len() > 64 * 1024 * 1024 {
        return Err(format!("{} is too large to open ({} MB).", display_name(path), meta.len() / (1024 * 1024)));
    }
    let bytes = fs::read(path).map_err(friendly)?;
    if bytes.iter().take(8000).any(|&b| b == 0) {
        return Err(format!("{} looks like a binary file, so it can't be edited here.", display_name(path)));
    }
    match String::from_utf8(bytes) {
        Ok(s) => Ok(s),
        Err(e) => Ok(String::from_utf8_lossy(e.as_bytes()).to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trash_timestamp_format() {
        assert_eq!(format_time(0), "1970-01-01T00:00:00");
        assert_eq!(format_time(1_700_000_000), "2023-11-14T22:13:20");
    }

    #[test]
    fn names_resolve_inside_dir() {
        let d = Path::new("/p/src");
        assert_eq!(resolve_name(d, "a.rs").unwrap(), PathBuf::from("/p/src/a.rs"));
        assert_eq!(resolve_name(d, "x/y.rs").unwrap(), PathBuf::from("/p/src/x/y.rs"));
        assert_eq!(resolve_name(d, "../b.rs").unwrap(), PathBuf::from("/p/b.rs"));
        assert!(resolve_name(d, "  ").is_err());
    }

    #[test]
    fn refuses_binary() {
        let p = std::env::temp_dir().join(format!("artemys-bin-{}", std::process::id()));
        fs::write(&p, [0u8, 1, 2, 3]).unwrap();
        assert!(read_text(&p).unwrap_err().contains("binary"));
        let _ = fs::remove_file(&p);
    }
}
