use rule_selector::{
    DecisionView, LanguageSetSpec, LineLimitSpec, PairView, PieceSpec, RuleSelectorConfig,
    RuleSpec, SelectError, SelectRequest,
};

/// The shared size limit: wide, so only a rule's own limit drops a piece.
const SHARED: LineLimitSpec = LineLimitSpec { min: 1, max: 1000 };

/// The config language id and a file extension for a language's name.
fn language(word: &str) -> (&'static str, &'static str) {
    match word {
        "Go" => ("go", "go"),
        "Java" => ("java", "java"),
        "Python" => ("python", "py"),
        "Rust" => ("rust", "rs"),
        "TypeScript" => ("typescript", "ts"),
        "YAML" => ("yaml", "yaml"),
        other => panic!("no language is known for {other:?}"),
    }
}

/// One scenario: the changed pieces, the rules and the dry run's result.
#[derive(Debug, Default, cucumber::World)]
pub struct SelectWorld {
    pieces: Vec<PieceSpec>,
    rules: Vec<RuleSpec>,
    result: Option<Result<Vec<PairView>, SelectError>>,
    decisions: Option<Vec<DecisionView>>,
}

impl SelectWorld {
    /// Compiles the rules through the gateway and explains every applying pair.
    pub fn explain(&mut self) {
        let request = SelectRequest {
            rules: self.rules.clone(),
            lines: SHARED,
        };
        let gateway = RuleSelectorConfig::gateway(&request).expect("the rules compile");
        self.decisions = Some(gateway.explain(&self.pieces));
    }

    /// The (method name, rule id, detector result) of each explained pair.
    pub fn decisions(&self) -> Vec<(String, String, String)> {
        self.decisions
            .as_ref()
            .expect("the check ran")
            .iter()
            .map(|d| {
                (
                    self.pieces[d.piece].name.clone(),
                    d.rule_id.clone(),
                    d.result.clone(),
                )
            })
            .collect()
    }

    /// A changed method of `lines` lines in `folder`, with `call` in its body.
    pub fn add_method(&mut self, word: &str, name: &str, folder: &str, lines: u32, call: &str) {
        let (id, extension) = language(word);
        let mut text = vec![format!("function {name}() {{")];
        if lines > 2 {
            text.push(format!("  {call}(\"/users\");"));
            text.extend((3..lines).map(|i| format!("  let x{i} = {i};")));
        }
        if lines > 1 {
            text.push("}".to_owned());
        }
        let first_line = 10;
        self.pieces.push(PieceSpec {
            path: format!("{folder}/{}.{extension}", name.to_lowercase()),
            language: id.to_owned(),
            scope: "method".to_owned(),
            name: name.to_owned(),
            text: text.join("\n"),
            first_line,
            last_line: first_line + lines - 1,
            has_message: false,
            short_lines: None,
        });
    }

    /// A change piece of a changed method; `has_message` says whether the
    /// mode gave it a commit message.
    pub fn add_change(&mut self, word: &str, name: &str, has_message: bool) {
        self.add_method(word, name, "src", 5, "print");
        let piece = self.pieces.last_mut().expect("the method was just added");
        "change".clone_into(&mut piece.scope);
        piece.has_message = has_message;
    }

    /// A changed file piece `name` of `lines` lines, at the repository root.
    pub fn add_file(&mut self, word: &str, name: &str, lines: u32) {
        let text: Vec<String> = (1..=lines).map(|i| format!("key{i}: value{i}")).collect();
        self.pieces.push(PieceSpec {
            path: name.to_owned(),
            language: language(word).0.to_owned(),
            scope: "file".to_owned(),
            name: name.to_owned(),
            text: text.join("\n"),
            first_line: 1,
            last_line: lines,
            has_message: false,
            short_lines: None,
        });
    }

    /// A turned-on method rule of one open language set for `word`; `edit`
    /// changes it before it is added.
    pub fn add_rule(&mut self, id: &str, word: &str, edit: impl FnOnce(&mut RuleSpec)) {
        let mut rule = RuleSpec {
            id: id.to_owned(),
            name: format!("Rule {id}"),
            scope: "method".to_owned(),
            lines: None,
            votes: 1,
            needs_message: false,
            language_sets: vec![LanguageSetSpec {
                languages: vec![language(word).0.to_owned()],
                ..LanguageSetSpec::default()
            }],
        };
        edit(&mut rule);
        self.rules.push(rule);
    }

    /// Compiles the rules through the gateway and selects the pairs.
    pub fn run(&mut self) {
        let request = SelectRequest {
            rules: self.rules.clone(),
            lines: SHARED,
        };
        self.result =
            Some(RuleSelectorConfig::gateway(&request).map(|gateway| gateway.select(&self.pieces)));
    }

    /// The (method name, rule id) pairs; fails the step when the run failed.
    pub fn pairs(&self) -> Vec<(String, String)> {
        match self.result.as_ref().expect("the dry run ran") {
            Ok(pairs) => pairs
                .iter()
                .map(|p| (self.pieces[p.piece].name.clone(), p.rule_id.clone()))
                .collect(),
            Err(error) => panic!(
                "the dry run failed: error: {} / hint: {}",
                error.text(),
                error.hint()
            ),
        }
    }

    /// The error of a failed run; fails the step when the run passed.
    pub fn error(&self) -> &SelectError {
        match self.result.as_ref().expect("the dry run ran") {
            Ok(pairs) => panic!("the dry run passed with {} pairs", pairs.len()),
            Err(error) => error,
        }
    }
}
