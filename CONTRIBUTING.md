# Contributing

Bug reports and pull requests are welcome.

## The main rule

artemys is for people who don't want to learn an editor. Before adding a feature, check that someone who has only used VS Code, Zed or Notepad could find it and use it without reading docs:

- Every action belongs in the command palette (`src/commands.rs`) with a plain name.
- Anything you can do with the keyboard should also be possible with the mouse, through a button, a click, or a right-click menu.
- Shortcuts follow what desktop editors already use. No modes, no chords that need memorizing.
- Messages say what happened and what to do next, in plain words. "Couldn't save: you don't have permission to do that here." beats "EACCES".
- Nothing destructive happens without a way back: unsaved work prompts before closing, deletes go to the Trash, reloads can be undone.

## Before you open a pull request

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

New behavior should come with a test. Editing logic gets a unit test in `doc.rs` or `editor.rs`. Anything a person does with keys or the mouse gets an end-to-end test in `tests/app.rs`, which drives the whole app with real events and checks the screen.
