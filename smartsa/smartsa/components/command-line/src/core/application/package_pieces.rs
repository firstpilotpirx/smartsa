use std::collections::BTreeSet;
use std::path::Path;

use super::code_cutting::CodeCutting;
use super::working_tree::WorkingTree;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::mode::Mode;
use crate::core::domain::piece::Piece;

/// What the package pieces of a run are built from.
pub struct PackageSources<'a> {
    pub cwd: &'a Path,
    pub mode: &'a Mode,
    /// The changed files of the run, excluded files already left out.
    pub files: &'a [ChangedFile],
    /// The deleted paths of the run, excluded paths already left out.
    pub deleted: &'a [String],
    pub exclude_paths: &'a [String],
}

/// Use case step: one package piece per folder and code language that a
/// changed, added, deleted or renamed file (both its paths) of the run
/// touches, built from the code files of that language directly in the
/// folder as the working tree holds them, excluded files left out.
#[must_use]
pub fn package_pieces(
    sources: &PackageSources<'_>,
    cutting: &dyn CodeCutting,
    tree: &dyn WorkingTree,
) -> Vec<Piece> {
    groups(sources, cutting)
        .into_iter()
        .filter_map(|(folder, language)| {
            let files = folder_files(&folder, &language, sources, cutting, tree);
            if files.is_empty() {
                return None;
            }
            cutting.package_piece(&folder, &files)
        })
        .collect()
}

/// The (folder, code language) pairs the run touches, sorted.
fn groups(sources: &PackageSources<'_>, cutting: &dyn CodeCutting) -> BTreeSet<(String, String)> {
    let paths = sources
        .files
        .iter()
        .flat_map(|file| std::iter::once(&file.path).chain(file.old_path.as_ref()))
        .chain(sources.deleted.iter());
    paths
        .filter_map(|path| {
            cutting
                .code_language(path)
                .map(|language| (folder_of(path).to_owned(), language))
        })
        .collect()
}

/// The code files of `language` directly in `folder`: a file of the run
/// with its text, any other listed file read from the working tree.
fn folder_files(
    folder: &str,
    language: &str,
    sources: &PackageSources<'_>,
    cutting: &dyn CodeCutting,
    tree: &dyn WorkingTree,
) -> Vec<ChangedFile> {
    tree.list(sources.cwd, sources.mode, folder, sources.exclude_paths)
        .into_iter()
        .filter(|path| cutting.code_language(path).as_deref() == Some(language))
        .filter_map(|path| {
            if let Some(file) = sources.files.iter().find(|file| file.path == path) {
                return Some(file.clone());
            }
            tree.read(sources.cwd, sources.mode, &path)
                .map(|text| ChangedFile {
                    path,
                    text,
                    ..ChangedFile::default()
                })
        })
        .collect()
}

/// The folder of a repository-relative path; empty for the top folder.
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

#[cfg(test)]
#[path = "package_pieces_test.rs"]
mod package_pieces_test;
