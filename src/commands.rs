//! Every action a person can take, with the name shown in the command
//! palette and the shortcut shown next to it.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cmd {
    Save,
    SaveAs,
    SaveAll,
    NewFile,
    NewFolder,
    QuickOpen,
    Palette,
    CloseTab,
    CloseOtherTabs,
    NextTab,
    PrevTab,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    SelectLine,
    Find,
    Replace,
    FindNext,
    FindPrev,
    FindInProject,
    GoToLine,
    ToggleSidebar,
    FocusExplorer,
    ToggleWrap,
    ToggleComment,
    DuplicateLine,
    DeleteLine,
    MoveLineUp,
    MoveLineDown,
    Indent,
    Outdent,
    ReloadFile,
    RevealInExplorer,
    CopyPath,
    CopyRelativePath,
    OpenFolder,
    FollowPane,
    StopFollowing,
    RefreshExplorer,
    CollapseFolders,
    ToggleHidden,
    ThemeDark,
    ThemeLight,
    OpenSettings,
    Shortcuts,
    RenameFile,
    DeleteFile,
    Quit,
}

pub struct CmdInfo {
    pub cmd: Cmd,
    pub title: &'static str,
    pub keys: &'static str,
    /// Extra words that should find this command in the palette.
    pub aliases: &'static str,
}

const fn c(cmd: Cmd, title: &'static str, keys: &'static str, aliases: &'static str) -> CmdInfo {
    CmdInfo { cmd, title, keys, aliases }
}

pub const ALL: &[CmdInfo] = &[
    c(Cmd::QuickOpen, "Open File…", "Ctrl+P", "go to file find file"),
    c(Cmd::Save, "Save", "Ctrl+S", "write"),
    c(Cmd::SaveAs, "Save As…", "", "write copy"),
    c(Cmd::SaveAll, "Save All", "", "write all"),
    c(Cmd::NewFile, "New File…", "Ctrl+N", "create"),
    c(Cmd::NewFolder, "New Folder…", "", "create directory mkdir"),
    c(Cmd::CloseTab, "Close Tab", "Ctrl+W", "close file"),
    c(Cmd::CloseOtherTabs, "Close Other Tabs", "", ""),
    c(Cmd::NextTab, "Next Tab", "Ctrl+PgDn", "switch"),
    c(Cmd::PrevTab, "Previous Tab", "Ctrl+PgUp", "switch"),
    c(Cmd::Find, "Find in File", "Ctrl+F", "search"),
    c(Cmd::Replace, "Replace in File", "Ctrl+R", "substitute"),
    c(Cmd::FindInProject, "Search in Project", "Ctrl+Shift+F", "grep find in files"),
    c(Cmd::GoToLine, "Go to Line…", "Ctrl+G", "jump line number"),
    c(Cmd::Undo, "Undo", "Ctrl+Z", ""),
    c(Cmd::Redo, "Redo", "Ctrl+Y", ""),
    c(Cmd::Cut, "Cut", "Ctrl+X", ""),
    c(Cmd::Copy, "Copy", "Ctrl+C", ""),
    c(Cmd::Paste, "Paste", "Ctrl+V", ""),
    c(Cmd::SelectAll, "Select All", "Ctrl+A", ""),
    c(Cmd::SelectLine, "Select Line", "Ctrl+L", ""),
    c(Cmd::ToggleComment, "Toggle Comment", "Ctrl+/", "comment uncomment"),
    c(Cmd::DuplicateLine, "Duplicate Line", "Ctrl+D", "copy line"),
    c(Cmd::DeleteLine, "Delete Line", "Ctrl+Shift+K", "remove line"),
    c(Cmd::MoveLineUp, "Move Line Up", "Alt+↑", ""),
    c(Cmd::MoveLineDown, "Move Line Down", "Alt+↓", ""),
    c(Cmd::Indent, "Indent", "Tab", ""),
    c(Cmd::Outdent, "Outdent", "Shift+Tab", "unindent dedent"),
    c(Cmd::ToggleWrap, "Toggle Word Wrap", "Alt+Z", "soft wrap lines"),
    c(Cmd::ToggleSidebar, "Toggle Sidebar", "Ctrl+B", "explorer files panel hide show"),
    c(Cmd::FocusExplorer, "Focus File Tree", "Ctrl+E", "explorer sidebar"),
    c(Cmd::RevealInExplorer, "Reveal Current File in Tree", "", "locate show"),
    c(Cmd::RefreshExplorer, "Refresh File Tree", "", "reload"),
    c(Cmd::CollapseFolders, "Collapse All Folders", "", "tree"),
    c(Cmd::ToggleHidden, "Show/Hide Hidden Files", "", "dotfiles"),
    c(Cmd::RenameFile, "Rename File…", "F2", "move"),
    c(Cmd::DeleteFile, "Delete File…", "", "remove trash"),
    c(Cmd::ReloadFile, "Reload File from Disk", "", "revert refresh"),
    c(Cmd::CopyPath, "Copy File Path", "", "absolute"),
    c(Cmd::CopyRelativePath, "Copy Relative Path", "", ""),
    c(Cmd::OpenFolder, "Open Folder…", "", "change directory root project cd"),
    c(Cmd::FollowPane, "Follow a Rex Pane…", "", "rex agent track directory cwd"),
    c(Cmd::StopFollowing, "Stop Following Rex Pane", "", "rex unfollow"),
    c(Cmd::ThemeDark, "Theme: Dark", "", "colors appearance"),
    c(Cmd::ThemeLight, "Theme: Light", "", "colors appearance"),
    c(Cmd::OpenSettings, "Open Settings", "", "preferences config"),
    c(Cmd::Shortcuts, "Keyboard Shortcuts", "", "help keys bindings"),
    c(Cmd::Quit, "Quit", "Ctrl+Q", "exit close"),
];

