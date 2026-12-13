use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const SKIP: [&str; 6] = [
    "__pycache__",
    ".venv",
    "venv",
    ".git",
    "mutants",
    "node_modules",
];

pub fn collect(paths: &[PathBuf], explicit: bool) -> Result<BTreeSet<PathBuf>, String> {
    let mut files = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut pending = paths.to_vec();
    while let Some(path) = pending.pop() {
        let error = |e| format!("{}: {e}", path.display());
        let real = match path.canonicalize() {
            Err(e) if !explicit && e.kind() == ErrorKind::NotFound => continue,
            result => result.map_err(error)?,
        };
        if !seen.insert(real.clone()) {
            continue;
        }
        let metadata = real.metadata().map_err(error)?;
        if metadata.is_dir() {
            if ignored(&real) {
                continue;
            }
            for entry in fs::read_dir(&real).map_err(error)? {
                let entry = entry.map_err(error)?;
                if !entry.file_type().map_err(error)?.is_symlink() {
                    pending.push(entry.path());
                }
            }
        } else if metadata.is_file() && real.extension().is_some_and(|ext| ext == "py") {
            files.insert(real);
        }
    }
    Ok(files)
}

pub fn ignored(path: &Path) -> bool {
    path.file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|name| SKIP.contains(&name))
}

pub fn line_count(source: &str) -> usize {
    let mut count = 0;
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            chars.next_if_eq(&'\n');
        }
        if chars.peek().is_none()
            || matches!(ch, '\n'..='\r' | '\u{1c}'..='\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
        {
            count += 1;
        }
    }
    count
}
