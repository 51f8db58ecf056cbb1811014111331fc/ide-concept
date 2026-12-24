#[derive(Clone, Copy, Default, PartialEq)]
pub enum Screen {
    #[default]
    Start,
    Workspace,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Layout {
    Code,
    #[default]
    Split,
    Chat,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Connection {
    #[default]
    Ready,
    Starting,
    Reconnecting,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ModelStatus {
    #[default]
    Ready,
    Limited,
    Gone,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Popup {
    AddToMessage,
    Changes,
    Crumb(usize),
    DiffScope,
    Dropdown(&'static str),
    NoGit,
    Projects,
    QuickOpen,
    SessionActions,
    Worktrees,
}
