use code_cutter::{BeforeCodeView, CutGateway, PieceView, ShortFormView, SourceFile};

use crate::core::application::code_cutting::CodeCutting;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::piece::{BeforeCode, Piece, PieceFacts, ShortForm};
use crate::core::domain::scope::Scope;

/// Code cutting that calls Code cutter's primary cut gateway.
pub struct GatewayCodeCutting {
    gateway: CutGateway,
}

impl GatewayCodeCutting {
    #[must_use]
    pub fn new(gateway: CutGateway) -> Self {
        Self { gateway }
    }
}

impl CodeCutting for GatewayCodeCutting {
    fn cut(&self, files: &[ChangedFile]) -> Vec<Piece> {
        let sources: Vec<SourceFile> = files.iter().map(source_file).collect();
        self.gateway
            .cut(&sources)
            .into_iter()
            .filter_map(piece)
            .collect()
    }

    fn package_piece(&self, folder: &str, files: &[ChangedFile]) -> Option<Piece> {
        let sources: Vec<SourceFile> = files.iter().map(source_file).collect();
        self.gateway.package_piece(folder, &sources).and_then(piece)
    }

    fn code_language(&self, path: &str) -> Option<String> {
        self.gateway.code_language(path)
    }

    fn pair_candidates(
        &self,
        path: &str,
        language: &str,
        patterns: Option<Vec<String>>,
    ) -> Vec<String> {
        self.gateway
            .pair_candidates(path, language, patterns.as_deref())
    }

    fn tested_piece(&self, test: &Piece, file: &ChangedFile) -> Option<Piece> {
        self.gateway
            .tested_piece(&piece_view(test), &source_file(file))
            .and_then(piece)
    }
}

/// The view of a piece the command line already holds.
fn piece_view(piece: &Piece) -> PieceView {
    PieceView {
        path: piece.path.clone(),
        language: piece.language.clone(),
        scope: piece.scope.as_str().to_owned(),
        name: piece.name.clone(),
        text: piece.text.clone(),
        first_line: piece.first_line,
        last_line: piece.last_line,
        changed_lines: piece.changed_lines.clone(),
        package: piece.facts.package.clone(),
        class: piece.facts.class.clone(),
        function: piece.facts.function.clone(),
        signature: piece.facts.signature.clone(),
        place: piece.facts.place.clone(),
        before: None,
        message: piece.message.clone(),
        short: None,
    }
}

fn source_file(file: &ChangedFile) -> SourceFile {
    SourceFile {
        path: file.path.clone(),
        text: file.text.clone(),
        changed_lines: file.changed_lines.clone(),
        whole_file: file.whole_file,
        before_text: file.before_text.clone(),
        message: file.message.clone(),
    }
}

/// The piece of a view; a scope the command line does not know is dropped.
fn piece(view: PieceView) -> Option<Piece> {
    Some(Piece {
        scope: Scope::from_text(&view.scope)?,
        path: view.path,
        language: view.language,
        name: view.name,
        text: view.text,
        first_line: view.first_line,
        last_line: view.last_line,
        changed_lines: view.changed_lines,
        facts: PieceFacts {
            package: view.package,
            class: view.class,
            function: view.function,
            signature: view.signature,
            place: view.place,
        },
        before: view.before.map(before_code),
        message: view.message,
        short: view.short.map(short_form),
    })
}

fn short_form(view: ShortFormView) -> ShortForm {
    ShortForm {
        lines: view.lines,
        before: view.before,
    }
}

fn before_code(view: BeforeCodeView) -> BeforeCode {
    BeforeCode {
        text: view.text,
        first_line: view.first_line,
    }
}
