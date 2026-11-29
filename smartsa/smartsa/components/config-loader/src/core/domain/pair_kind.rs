use super::text_enum::text_enum;

text_enum! {
    /// The second piece a two-file rule gives the model with its main piece.
    PairKind { TestedCode => "tested_code" }
}

#[cfg(test)]
#[path = "pair_kind_test.rs"]
mod pair_kind_test;
