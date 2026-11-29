use super::language::Language;

const DIR: &str = "{dir}";
const STEM: &str = "{stem}";
const EXT: &str = "{ext}";

/// The candidate pair files of the test file `path`, in order: `patterns`
/// when given (with `{dir}`, `{stem}` and `{ext}`), else the language's
/// built-in conventions. A file without the test form of its language has
/// none, except in Rust; a candidate above the repository root is dropped.
#[must_use]
pub fn pair_candidates(path: &str, language: Language, patterns: Option<&[String]>) -> Vec<String> {
    let parts = TestPath::of(path);
    let Some(stem) = language.test_stem(parts.base) else {
        return Vec::new();
    };
    let raw = match patterns {
        Some(patterns) => patterns
            .iter()
            .map(|pattern| {
                pattern
                    .replace(DIR, parts.dir)
                    .replace(STEM, stem)
                    .replace(EXT, parts.ext)
            })
            .collect(),
        None => built_in(path, language, &parts, stem),
    };
    let mut candidates: Vec<String> = Vec::new();
    for candidate in raw.iter().filter_map(|text| folded(text)) {
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    }
    candidates
}

/// The folder, base name without extension and extension of a path.
struct TestPath<'a> {
    dir: &'a str,
    base: &'a str,
    ext: &'a str,
}

impl<'a> TestPath<'a> {
    fn of(path: &'a str) -> Self {
        let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
        let (base, ext) = name.rsplit_once('.').unwrap_or((name, ""));
        Self { dir, base, ext }
    }
}

/// The built-in candidates of the code-pieces spec, not yet folded.
fn built_in(path: &str, language: Language, parts: &TestPath<'_>, stem: &str) -> Vec<String> {
    let dir = parts.dir;
    let parent = test_folder_parent(language, dir);
    match language {
        Language::Java => {
            let same = join(dir, &format!("{stem}.java"));
            let main = main_sources(&same);
            [Some(same), main].into_iter().flatten().collect()
        }
        Language::Go => vec![join(dir, &format!("{stem}.go"))],
        Language::Python => {
            let file = format!("{stem}.py");
            let same = join(dir, &file);
            let up = parent.map(|parent| join(parent, &file));
            let src = format!("src/{}", up.as_deref().unwrap_or(&same));
            [Some(same), up, Some(src)].into_iter().flatten().collect()
        }
        Language::TypeScript | Language::Tsx => {
            let files = [format!("{stem}.ts"), format!("{stem}.tsx")];
            let mut found: Vec<String> = files.iter().map(|file| join(dir, file)).collect();
            if let Some(parent) = parent {
                found.extend(files.iter().map(|file| join(parent, file)));
            }
            found
        }
        Language::Rust if stem != parts.base => {
            vec![join(dir, &format!("{stem}.rs"))]
        }
        Language::Rust => vec![path.to_owned()],
        _ => Vec::new(),
    }
}

/// The parent of `dir` when `dir` is the language's test folder.
fn test_folder_parent(language: Language, dir: &str) -> Option<&str> {
    let (parent, last) = dir.rsplit_once('/').unwrap_or(("", dir));
    language.test_folders().contains(&last).then_some(parent)
}

/// `path` with its `src/test/` part read as `src/main/`.
fn main_sources(path: &str) -> Option<String> {
    const TEST: &str = "src/test/";
    const MAIN: &str = "src/main/";
    if path.starts_with(TEST) {
        return Some(path.replacen(TEST, MAIN, 1));
    }
    let at = path.find("/src/test/")?;
    let mut text = path.to_owned();
    text.replace_range(at + 1..at + 1 + TEST.len(), MAIN);
    Some(text)
}

fn join(dir: &str, file: &str) -> String {
    format!("{dir}/{file}")
}

/// `text` with empty and `.` segments left out and `..` folded; `None` when
/// it leaves the root or names nothing.
fn folded(text: &str) -> Option<String> {
    let mut segments: Vec<&str> = Vec::new();
    for segment in text.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            name => segments.push(name),
        }
    }
    (!segments.is_empty()).then(|| segments.join("/"))
}

#[cfg(test)]
#[path = "pair_path_test.rs"]
mod pair_path_test;
