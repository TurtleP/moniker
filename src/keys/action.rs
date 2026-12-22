use strum::{Display, EnumCount, EnumIter};

#[derive(PartialEq, Eq, Clone, Copy, Display, EnumIter, EnumCount)]
pub enum Action {
    #[strum(to_string = "Quit")]
    Quit,
    #[strum(to_string = "Move up")]
    MoveUp,
    #[strum(to_string = "Move down")]
    MoveDown,
    #[strum(to_string = "Show help")]
    ShowHelp,
    #[strum(to_string = "Search for series")]
    QuerySearch,
    #[strum(to_string = "Rename selected file")]
    RenameFile,
    #[strum(to_string = "Change matching source")]
    ChangeSource,
    #[strum(to_string = "Rename all files")]
    RenameAllFiles,
    #[strum(to_string = "Confirm")]
    Confirm,
    #[strum(to_string = "Cancel")]
    Cancel,
}
