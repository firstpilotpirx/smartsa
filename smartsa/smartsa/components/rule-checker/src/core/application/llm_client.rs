use crate::core::domain::answer::Answer;
use crate::core::domain::call_error::CallError;
use crate::core::domain::prompt::Prompt;

/// The port to the model server.
pub trait LlmClient {
    /// Asks the model once and reads its answer.
    fn ask(&self, prompt: &Prompt) -> impl Future<Output = Result<Answer, CallError>>;

    /// The model ids the server serves; `None` when it has no model list.
    fn models(&self) -> impl Future<Output = Result<Option<Vec<String>>, CallError>>;
}
