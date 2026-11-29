use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::ArgAction;

use super::color_arg::ColorArg;
use super::fail_on_arg::FailOnArg;
use super::format_arg::FormatArg;
use super::range_parser::parse_range;
use crate::core::application::chosen_mode::ChosenMode;
use crate::core::application::named_setting::NamedSetting;
use crate::core::application::run_command::RunCommand;
use crate::core::domain::mode::Mode;

const MODE: &str = "Mode (one at most; none = the branch against settings.base)";
const SETTINGS: &str = "Settings";
const RULES: &str = "Rules";
const OUTPUT: &str = "Output";
const STDIN_PATH: &str = "-";
const HELP: &str = include_str!("help.txt");

/// The smartsa command line, as clap parses it.
#[derive(Debug, Clone, clap::Parser)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is one independent command-line switch"
)]
#[command(
    name = "smartsa",
    bin_name = "smartsa",
    version,
    about = "Smart Static Analyzer: asks an LLM one yes/no question per rule about changed code",
    disable_help_flag = true,
    disable_version_flag = true,
    // clap aligns each heading on its own; the agreed help aligns them all.
    override_help = HELP,
    group = clap::ArgGroup::new("mode").multiple(false)
)]
pub struct Cli {
    /// Check the branch against the point where it left <REF>
    #[arg(long, value_name = "REF", group = "mode", help_heading = MODE)]
    base: Option<String>,
    /// Check the diff between two refs
    #[arg(long, value_name = "A..B", group = "mode", help_heading = MODE, value_parser = parse_range)]
    range: Option<(String, String)>,
    /// Check staged and unstaged changes against HEAD
    #[arg(long, group = "mode", help_heading = MODE)]
    uncommitted: bool,
    /// Check only staged changes
    #[arg(long, group = "mode", help_heading = MODE)]
    staged: bool,
    /// Check only unstaged changes
    #[arg(long, group = "mode", help_heading = MODE)]
    unstaged: bool,
    /// Check HEAD against its parent
    #[arg(long, group = "mode", help_heading = MODE)]
    last_commit: bool,
    /// Check a ready unified diff; - reads stdin
    #[arg(long, value_name = "PATH", group = "mode", help_heading = MODE)]
    diff_file: Option<String>,
    /// Check every file of the repository
    #[arg(long, group = "mode", help_heading = MODE)]
    all: bool,

    /// Settings file; else `SMARTSA_CONFIG`, else `./smartsa.yaml`
    #[arg(short = 'c', long, value_name = "PATH", help_heading = SETTINGS)]
    config: Option<String>,
    /// Set any key, e.g. settings.parallel=4 (repeat)
    #[arg(long = "set", value_name = "KEY=VALUE", help_heading = SETTINGS)]
    sets: Vec<String>,
    /// LLM model name
    #[arg(long, value_name = "NAME", help_heading = SETTINGS)]
    model: Option<String>,
    /// LLM temperature
    #[arg(long, value_name = "T", help_heading = SETTINGS, value_parser = number_text)]
    temperature: Option<String>,
    /// Skip files matching the glob (repeat)
    #[arg(long, value_name = "GLOB", help_heading = SETTINGS)]
    exclude: Vec<String>,
    /// Report findings on changed lines only
    #[arg(long, help_heading = SETTINGS)]
    only_changed_lines: bool,
    /// OpenAI-compatible LLM server
    #[arg(long, value_name = "URL", help_heading = SETTINGS)]
    llm_url: Option<String>,
    /// Timeout of one LLM call
    #[arg(long, value_name = "SECS", help_heading = SETTINGS)]
    llm_timeout: Option<u32>,
    /// Retries of a failed LLM call
    #[arg(long, value_name = "N", help_heading = SETTINGS)]
    llm_retries: Option<u32>,
    /// LLM calls at once
    #[arg(short = 'j', long, value_name = "N", help_heading = SETTINGS)]
    parallel: Option<u32>,
    /// Exit 1 at this severity [error, warning, hint, never]
    #[arg(long, value_name = "LEVEL", help_heading = SETTINGS, hide_possible_values = true)]
    fail_on: Option<FailOnArg>,
    /// Colour the output [auto, always, never]
    #[arg(long, value_name = "WHEN", help_heading = SETTINGS, hide_possible_values = true)]
    color: Option<ColorArg>,
    /// Same as --color never
    #[arg(long, help_heading = SETTINGS)]
    no_color: bool,
    /// Do not use the result cache
    #[arg(long, help_heading = SETTINGS)]
    no_cache: bool,
    /// Folder of the result cache
    #[arg(long, value_name = "PATH", help_heading = SETTINGS)]
    cache_dir: Option<String>,
    /// Do not write the run stats
    #[arg(long, help_heading = SETTINGS)]
    no_stats: bool,

    /// Read rule files from this folder or file (repeat)
    #[arg(long = "rule-path", value_name = "PATH", help_heading = RULES)]
    rule_paths: Vec<String>,
    /// Run only the rules of this id or prefix (repeat)
    #[arg(long = "rule", value_name = "ID", help_heading = RULES)]
    rules: Vec<String>,
    /// Turn off the rules of this id or prefix for this run (repeat)
    #[arg(long = "skip-rule", value_name = "ID", help_heading = RULES)]
    skip_rules: Vec<String>,

