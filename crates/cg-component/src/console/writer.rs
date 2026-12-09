//! Inserts generated registration lines above explicit comment markers, ported from PHP
//! `App\Support\Linker\RegistrationWriter`.
//!
//! Matching is exact on the trimmed marker line (never substring), so doc comments mentioning
//! `make:linker` or prefix collisions like `make:linker` vs `make:linker-action` can never misfire.

use std::fs;
use std::io;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteOutcome {
    Created,
    Exists,
    MissingMarker,
}

/// Inserts `snippet` immediately before the first line whose trimmed text equals `marker`.
///
/// Copies the marker line's leading whitespace onto every non-empty line of `snippet`, preserving
/// the file's existing line endings (`\r\n` vs `\n`). If `duplicate` already appears anywhere in
/// the file, leaves the file untouched and returns [`WriteOutcome::Exists`].
///
/// # Errors
///
/// Returns an I/O error if reading or writing `path` fails.
pub fn insert_before(path: &Path, marker: &str, snippet: &str, duplicate: &str) -> io::Result<WriteOutcome> {
    let contents = fs::read_to_string(path)?;
    if contents.contains(duplicate) {
        return Ok(WriteOutcome::Exists);
    }

    let eol = if contents.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = contents.split(eol).map(str::to_owned).collect();

    let Some(index) = lines.iter().position(|line| line.trim() == marker) else {
        return Ok(WriteOutcome::MissingMarker);
    };

    let indent_len = lines[index].len() - lines[index].trim_start().len();
    let indent = lines[index][..indent_len].to_owned();

    let indented: Vec<String> = snippet
        .lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{indent}{line}")
            }
        })
        .collect();

    lines.splice(index..index, indented);
    fs::write(path, lines.join(eol))?;

    Ok(WriteOutcome::Created)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file(name: &str, contents: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("cg-writer-{name}-{nanos}.rs"));
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn inserts_above_exact_marker_and_is_idempotent() {
        let path = temp_file(
            "exact",
            "// docs mention make:linker\nfn register() {\n    // make:linker-action\n    // make:linker\n}\n",
        );

        let first = insert_before(&path, "// make:linker", "register::<Order>();", "register::<Order>()").unwrap();
        assert_eq!(first, WriteOutcome::Created);

        let second = insert_before(&path, "// make:linker", "register::<Order>();", "register::<Order>()").unwrap();
        assert_eq!(second, WriteOutcome::Exists);

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            contents,
            "// docs mention make:linker\nfn register() {\n    // make:linker-action\n    register::<Order>();\n    // make:linker\n}\n"
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn reports_missing_marker_without_touching_file() {
        let path = temp_file("missing", "fn register() {}\n");
        let outcome = insert_before(&path, "// make:linker", "register::<Order>();", "Order").unwrap();
        assert_eq!(outcome, WriteOutcome::MissingMarker);
        let _ = fs::remove_file(path);
    }
}
