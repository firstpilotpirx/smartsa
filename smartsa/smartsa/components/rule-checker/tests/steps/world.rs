use rule_checker::core::application::check_pairs::{
    CheckFailure, CheckOutcome, CheckPorts, CheckSettings, check_pairs,
};
use rule_checker::core::domain::check_pair::CheckPair;
use rule_checker::core::domain::piece_input::PieceInput;
use rule_checker::core::domain::rule_input::RuleInput;
use rule_checker::core::domain::severity::Severity;

use rule_checker::{CheckError, CheckResult};
use tempfile::TempDir;

use super::fakes::{FakeModel, FixedClock, MODEL, MemoryCache};
use super::gateway::StubServer;

pub const TEMPLATE: &str =
    "Rule: {name}\nQuestion: {question}\nLanguage: {language}\nCode:\n{code}\n";
pub const CHANGE_TEMPLATE: &str =
    "Change rule: {name}\nMessage:\n{message}\nBefore:\n{before}\nAfter:\n{after}\n";

/// A Java method at lines 40-43 whose second line resets a counter.
pub fn java_method(path: &str) -> PieceInput {
    PieceInput {
        path: path.to_owned(),
        language: "java".to_owned(),
        package: String::new(),
        class: String::new(),
        function: String::new(),
        signature: String::new(),
        scope: "method".to_owned(),
        place: String::new(),
        text: "boolean isValid() {\n    count = 0;\n    return true;\n}".to_owned(),
        first_line: 40,
        last_line: 43,
        changed_lines: vec![40, 41, 42, 43],
        before: None,
        before_first_line: 0,
        message: None,
        line_numbers: None,
        before_line_numbers: None,
    }
}

/// A one-vote rule that requires a quote.
pub fn query_rule() -> RuleInput {
    RuleInput {
        id: "N01".to_owned(),
        name: "Query method with a side effect".to_owned(),
        severity: Severity::Error,
        votes: 1,
        quote_required: true,
        report_unchanged_lines: false,
        question: "Does the method change state?".to_owned(),
        violation_if: vec!["it assigns a field".to_owned()],
        not_violation: vec!["it only reads".to_owned()],
        examples: Vec::new(),
    }
}

/// One scenario: the pairs, the settings, the fakes and the last result.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct CheckWorld {
    pub pairs: Vec<CheckPair>,
    pub settings: CheckSettings,
    pub model: FakeModel,
    pub cache: MemoryCache,
    pub clock: FixedClock,
    pub result: Option<Result<CheckOutcome, CheckFailure>>,
    /// Model calls before the last check.
    pub asked_before: usize,
    /// Cache writes before the last check.
    pub puts_before: usize,
    /// The stub model server of a gateway scenario.
    pub server: Option<StubServer>,
    /// The cache folder of a gateway scenario.
    pub cache_dir: Option<TempDir>,
    /// The result of the last check through the gateway.
    pub gateway_result: Option<Result<CheckResult, CheckError>>,
}

impl CheckWorld {
    fn new() -> Self {
        Self {
            pairs: vec![CheckPair {
                piece: java_method("src/Login.java"),
                rule: query_rule(),
                pair: None,
            }],
            settings: CheckSettings {
                template: TEMPLATE.to_owned(),
                change_template: CHANGE_TEMPLATE.to_owned(),
                pair_template: TEMPLATE.to_owned(),
                model: MODEL.to_owned(),
                temperature: "0.1".to_owned(),
                retries: 0,
                parallel: 4,
                only_changed_lines: false,
                cache_enabled: true,
            },
            model: FakeModel::default(),
            cache: MemoryCache::default(),
            clock: FixedClock,
            result: None,
            asked_before: 0,
            puts_before: 0,
            server: None,
            cache_dir: None,
            gateway_result: None,
        }
    }

    /// Checks every pair through the core.
    pub async fn check(&mut self) {
        self.asked_before = self.model.asked();
        self.puts_before = self.cache.puts();
        let ports = CheckPorts {
            llm: &self.model,
            cache: &self.cache,
            clock: &self.clock,
        };
        let mut step = |_: &str, _: &str| {};
        let result = check_pairs(&ports, &self.settings, &self.pairs, &mut step).await;
        self.result = Some(result);
    }

    /// The outcome of the last check, which must not have failed.
    pub fn outcome(&self) -> &CheckOutcome {
        match self.result.as_ref().expect("the pairs were checked") {
            Ok(outcome) => outcome,
            Err(failure) => panic!("the check failed: {failure:?}"),
        }
    }
}
