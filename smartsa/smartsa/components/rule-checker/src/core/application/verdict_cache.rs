use crate::core::domain::answer::Answer;
use crate::core::domain::cache_key::CacheKey;

/// The port to the result cache. A store that fails keeps quiet: the run goes
/// on as if the entry were missing.
pub trait VerdictCache {
    /// The kept answer of `key`, marking it used at `now`.
    fn get(&self, key: &CacheKey, now: u64) -> impl Future<Output = Option<Answer>>;

    /// Keeps `answer` of the rule `rule_id` under `key`, used at `now`.
    fn put(
        &self,
        key: &CacheKey,
        rule_id: &str,
        answer: &Answer,
        now: u64,
    ) -> impl Future<Output = ()>;

    /// Removes every entry last used before `older_than`.
    fn prune(&self, older_than: u64) -> impl Future<Output = ()>;
}

/// A cache that keeps nothing: used when the cache is off or cannot be opened.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoCache;

impl VerdictCache for NoCache {
    fn get(&self, _key: &CacheKey, _now: u64) -> impl Future<Output = Option<Answer>> {
        std::future::ready(None)
    }

    fn put(
        &self,
        _key: &CacheKey,
        _rule_id: &str,
        _answer: &Answer,
        _now: u64,
    ) -> impl Future<Output = ()> {
        std::future::ready(())
    }

    fn prune(&self, _older_than: u64) -> impl Future<Output = ()> {
        std::future::ready(())
    }
}
