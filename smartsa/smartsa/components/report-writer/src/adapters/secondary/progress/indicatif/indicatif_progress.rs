use indicatif::{ProgressBar, ProgressDrawTarget, ProgressState, ProgressStyle, TermLike};

use crate::core::application::durations::summary_time;
use crate::core::application::progress::Progress;

/// The progress line of the agreed mock:
/// `⠋ checking  ██████░░░░  128/200  N01 · src/auth/login.rs  ETA 1m12s`.
const TEMPLATE: &str =
    "{spinner:.cyan} checking  {bar:10.cyan/dim}  {pos}/{len}  {msg:.dim}  ETA {eta:.dim}";
const TICKS: &str = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ";
const BAR: &str = "█░";

fn style() -> ProgressStyle {
    ProgressStyle::with_template(TEMPLATE)
        .unwrap_or_else(|_| ProgressStyle::default_bar())
        .tick_chars(TICKS)
        .progress_chars(BAR)
        .with_key(
            "eta",
            |state: &ProgressState, out: &mut dyn std::fmt::Write| {
                // A failed write only loses this frame of the bar.
                let _ = out.write_str(&summary_time(state.eta()));
            },
        )
}

/// The progress bar drawn by indicatif; drawn nowhere when the stream is
/// not a terminal.
pub struct IndicatifProgress {
    bar: ProgressBar,
}

impl IndicatifProgress {
    fn on(target: ProgressDrawTarget) -> Self {
        let bar = ProgressBar::with_draw_target(Some(0), target);
        bar.set_style(style());
        Self { bar }
    }

    /// A bar on the process's error stream, drawn only when it is a
    /// terminal.
    #[must_use]
    pub fn stderr(is_terminal: bool) -> Self {
        Self::on(if is_terminal {
            ProgressDrawTarget::stderr()
        } else {
            ProgressDrawTarget::hidden()
        })
    }

    /// A bar on `term`, drawn only when `is_terminal`.
    #[must_use]
    pub fn on_term(term: Box<dyn TermLike>, is_terminal: bool) -> Self {
        Self::on(if is_terminal {
            ProgressDrawTarget::term_like(term)
        } else {
            ProgressDrawTarget::hidden()
        })
    }
}

impl Progress for IndicatifProgress {
    fn start(&mut self, total: u64) {
        self.bar.set_length(total);
        self.bar.reset();
    }

    fn step(&mut self, rule: &str, file: &str) {
        self.bar.set_message(format!("{rule} · {file}"));
        self.bar.inc(1);
    }

    fn finish(&mut self) {
        self.bar.finish_and_clear();
    }
}
