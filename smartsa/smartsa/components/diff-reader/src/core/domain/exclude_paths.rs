use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use super::diff_failure::DiffFailure;

/// The globs of `settings.exclude_paths`, compiled once.
#[derive(Debug, Clone)]
pub struct ExcludePaths {
    set: GlobSet,
}

impl ExcludePaths {
    /// Compiles `globs`; `*` stays in one folder and `**` crosses folders.
    ///
    /// # Errors
    ///
    /// The first glob that does not compile, under its key
    /// `settings.exclude_paths[i]`.
    pub fn compile(globs: &[String]) -> Result<Self, DiffFailure> {
        let mut builder = GlobSetBuilder::new();
        for (index, glob) in globs.iter().enumerate() {
            let compiled = GlobBuilder::new(glob)
                .literal_separator(true)
                .build()
                .map_err(|error| {
                    DiffFailure::bad_exclude(
                        &format!("settings.exclude_paths[{index}]"),
                        &error.kind().to_string(),
                    )
                })?;
            builder.add(compiled);
        }
        let set = builder.build().map_err(|error| {
            DiffFailure::bad_exclude("settings.exclude_paths", &error.to_string())
        })?;
        Ok(Self { set })
    }

    /// Whether the repository-relative `path` matches one glob.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        self.set.is_match(path)
    }
}

#[cfg(test)]
#[path = "exclude_paths_test.rs"]
mod exclude_paths_test;
