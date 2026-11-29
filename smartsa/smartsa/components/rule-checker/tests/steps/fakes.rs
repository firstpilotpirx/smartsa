//! In-memory stand-ins for the model server, the result cache and the clock.
#![allow(
    clippy::unused_async_trait_impl,
    reason = "the fakes answer at once; the ports are async"
)]

use std::collections::{HashMap, VecDeque};
use std::pin::Pin;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll};

use rule_checker::core::application::clock::Clock;
use rule_checker::core::application::llm_client::LlmClient;
use rule_checker::core::application::verdict_cache::VerdictCache;
use rule_checker::core::domain::answer::Answer;
use rule_checker::core::domain::cache_key::CacheKey;
use rule_checker::core::domain::call_error::CallError;
use rule_checker::core::domain::prompt::Prompt;

/// The model id the fake server serves.
pub const MODEL: &str = "qwen2.5-coder-14b-instruct-mlx";
/// The file line and quote a violating answer names.
pub const VIOLATION_LINE: u32 = 41;
pub const VIOLATION_QUOTE: &str = "count = 0;";

/// One scripted reply of the fake model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Reply {
    Violation,
    #[default]
    NoViolation,
    /// Plain text with no JSON object.
    Unreadable,
    ServerError,
}

/// A model server that replies from a script, then with its default reply.
/// A violating answer's reason is `answer <n>`, n the call's number.
#[derive(Debug, Default)]
pub struct FakeModel {
    pub script: Mutex<VecDeque<Reply>>,
    pub default: Reply,
    /// How many times each call yields before it answers.
    pub yields: usize,
    /// Later calls yield fewer times, so calls end in reverse order.
    pub reverse_finish: bool,
    pub asked: AtomicUsize,
    open: AtomicUsize,
    pub max_open: AtomicUsize,
    /// The quote of a violating answer, in place of [`VIOLATION_QUOTE`].
    pub quote: Option<String>,
    /// Every prompt the model received, in call order.
    pub prompts: Mutex<Vec<String>>,
}

impl FakeModel {
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }

    /// The prompt of the last call.
    pub fn last_prompt(&self) -> String {
        self.prompts
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("the model was asked")
    }
}

impl LlmClient for FakeModel {
    async fn ask(&self, prompt: &Prompt) -> Result<Answer, CallError> {
        self.prompts
            .lock()
            .unwrap()
            .push(prompt.as_str().to_owned());
        let number = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        let open = self.open.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_open.fetch_max(open, Ordering::SeqCst);
        let yields = if self.reverse_finish {
            self.yields * 10usize.saturating_sub(number)
        } else {
            self.yields
        };
        for _ in 0..yields {
            YieldOnce(false).await;
        }
        self.open.fetch_sub(1, Ordering::SeqCst);
        let reply = self
            .script
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(self.default);
        match reply {
            Reply::Violation => Ok(Answer {
                violation: true,
                line: Some(VIOLATION_LINE),
                quote: Some(
                    self.quote
                        .clone()
                        .unwrap_or_else(|| VIOLATION_QUOTE.to_owned()),
                ),
                reason: Some(format!("answer {number}")),
                piece: None,
            }),
            Reply::NoViolation => Ok(Answer::default()),
            Reply::Unreadable => Err(CallError::Unreadable),
            Reply::ServerError => Err(CallError::Retryable),
        }
    }

    async fn models(&self) -> Result<Option<Vec<String>>, CallError> {
        Ok(Some(vec![MODEL.to_owned()]))
    }
}

/// A future that is pending once, so other calls get a turn.
struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// A result cache in memory: each row keeps its answer and when it was last used.
#[derive(Debug, Default)]
pub struct MemoryCache {
    pub rows: Mutex<HashMap<String, (Answer, u64)>>,
    pub puts: AtomicUsize,
}

impl MemoryCache {
    pub fn puts(&self) -> usize {
        self.puts.load(Ordering::SeqCst)
    }

    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.rows.lock().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    }
}

impl VerdictCache for MemoryCache {
    async fn get(&self, key: &CacheKey, now: u64) -> Option<Answer> {
        let mut rows = self.rows.lock().unwrap();
        let row = rows.get_mut(key.as_str())?;
        row.1 = now;
        Some(row.0.clone())
    }

    async fn put(&self, key: &CacheKey, _rule_id: &str, answer: &Answer, now: u64) {
        self.puts.fetch_add(1, Ordering::SeqCst);
        self.rows
            .lock()
            .unwrap()
            .insert(key.as_str().to_owned(), (answer.clone(), now));
    }

    async fn prune(&self, older_than: u64) {
        self.rows
            .lock()
            .unwrap()
            .retain(|_, (_, used_at)| *used_at >= older_than);
    }
}

/// A clock that stands still.
#[derive(Debug, Default)]
pub struct FixedClock;

/// The fixed clock's time, Unix seconds.
pub const NOW: u64 = 1_800_000_000;

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        NOW
    }

    fn millis(&self) -> u64 {
        0
    }
}
