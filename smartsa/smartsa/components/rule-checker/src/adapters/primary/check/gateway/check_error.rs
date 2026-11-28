/// Why a check stopped before asking: an error text and a hint, both without
/// their `error:` and `hint:` prefixes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckError {
    pub text: String,
    pub hint: String,
}
