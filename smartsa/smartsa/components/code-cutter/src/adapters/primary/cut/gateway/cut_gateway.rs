use super::piece_view::PieceView;
use super::source_file::SourceFile;
use crate::core::application::cut_pieces::CutPieces;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::piece::Piece;

/// The code cutter's entry for other components.
pub struct CutGateway {
    cut: CutPieces,
}

impl CutGateway {
    #[must_use]
    pub fn new(cut: CutPieces) -> Self {
        Self { cut }
    }

    /// The pieces of every file in file order; in a file by first line, then
    /// scope in the order diff, method, class, file. A file of another
    /// language gives no piece.
    #[must_use]
    pub fn cut(&self, files: &[SourceFile]) -> Vec<PieceView> {
        let changed: Vec<ChangedFile> = files.iter().map(changed_file).collect();
        self.cut.cut(&changed).into_iter().map(piece_view).collect()
    }
}

fn changed_file(file: &SourceFile) -> ChangedFile {
    ChangedFile {
        path: file.path.clone(),
        text: file.text.clone(),
        changed_lines: file.changed_lines.clone(),
        whole_file: file.whole_file,
    }
}

fn piece_view(piece: Piece) -> PieceView {
    PieceView {
        path: piece.path,
        language: piece.language.id().to_owned(),
        scope: piece.scope.as_str().to_owned(),
        name: piece.name,
        text: piece.text,
        first_line: piece.first_line,
        last_line: piece.last_line,
        changed_lines: piece.changed_lines,
        package: piece.package,
        class: piece.class,
        function: piece.function,
        signature: piece.signature,
        place: piece.place,
    }
}
