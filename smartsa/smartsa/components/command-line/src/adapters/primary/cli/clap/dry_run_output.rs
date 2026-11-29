use owo_colors::{OwoColorize, Style};

use crate::core::domain::dry_run_listing::{
    DryRunListing, ListedPair, ListedPairing, ListingCounts,
};

/// The indent of a pair line under its file path.
const INDENT: &str = "   ";
/// The space between two columns of a pair line.
const GAP: &str = "  ";
/// The space between two counts of the summary line.
const SEPARATOR: &str = " · ";

/// The widths of the padded columns, over the whole listing.
#[derive(Default)]
struct Widths {
    range: usize,
    scope: usize,
    name: usize,
    rule_id: usize,
}

/// Paints text with a style, or leaves it plain when colour is off.
#[derive(Clone, Copy)]
struct Paint {
    color: bool,
}

impl Paint {
    fn apply(self, text: &str, style: Style) -> String {
        if self.color {
            text.style(style).to_string()
        } else {
            text.to_owned()
        }
    }
}

/// The dry run listing as the user reads it: the header with the mode, the
/// pairs under each file path with columns padded across the listing, the
/// summary line. With `color`: the header magenta bold, the file path cyan
/// bold, the line range and scope dim, the piece name bold, the rule id
/// magenta, the rule name plain, the summary numbers bold and its words dim.
/// A two-file pair is followed by its dim `↳ pair` line, or its line ends
/// with a dim `(no pair: …)` mark.
#[must_use]
pub fn dry_run_text(listing: &DryRunListing, color: bool) -> String {
    let paint = Paint { color };
    let widths = widths(listing);
    let header = format!("dry run: {}", listing.mode);
    let mut text = paint.apply(&header, Style::new().magenta().bold());
    text.push_str("\n\n");
    for file in &listing.files {
        text.push_str(&paint.apply(&file.path, Style::new().cyan().bold()));
        text.push('\n');
        for pair in &file.pairs {
            text.push_str(&pair_line(pair, &widths, paint));
            text.push('\n');
            if let Some(ListedPairing::Pair { path, range, name }) = &pair.pairing {
                let line = format!("↳ pair {path}{GAP}{range}{GAP}{name}");
                text.push_str(INDENT);
                text.push_str(GAP);
                text.push_str(&paint.apply(&line, Style::new().dimmed()));
                text.push('\n');
            }
        }
    }
    if !listing.files.is_empty() {
        text.push('\n');
    }
    text.push_str(&summary(listing.counts, paint));
    text.push('\n');
    text
}

fn widths(listing: &DryRunListing) -> Widths {
    listing
        .files
        .iter()
        .flat_map(|file| &file.pairs)
        .fold(Widths::default(), |w, pair| Widths {
            range: w.range.max(pair.range.len()),
            scope: w.scope.max(pair.scope.as_str().len()),
            name: w.name.max(pair.name.chars().count()),
            rule_id: w.rule_id.max(pair.rule_id.chars().count()),
        })
}

/// One pair line; each column is padded as plain text, then painted.
fn pair_line(pair: &ListedPair, widths: &Widths, paint: Paint) -> String {
    let dim = Style::new().dimmed();
    let range = format!("{:>w$}", pair.range, w = widths.range);
    let scope = format!("{:<w$}", pair.scope.as_str(), w = widths.scope);
    let name = format!("{:<w$}", pair.name, w = widths.name);
    let rule_id = format!("{:<w$}", pair.rule_id, w = widths.rule_id);
    let mark = match &pair.pairing {
        Some(ListedPairing::Missing(why)) => {
            paint.apply(&format!("{GAP}(no pair: {})", why.text()), dim)
        }
        _ if pair.short => paint.apply(&format!("{GAP}(short form)"), dim),
        _ => String::new(),
    };
    [
        INDENT.to_owned(),
        paint.apply(&range, dim),
        GAP.to_owned(),
        paint.apply(&scope, dim),
        GAP.to_owned(),
        paint.apply(&name, Style::new().bold()),
        GAP.to_owned(),
        paint.apply(&rule_id, Style::new().magenta()),
        GAP.to_owned(),
        pair.rule_name.clone(),
        mark,
    ]
    .concat()
}

fn summary(counts: ListingCounts, paint: Paint) -> String {
    let parts = [
        counted(counts.pairs, "pair", paint),
        counted(counts.model_calls, "model call", paint),
        counted(counts.pieces, "piece", paint),
        counted(counts.files, "file", paint),
    ];
    parts.join(&paint.apply(SEPARATOR, Style::new().dimmed()))
}

/// `1 pair`, `2 pairs`, `0 pairs`: the number bold, the word dim.
fn counted<T: std::fmt::Display + PartialEq + From<u8> + Copy>(
    count: T,
    word: &str,
    paint: Paint,
) -> String {
    let words = if count == T::from(1) {
        format!(" {word}")
    } else {
        format!(" {word}s")
    };
    format!(
        "{}{}",
        paint.apply(&count.to_string(), Style::new().bold()),
        paint.apply(&words, Style::new().dimmed())
    )
}

#[cfg(test)]
#[path = "dry_run_output_test.rs"]
mod dry_run_output_test;
