//! Settings, read from ~/.config/artemys/config.toml.

use std::path::PathBuf;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub tab_size: usize,
    pub use_tabs: bool,
    /// "auto" wraps Markdown and plain text, "on" wraps everything, "off" never wraps.
    pub word_wrap: String,
    pub sidebar_width: u16,
    pub show_hidden: bool,
    /// "off" or "auto" (follow the other pane in this Rex tab).
    pub follow: String,
    pub auto_pairs: bool,
    pub line_numbers: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "dark".into(),
            tab_size: 4,
            use_tabs: false,
            word_wrap: "auto".into(),
            sidebar_width: 28,
            show_hidden: true,
            follow: "off".into(),
            auto_pairs: true,
            line_numbers: true,
        }
    }
}

pub const TEMPLATE: &str = r#"# artemys settings. Save this file and restart artemys to apply changes.

# "dark" or "light"
theme = "dark"

# Spaces per indent level, and whether new files indent with tabs.
# Files that already use tabs keep using tabs.
tab_size = 4
use_tabs = false

# "auto" wraps Markdown and text files, "on" wraps every file, "off" never wraps.
word_wrap = "auto"

# Width of the file sidebar, in columns.
sidebar_width = 28

# Show dotfiles such as .env and .github in the sidebar.
show_hidden = true

# Inside Rex: "auto" follows the working directory of the other pane in this tab
# (for example your agent). "off" stays in the folder artemys was opened in.
follow = "off"

# Type ( and get () automatically.
auto_pairs = true

line_numbers = true
"#;

pub fn dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME")
        && !x.is_empty()
    {
        return PathBuf::from(x).join("artemys");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("artemys")
}

pub fn path() -> PathBuf {
    dir().join("config.toml")
}

impl Config {
    pub fn load() -> (Config, Option<String>) {
        let p = path();
        match std::fs::read_to_string(&p) {
            Ok(s) => match toml::from_str::<Config>(&s) {
                Ok(c) => (c.sanitized(), None),
                Err(e) => (Config::default(), Some(format!("Settings file has an error: {}", e.message()))),
            },
            Err(_) => (Config::default(), None),
        }
    }

    fn sanitized(mut self) -> Config {
        self.tab_size = self.tab_size.clamp(1, 16);
        self.sidebar_width = self.sidebar_width.clamp(12, 80);
        self
    }

    /// Make sure the settings file exists so it can be opened for editing.
    pub fn ensure_file() -> std::io::Result<PathBuf> {
        let p = path();
        if !p.exists() {
            std::fs::create_dir_all(dir())?;
            std::fs::write(&p, TEMPLATE)?;
        }
        Ok(p)
    }

    /// Change one `key = value` line in the settings file, keeping comments.
    pub fn save_value(key: &str, value: &str) -> std::io::Result<()> {
        let p = Config::ensure_file()?;
        let text = std::fs::read_to_string(&p)?;
        let mut found = false;
        let mut out: Vec<String> = text
            .lines()
            .map(|l| {
                let t = l.trim_start();
                if !found && t.starts_with(key) && t[key.len()..].trim_start().starts_with('=') {
                    found = true;
                    format!("{key} = {value}")
                } else {
                    l.to_string()
                }
            })
            .collect();
        if !found {
            out.push(format!("{key} = {value}"));
        }
        std::fs::write(&p, out.join("\n") + "\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_parses_to_defaults() {
        let c: Config = toml::from_str(TEMPLATE).unwrap();
        assert_eq!(c.theme, "dark");
        assert_eq!(c.tab_size, 4);
        assert_eq!(c.follow, "off");
    }

    #[test]
    fn partial_file_uses_defaults() {
        let c: Config = toml::from_str("theme = \"light\"").unwrap();
        assert_eq!(c.theme, "light");
        assert!(c.auto_pairs);
    }
}
