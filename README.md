# artemys

A text editor for the terminal that works the way desktop editors do. Click to place the cursor, drag to select, right-click for a menu, and use the shortcuts you already know: Ctrl+S saves, Ctrl+C copies, Ctrl+Z undoes. There are no modes to learn.

It's built to sit in a pane next to a coding agent in Rex, the terminal multiplexer. When the agent edits a file you have open, artemys reloads it and marks the changed lines. It can also follow the agent's working directory as it moves around. See [Using it with Rex](#using-it-with-rex) to set that up.

```
  Files   Search         ⇄ │ plan.md   │ main.rs × │                                         ☰
 DEMO  ⎇ master            │   1  use std::collections::HashMap;                               ▐
 ▸ docs                  • │   2                                                               ▐
 ▸ other                   │   3  /// Count words in a sentence.                               ▐
 ▾ src                   • │   4  fn count(text: &str) -> HashMap<&str, usize> {               ▐
     greet.ts              │   5      let mut m = HashMap::new();                              ▐
     main.rs             M │   6      for w in text.split_whitespace() {                       ▐
                           │   7      │   *m.entry(w).or_insert(0) += 1;                       ▐
                           │   8      }                                                        ▐
                           │   9      m                                                        ▐
                           │  10  }                                                            ▐
                           │  11                                                               ▐
                           │  12  fn main() {                                                  ▐
                           │  13      let c = count("the quick brown fox jumps over the lazy do▐
                           │  14      println!("{:?}", c.get("the"));                          ▐
                           │  15  }                                                            ▐
                           │  16▎                                                              ▐
                           │  17▎ fn helper() {                                                ▐
                           │  18▎     todo!()                                                  ▐
 Following zsh (shell)    ⇄ zsh (shell)  Ln 1, Col 1  Rust  Spaces: 4  LF  No Wrap  F1 Commands
```

## Features

- A file tree with git status. Changed files show `M`, new files show `U`, and folders with changes get a dot. Ignored files are dimmed.
- Tabs. A single click on a file opens a preview tab (in italics) that the next click replaces, so browsing doesn't pile up tabs. Editing or double-clicking keeps it.
- Syntax highlighting for over 200 languages, including TypeScript, Python, Rust, Go, Markdown, TOML and YAML.
- Quick open with fuzzy matching (Ctrl+P). Type `>` to switch to commands or `:` to go to a line.
- A command palette (F1) that lists every action with its shortcut, so you never need to memorize anything.
- Find and replace in a file, with match case, whole word and regex options (Ctrl+F, Ctrl+R).
- Search across the whole project, respecting `.gitignore` (Ctrl+Shift+F).
- Files reload when something else changes them. If you have unsaved edits, a banner asks which version to keep. Reloads can be undone with Ctrl+Z.
- Changed lines are marked in the gutter compared with the last commit, updating as you type.
- Auto-indent, bracket and quote pairing, comment toggling, line moving and duplicating.
- Soft wrap, on by default for Markdown and text files (Alt+Z toggles it).
- Deleting a file moves it to the Trash.
- Copying works over SSH through OSC 52, as well as through the system clipboard.
- In a narrow pane the sidebar becomes a drawer that covers the editor while you pick a file, then gets out of the way.

artemys is a single 5 MB binary with no runtime dependencies. It only redraws when something changes. Sitting idle with two files open and following a Rex pane, it measured 0.0% CPU and about 10 MB of memory.

## Install

You need Rust 1.88 or newer ([rustup.rs](https://rustup.rs)).

Clone this repository, then from its folder run:

```sh
cargo install --path .
```

This puts `artemys` in `~/.cargo/bin`.

## Use

```sh
artemys                 # open the folder your terminal is in
artemys ~/code/app      # open a folder
artemys notes.md        # open a file (it's created when you save, if it doesn't exist)
artemys src/main.rs:42  # open a file at line 42
```

Press F1 at any time to see every command. Press Ctrl+Q to quit. If anything is unsaved, artemys asks first.

## Using it with Rex

Open artemys beside the pane you're in:

```sh
rex split --split=right --ratio 40 -- artemys --follow
```

With `--follow`, artemys watches the other pane in the same Rex tab and switches folders whenever that pane's working directory changes. If there's more than one pane, it prefers one running a program (your agent) over a plain shell. You can also pick a pane yourself: press F1 and choose **Follow a Rex Pane…**, or click the `⇄` in the status bar. To always follow, set `follow = "auto"` in the settings file.

Without `--follow`, artemys stays in the folder it was opened in, which is the folder your terminal is in by default.

Rex supports the kitty keyboard protocol, so shortcuts with Shift (Ctrl+Shift+F, Ctrl+Shift+K) work. In terminals without it, every one of those actions is still in the command palette and in the right-click menus.

## Shortcuts

| Keys | Action |
| --- | --- |
| F1 | All commands |
| Ctrl+P | Open a file by name |
| Ctrl+S | Save |
| Ctrl+N | New file |
| Ctrl+W | Close tab |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+X / C / V | Cut / copy / paste (the whole line if nothing is selected) |
| Ctrl+A | Select all |
| Ctrl+L | Select line (press again to extend) |
| Ctrl+D | Duplicate line |
| Ctrl+/ | Comment or uncomment |
| Alt+↑ / Alt+↓ | Move line up or down |
| Ctrl+F / Ctrl+R | Find / replace in this file |
| Ctrl+Shift+F | Search in all files |
| Ctrl+G | Go to line |
| Ctrl+B | Show or hide the sidebar |
| Ctrl+E | Switch between the file tree and the editor |
| Ctrl+PgUp / PgDn | Previous / next tab |
| Alt+Z | Word wrap on or off |
| Ctrl+Q | Quit |

The full list is under **Keyboard Shortcuts** in the command palette.

### Mouse

Click to place the cursor, drag to select, double-click to select a word, triple-click to select a line. Shift+click extends the selection. Right-click the editor, a file, or a tab for a menu. Drag the sidebar's edge to resize it. Hovering over a button shows what it does in the status bar.

## Settings

Run **Open Settings** from the command palette. That opens `~/.config/artemys/config.toml` (or `$XDG_CONFIG_HOME/artemys/config.toml`), creating it with comments if it doesn't exist:

```toml
theme = "dark"          # or "light"
tab_size = 4
use_tabs = false        # files that already use tabs keep using them
word_wrap = "auto"      # "auto" wraps Markdown and text; "on"; "off"
sidebar_width = 28
show_hidden = true      # show dotfiles like .env and .github
follow = "off"          # "auto" follows the other pane in this Rex tab
auto_pairs = true
line_numbers = true
```

Changing the theme from the palette, resizing the sidebar, and toggling hidden files save to this file for you.

## Development

```sh
cargo test                      # unit tests and end-to-end tests
cargo clippy --all-targets      # lint
cargo run -- some/folder        # try it
```

The end-to-end tests in `tests/app.rs` create a real project folder, run the whole app against an in-memory terminal, and send it the same key and mouse events a terminal would. One of them draws every screen at sizes from 24×6 up to 140×44, which catches layout math that would break in a tiny pane. A timing test for a 20,000-line file is skipped by default:

```sh
cargo test --release --test app big_file -- --ignored --nocapture
```

The code is split by job:

| File | What's in it |
| --- | --- |
| `doc.rs` | The text (a rope), the selection, editing commands and undo |
| `editor.rs` | One open file on screen: scrolling, soft wrap, mapping clicks to text |
| `app.rs` | Application state, commands, files, background messages |
| `events.rs` | Keyboard and mouse handling |
| `ui.rs` | Drawing, and the list of clickable regions for each frame |
| `highlight.rs` | Syntax highlighting with cached parser state |
| `git.rs` | `git status` and the per-line change markers |
| `tree.rs`, `search.rs`, `watch.rs` | File tree, search and file index, file watching |
| `rex.rs` | Finding Rex panes and following one's working directory |

Background work (file watching, git, search, Rex polling) runs on threads that send messages to the main loop, so the interface never waits on them.

## License

MIT. See [LICENSE](LICENSE).
