use super::check_error::CheckError;
use super::check_request::CheckRequest;
use super::check_result::CheckResult;
use crate::adapters::secondary::clock::system_clock::SystemClock;
use crate::adapters::secondary::openai::openai_client::{OpenAiClient, OpenAiSettings};
use crate::adapters::secondary::sqlite::sqlite_verdict_cache::{FILE_NAME, SqliteVerdictCache};
use crate::core::application::check_pairs::{
    CheckFailure, CheckOutcome, CheckPorts, CheckSettings, check_pairs,
};
use crate::core::application::verdict_cache::{NoCache, VerdictCache};

/// The rule checker as other components call it.
#[derive(Debug, Clone, Copy, Default)]
pub struct CheckGateway;

impl CheckGateway {
    /// Checks every pair of `request`; `step` is called once per finished
    /// pair with its rule id and path.
    ///
    /// # Errors
    ///
    /// [`CheckError`] when the model server cannot be reached or does not
    /// serve the model, or the client cannot be set up.
    pub fn check(
        request: &CheckRequest,
        step: &mut dyn FnMut(&str, &str),
    ) -> Result<CheckResult, CheckError> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| setup_error(&format!("cannot start the async runtime: {error}")))?;
        runtime.block_on(run(request, step))
    }
}

async fn run(
    request: &CheckRequest,
    step: &mut dyn FnMut(&str, &str),
) -> Result<CheckResult, CheckError> {
    let llm = OpenAiClient::new(OpenAiSettings {
        url: request.llm.url.clone(),
        model: request.llm.model.clone(),
        temperature: request.llm.temperature.clone(),
        api_key: request.llm.api_key.clone(),
        timeout: request.llm.timeout,
    })
    .map_err(|text| setup_error(&text))?;
    let clock = SystemClock::new();
    let settings = CheckSettings {
        template: request.template.clone(),
        change_template: request.change_template.clone(),
        pair_template: request.pair_template.clone(),
        model: request.llm.model.clone(),
        temperature: request.llm.temperature.clone(),
        retries: request.llm.retries,
        parallel: request.llm.parallel,
        only_changed_lines: request.only_changed_lines,
        cache_enabled: request.cache.enabled,
    };
    let mut warnings = Vec::new();
    let checked = if request.cache.enabled {
        match SqliteVerdictCache::open(&request.cache.dir, &request.llm.model).await {
            Ok(cache) => run_on(&llm, &cache, &clock, &settings, request, step).await,
            Err(error) => {
                let path = request.cache.dir.join(FILE_NAME);
                warnings.push(format!(
                    "the result cache {} {error}; running without it",
                    path.display()
                ));
                let settings = CheckSettings {
                    cache_enabled: false,
                    ..settings
                };
                run_on(&llm, &NoCache, &clock, &settings, request, step).await
            }
        }
    } else {
        run_on(&llm, &NoCache, &clock, &settings, request, step).await
    };
    let outcome = checked.map_err(|failure| failure_error(&failure, request))?;
    Ok(CheckResult {
        findings: outcome.findings,
        calls: outcome.calls,
        cache_hits: outcome.cache_hits,
        unchecked: outcome.unchecked,
        per_pair: outcome.per_pair,
        warnings,
    })
}

async fn run_on<C: VerdictCache>(
    llm: &OpenAiClient,
    cache: &C,
    clock: &SystemClock,
    settings: &CheckSettings,
    request: &CheckRequest,
    step: &mut dyn FnMut(&str, &str),
) -> Result<CheckOutcome, CheckFailure> {
    let ports = CheckPorts { llm, cache, clock };
    check_pairs(&ports, settings, &request.pairs, step).await
}

fn failure_error(failure: &CheckFailure, request: &CheckRequest) -> CheckError {
    let url = &request.llm.url;
    match failure {
        CheckFailure::Unreachable => CheckError {
            text: format!("cannot reach the LLM server at {url}"),
            hint: "start the server, or set settings.llm_url (--llm-url) to its address".to_owned(),
        },
        CheckFailure::UnknownModel { available } => CheckError {
            text: format!("the LLM server at {url} has no model {}", request.llm.model),
            hint: format!(
                "pick one of: {} (settings.model, --model)",
                available.join(", ")
            ),
        },
    }
}

fn setup_error(text: &str) -> CheckError {
    CheckError {
        text: text.to_owned(),
        hint: "check settings.llm_url, settings.temperature and the machine's TLS setup".to_owned(),
    }
}
