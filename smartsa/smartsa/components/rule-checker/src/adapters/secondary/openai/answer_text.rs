use serde::Deserialize;

use crate::core::domain::answer::Answer;
use crate::core::domain::call_error::CallError;

/// The answer object as the model writes it.
#[derive(Deserialize)]
struct WireAnswer {
    violation: bool,
    #[serde(default)]
    line: Option<u32>,
    #[serde(default)]
    quote: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    /// Any JSON value: only a number or a numeric string names a piece.
    #[serde(default)]
    piece: Option<serde_json::Value>,
}

/// The piece number a `piece` value names; `None` for any other value.
fn piece_number(value: Option<&serde_json::Value>) -> Option<u32> {
    match value? {
        serde_json::Value::Number(number) => number.as_u64().and_then(|n| u32::try_from(n).ok()),
        serde_json::Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

/// Reads the model's answer text: a JSON object, maybe in a code fence or
/// surrounded by other text.
///
/// # Errors
///
/// [`CallError::Unreadable`] when the text holds no readable answer object.
pub fn read_answer(content: &str) -> Result<Answer, CallError> {
    let object = object_text(content).ok_or(CallError::Unreadable)?;
    let wire: WireAnswer = serde_json::from_str(object).map_err(|_| CallError::Unreadable)?;
    Ok(Answer {
        violation: wire.violation,
        line: wire.line,
        quote: wire.quote,
        reason: wire.reason,
        piece: piece_number(wire.piece.as_ref()),
    })
}

/// The text from the first `{` to the last `}`, inside a code fence when
/// there is one.
fn object_text(content: &str) -> Option<&str> {
    let inner = fenced(content).unwrap_or(content);
    let start = inner.find('{')?;
    let end = inner.rfind('}')?;
    inner.get(start..=end)
}

/// The text inside the first markdown code fence, without its language tag.
fn fenced(content: &str) -> Option<&str> {
    let start = content.find("```")?;
    let after = content.get(start + 3..)?;
    let after = after.strip_prefix("json").unwrap_or(after);
    let end = after.find("```")?;
    after.get(..end)
}

#[cfg(test)]
#[path = "answer_text_test.rs"]
mod answer_text_test;