pub fn info(cmd: Cmd) -> &'static CmdInfo {
    ALL.iter().find(|i| i.cmd == cmd).expect("every command is listed")
}

/// Shortcut groups for the help screen.
pub const HELP: &[(&str, &[(&str, &str)])] = &[
    (
        "Files",
        &[
            ("Ctrl+P", "Open a file by name"),
            ("Ctrl+S", "Save"),
            ("Ctrl+N", "New file"),
            ("Ctrl+W", "Close tab"),
            ("Ctrl+PgUp / PgDn", "Previous / next tab"),
            ("Ctrl+Q", "Quit"),
        ],
    ),
    (
        "Editing",
        &[
            ("Ctrl+Z / Ctrl+Y", "Undo / redo"),
            ("Ctrl+X / C / V", "Cut / copy / paste (whole line if nothing is selected)"),
            ("Ctrl+A", "Select all"),
            ("Ctrl+L", "Select line (press again to grow)"),
            ("Ctrl+D", "Duplicate line"),
            ("Ctrl+/", "Comment or uncomment"),
            ("Alt+↑ / Alt+↓", "Move line up or down"),
            ("Tab / Shift+Tab", "Indent / outdent"),
            ("Alt+Z", "Word wrap on or off"),
        ],
    ),
    (
        "Moving around",
        &[
            ("Arrows, Home, End", "Move the cursor (hold Shift to select)"),
            ("Ctrl+← / → or Alt+← / →", "Jump by word"),
            ("Ctrl+Home / End", "Start / end of file"),
            ("Ctrl+G", "Go to line"),
        ],
    ),
    (
        "Finding",
        &[
            ("Ctrl+F", "Find in this file (Enter = next, Shift+Enter = previous)"),
            ("Ctrl+R", "Find and replace"),
            ("Ctrl+Shift+F", "Search the whole project"),
        ],
    ),
    (
        "Panels",
        &[
            ("F1", "All commands"),
            ("Ctrl+B", "Show or hide the sidebar"),
            ("Ctrl+E", "Move between the file tree and the editor"),
            ("Esc", "Close whatever popup is open"),
        ],
    ),
    (
        "Mouse",
        &[
            ("Click / drag", "Place cursor / select text"),
            ("Double / triple click", "Select word / line"),
            ("Right click", "Menu with more actions"),
            ("Drag sidebar edge", "Resize the sidebar"),
        ],
    ),
];
