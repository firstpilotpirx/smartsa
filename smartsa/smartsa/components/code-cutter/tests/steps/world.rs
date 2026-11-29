use code_cutter::{CodeCutterConfig, PieceView, SourceFile};

/// One scenario: the changed files and the pieces the cutter gave.
#[derive(Debug, Default, cucumber::World)]
pub struct CutWorld {
    pub files: Vec<SourceFile>,
    pub pieces: Option<Vec<PieceView>>,
}

impl CutWorld {
    /// Adds a file with `text` and its changed lines.
    pub fn add_file(&mut self, path: &str, text: &str, changed_lines: Vec<u32>) {
        self.files.push(SourceFile {
            path: path.to_owned(),
            text: text.to_owned(),
            changed_lines,
            whole_file: false,
            before_text: None,
            message: None,
        });
    }

    /// Cuts the files through the real gateway.
    pub fn cut(&mut self) {
        self.pieces = Some(CodeCutterConfig::gateway().cut(&self.files));
    }

    /// The pieces of the cut; fails the step before the cut.
    pub fn pieces(&self) -> &[PieceView] {
        self.pieces.as_deref().expect("the code was cut")
    }

    /// The pieces of `scope`.
    pub fn of_scope(&self, scope: &str) -> Vec<&PieceView> {
        self.pieces().iter().filter(|p| p.scope == scope).collect()
    }
}
