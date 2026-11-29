use super::piece_view::{BeforeCodeView, PieceView, ShortFormView};
use super::source_file::SourceFile;
use crate::core::application::cut_pieces::CutPieces;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::language::Language;
use crate::core::domain::pair_path::pair_candidates;
use crate::core::domain::piece::Piece;
use crate::core::domain::tested_method::{TestPiece, tested_method};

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
    /// scope in the order diff, method, change, class, file. A file of
    /// another language gives no piece.
    #[must_use]
    pub fn cut(&self, files: &[SourceFile]) -> Vec<PieceView> {
        let changed: Vec<ChangedFile> = files.iter().map(changed_file).collect();
        self.cut.cut(&changed).into_iter().map(piece_view).collect()
    }

    /// The package piece of `folder` (with or without a trailing `/`) from
    /// `files`, the code files of one language directly in it as the working
    /// tree holds them; `None` when no file is code.
    #[must_use]
    pub fn package_piece(&self, folder: &str, files: &[SourceFile]) -> Option<PieceView> {
        let changed: Vec<ChangedFile> = files.iter().map(changed_file).collect();
        self.cut.package_piece(folder, &changed).map(piece_view)
    }

    /// The id of the code language of `path` by its extension (the settings
    /// file's id); `None` for a config language or an unknown extension.
    #[must_use]
    pub fn code_language(&self, path: &str) -> Option<String> {
        Language::from_path(path)
            .filter(|found| !found.is_config())
            .map(|found| found.id().to_owned())
    }

    /// The candidate pair files of the test file `path` of `language` (the
    /// settings file's id): `patterns` when given, else the built-in
    /// conventions.
    #[must_use]
    pub fn pair_candidates(
        &self,
        path: &str,
        language: &str,
        patterns: Option<&[String]>,
    ) -> Vec<String> {
        Language::from_path(path)
            .filter(|found| found.id() == language)
            .map_or_else(Vec::new, |found| pair_candidates(path, found, patterns))
    }

    /// The method of `file` that the test piece `test` calls, never a test.
    #[must_use]
    pub fn tested_piece(&self, test: &PieceView, file: &SourceFile) -> Option<PieceView> {
        let language = Language::from_path(&test.path)?;
        let facts = TestPiece {
            path: &test.path,
            first_line: test.first_line,
            name: &test.name,
            text: &test.text,
            language,
        };
        let methods = self.cut.methods(&changed_file(file));
        tested_method(&facts, methods).map(piece_view)
    }
}

fn changed_file(file: &SourceFile) -> ChangedFile {
    ChangedFile {
        path: file.path.clone(),
        text: file.text.clone(),
        changed_lines: file.changed_lines.clone(),
        whole_file: file.whole_file,
        before_text: file.before_text.clone(),
        message: file.message.clone(),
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
        before: piece.before.map(|before| BeforeCodeView {
            text: before.text,
            first_line: before.first_line,
        }),
        message: piece.message,
        short: piece.short.map(|short| ShortFormView {
            lines: short.lines,
            before: short.before,
        }),
    }
}

#[cfg(test)]
#[path = "cut_gateway_test.rs"]
mod cut_gateway_test;
