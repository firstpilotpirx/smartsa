use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::piece::Piece;

/// Port: changed files cut into pieces at four scopes, and the pair of a
/// test piece.
#[cfg_attr(test, mockall::automock)]
pub trait CodeCutting {
    fn cut(&self, files: &[ChangedFile]) -> Vec<Piece>;

    /// The candidate pair files of the test file `path` of `language`, in
    /// order: `patterns` (a language set's pair paths) or the built-in ones.
    fn pair_candidates(
        &self,
        path: &str,
        language: &str,
        patterns: Option<Vec<String>>,
    ) -> Vec<String>;

    /// The method of `file` that the test piece `test` calls, picked by the
    /// code-pieces rules; `None` when it calls none.
    fn tested_piece(&self, test: &Piece, file: &ChangedFile) -> Option<Piece>;
}
