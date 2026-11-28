/// How much the report shows: the summary only, the normal report, or the
/// normal report plus every model call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verbosity {
    Quiet,
    #[default]
    Normal,
    Verbose,
}