    /// Print the merged settings with the layer of each value
    #[arg(long, help_heading = OUTPUT)]
    print_config: bool,
    /// List the piece + rule pairs, ask nothing
    #[arg(long, help_heading = OUTPUT)]
    dry_run: bool,
    /// Print only the summary line
    #[arg(short = 'q', long, help_heading = OUTPUT)]
    quiet: bool,
    /// Also print call times and cache hits
    #[arg(short = 'v', long, help_heading = OUTPUT)]
    verbose: bool,
    /// Report format [text]
    #[arg(long, value_name = "FORMAT", help_heading = OUTPUT, hide_possible_values = true)]
    format: Option<FormatArg>,
    /// Print help
    #[arg(short = 'h', long, action = ArgAction::Help, help_heading = OUTPUT)]
    help: Option<bool>,
    /// Print version
    #[arg(short = 'V', long, action = ArgAction::Version, help_heading = OUTPUT)]
    version: Option<bool>,
}

impl Cli {
    /// The run this command line asks for, in `cwd` with `env`.
    ///
    /// A named settings option becomes a settings value with its YAML text
    /// (strings double-quoted); `--base` is both the mode and `settings.base`.
    #[must_use]
    pub fn to_command(&self, cwd: PathBuf, env: BTreeMap<String, String>) -> RunCommand {
        RunCommand {
            mode: self.mode(),
            config: self.config.clone(),
            settings: self.settings(),
            sets: self.sets.clone(),
            skip_rules: self.skip_rules.clone(),
            print_config: self.print_config,
            dry_run: self.dry_run,
            quiet: self.quiet,
            verbose: self.verbose,
            cwd,
            env,
            ..RunCommand::default()
        }
    }

    fn mode(&self) -> Option<ChosenMode> {
        let chosen = |mode: Mode, flag: &str| {
            Some(ChosenMode {
                mode,
                flag: flag.to_owned(),
            })
        };
        if let Some(base) = &self.base {
            return chosen(Mode::Base { base: base.clone() }, "--base");
        }
        if let Some((from, to)) = &self.range {
            let range = Mode::Range {
                from: from.clone(),
                to: to.clone(),
            };
            return chosen(range, "--range");
        }
        if let Some(path) = &self.diff_file {
            let mode = if path == STDIN_PATH {
                Mode::Stdin
            } else {
                Mode::DiffFile { path: path.clone() }
            };
            return chosen(mode, "--diff-file");
        }
        let switches = [
            (self.uncommitted, Mode::Uncommitted, "--uncommitted"),
            (self.staged, Mode::Staged, "--staged"),
            (self.unstaged, Mode::Unstaged, "--unstaged"),
            (self.last_commit, Mode::LastCommit, "--last-commit"),
            (self.all, Mode::All, "--all"),
        ];
        switches
            .into_iter()
            .find(|(on, _, _)| *on)
            .and_then(|(_, mode, flag)| chosen(mode, flag))
    }

    fn settings(&self) -> Vec<NamedSetting> {
        let text = |value: &Option<String>| value.as_deref().map(quoted);
        let number = |value: Option<u32>| value.map(|n| n.to_string());
        let switch = |on: bool, value: &str| on.then(|| value.to_owned());
        let named = [
            ("--base", "settings.base", text(&self.base)),
            ("--model", "settings.model", text(&self.model)),
            (
                "--temperature",
                "settings.temperature",
                self.temperature.clone(),
            ),
            ("--exclude", "settings.exclude_paths", list(&self.exclude)),
            (
                "--only-changed-lines",
                "settings.only_changed_lines",
                switch(self.only_changed_lines, "true"),
            ),
            ("--llm-url", "settings.llm_url", text(&self.llm_url)),
            (
                "--llm-timeout",
                "settings.llm_timeout_seconds",
                number(self.llm_timeout),
            ),
            (
                "--llm-retries",
                "settings.llm_retries",
                number(self.llm_retries),
            ),
            ("--parallel", "settings.parallel", number(self.parallel)),
            (
                "--fail-on",
                "settings.fail_on",
                self.fail_on
                    .map(|level| level.to_fail_on().as_str().to_owned()),
            ),
            (
                "--color",
                "settings.color",
                self.color
                    .map(|when| when.to_color_choice().as_str().to_owned()),
            ),
            (
                "--no-color",
                "settings.color",
                switch(self.no_color, "never"),
            ),
            (
                "--no-cache",
                "settings.cache",
                switch(self.no_cache, "false"),
            ),
            ("--cache-dir", "settings.cache_dir", text(&self.cache_dir)),
            (
                "--no-stats",
                "settings.stats",
                switch(self.no_stats, "false"),
            ),
            ("--rule-path", "settings.rule_paths", list(&self.rule_paths)),
            ("--rule", "settings.rules", list(&self.rules)),
        ];
        named
            .into_iter()
            .filter_map(|(flag, key, value)| {
                value.map(|value| NamedSetting {
                    flag: flag.to_owned(),
                    key: key.to_owned(),
                    value,
                })
            })
            .collect()
    }
}

/// A string as a double-quoted YAML scalar, so it stays a string.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A repeated option as a YAML list of quoted strings; `None` when not given.
fn list(values: &[String]) -> Option<String> {
    (!values.is_empty()).then(|| {
        let items: Vec<String> = values.iter().map(|value| quoted(value)).collect();
        format!("[{}]", items.join(", "))
    })
}

/// Accepts a decimal number and keeps its text.
fn number_text(text: &str) -> Result<String, String> {
    text.parse::<f64>()
        .map(|_| text.to_owned())
        .map_err(|_| "write a number, e.g. 0.2".to_owned())
}

#[cfg(test)]
#[path = "cli_test.rs"]
mod cli_test;
