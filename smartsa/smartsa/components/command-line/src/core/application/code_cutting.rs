use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::piece::Piece;

/// Port: changed files cut into pieces at four scopes.
#[cfg_attr(test, mockall::automock)]
pub trait CodeCutting {
    fn cut(&self, files: &[ChangedFile]) -> Vec<Piece>;
}
