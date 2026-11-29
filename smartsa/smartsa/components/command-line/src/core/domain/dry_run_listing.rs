use super::pair::Pair;
use super::pairing::{NoPair, Pairing};
use super::piece::Piece;
use super::scope::Scope;

/// What a dry run lists: the mode, the pairs grouped by file and the counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DryRunListing {
    /// The mode text, e.g. `the last commit`.
    pub mode: String,
    /// The files with at least one pair, in path order.
    pub files: Vec<ListedFile>,
    pub counts: ListingCounts,
}

/// One file of the listing and its pairs, in listing order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedFile {
    pub path: String,
    pub pairs: Vec<ListedPair>,
}

/// One line of the listing: a piece and the rule paired with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPair {
    /// `12-30`, or one number for a one-line piece.
    pub range: String,
    pub scope: Scope,
    pub name: String,
    pub rule_id: String,
    pub rule_name: String,
    /// The pair piece or why there is none, for a two-file rule.
    pub pairing: Option<ListedPairing>,
    /// The pair is of the piece's short form.
    pub short: bool,
}

/// The pair of a listed two-file pair: its pair piece, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedPairing {
    /// The pair file's path, the tested method's range and name.
    Pair {
        path: String,
        range: String,
        name: String,
    },
    Missing(NoPair),
}

/// The numbers of the summary line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListingCounts {
    pub pairs: usize,
    /// The sum of the paired rules' votes.
    pub model_calls: u64,
    /// Every piece cut, paired or not.
    pub pieces: usize,
    /// The files that gave a piece.
    pub files: usize,
}

impl DryRunListing {
    /// The listing of `pairs` over `pieces` (each pair names its piece by
    /// index; pairs of one piece come in rule file order).
    #[must_use]
    pub fn new(mode: String, pieces: &[Piece], pairs: &[Pair]) -> Self {
        let mut paired: Vec<(&Piece, &Pair)> = pairs
            .iter()
            .filter_map(|pair| pieces.get(pair.piece).map(|piece| (piece, pair)))
            .collect();
        // A stable sort: the pairs of one piece keep their rule file order.
        paired.sort_by(|(a, _), (b, _)| {
            (&a.path, a.first_line, a.scope).cmp(&(&b.path, b.first_line, b.scope))
        });
        let mut files: Vec<ListedFile> = Vec::new();
        for (piece, pair) in paired {
            let line = listed_pair(piece, pair);
            match files.last_mut() {
                Some(file) if file.path == piece.path => file.pairs.push(line),
                _ => files.push(ListedFile {
                    path: piece.path.clone(),
                    pairs: vec![line],
                }),
            }
        }
        // A package piece's path is its folder, ending in `/`: no file.
        let mut paths: Vec<&str> = pieces
            .iter()
            .map(|piece| piece.path.as_str())
            .filter(|path| !path.ends_with('/'))
            .collect();
        paths.sort_unstable();
        paths.dedup();
        let checked = || pairs.iter().filter(|pair| pair.is_checked());
        let counts = ListingCounts {
            pairs: checked().count(),
            model_calls: checked().map(|pair| u64::from(pair.votes)).sum(),
            pieces: pieces.len(),
            files: paths.len(),
        };
        Self {
            mode,
            files,
            counts,
        }
    }
}

/// `12-30`, or one number for a one-line piece.
fn range_of(piece: &Piece) -> String {
    if piece.first_line == piece.last_line {
        piece.first_line.to_string()
    } else {
        format!("{}-{}", piece.first_line, piece.last_line)
    }
}

fn listed_pair(piece: &Piece, pair: &Pair) -> ListedPair {
    ListedPair {
        range: range_of(piece),
        scope: piece.scope,
        name: piece.name.clone(),
        rule_id: pair.rule_id.clone(),
        rule_name: pair.rule_name.clone(),
        pairing: pair.pairing.as_ref().map(|pairing| match pairing {
            Pairing::Found(tested) => ListedPairing::Pair {
                path: tested.path.clone(),
                range: range_of(tested),
                name: tested.name.clone(),
            },
            Pairing::Missing(why) => ListedPairing::Missing(*why),
        }),
        short: pair.short,
    }
}

#[cfg(test)]
#[path = "dry_run_listing_test.rs"]
mod dry_run_listing_test;
