use crate::core::application::loaded::Loaded;
use crate::core::domain::color_choice::ColorChoice;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::key_path::KeyPath;

const BASE_KEY: [&str; 2] = ["settings", "base"];

/// The merged settings, as another component reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedSettings {
    loaded: Loaded,
}

impl MergedSettings {
    #[must_use]
    pub fn new(loaded: Loaded) -> Self {
        Self { loaded }
    }

    /// The `--print-config` view, `mode_line` and its origin first.
    #[must_use]
    pub fn print(&self, mode_line: &str, mode_origin: &str) -> String {
        self.loaded.print(mode_line, mode_origin)
    }

    /// `settings.base` and the origin text of its layer.
    #[must_use]
    pub fn base(&self) -> (String, String) {
        let key = BASE_KEY
            .iter()
            .fold(KeyPath::root(), |path, segment| path.key(segment));
        let origin = self
            .loaded
            .origin_of(&key)
            .map(ToString::to_string)
            .unwrap_or_default();
        (self.loaded.config.settings.base.clone(), origin)
    }

    #[must_use]
    pub fn fail_on(&self) -> FailOn {
        self.loaded.config.settings.fail_on
    }

    #[must_use]
    pub fn color(&self) -> ColorChoice {
        self.loaded.config.settings.color
    }

    /// The rule ids in file order.
    #[must_use]
    pub fn rule_ids(&self) -> Vec<String> {
        self.loaded.config.rule_ids()
    }
}
