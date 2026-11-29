use code_cutter::{BeforeCodeView, CutGateway, PieceView, SourceFile};

use crate::core::application::code_cutting::CodeCutting;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::piece::{BeforeCode, Piece, PieceFacts};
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
    })
}

fn before_code(view: BeforeCodeView) -> BeforeCode {
    BeforeCode {
        text: view.text,
        first_line: view.first_line,
    }
}
