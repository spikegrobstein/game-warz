//! Item loading and validation helpers.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

/// An item loaded from the user-provided text file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
    /// Stable identifier used internally for pairing and ranking.
    pub id: usize,
    /// Display name shown in the UI and final ranking output.
    pub name: String,
}

/// Loads items from a filesystem path and validates that at least two items exist.
pub fn load_items(path: &Path) -> io::Result<Vec<Item>> {
    let file = File::open(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("failed to open items file '{}': {error}", path.display()),
        )
    })?;

    load_items_from_reader(file)
}

/// Loads items from any reader, trimming whitespace and skipping blank lines.
fn load_items_from_reader(reader: impl Read) -> io::Result<Vec<Item>> {
    let buffer = BufReader::new(reader);
    let mut items = Vec::new();

    for line in buffer.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let id = items.len();
        items.push(Item {
            id,
            name: trimmed.to_owned(),
        });
    }

    if items.len() < 2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "items file must contain at least two non-empty lines",
        ));
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::load_items_from_reader;

    /// Confirms that blank lines are ignored while valid items are preserved.
    #[test]
    fn ignores_blank_lines() {
        let items = load_items_from_reader("alpha\n\n beta \n\n gamma\n".as_bytes()).unwrap();

        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "alpha");
        assert_eq!(items[1].name, "beta");
        assert_eq!(items[2].name, "gamma");
    }

    /// Confirms that duplicate names remain separate items with distinct identifiers.
    #[test]
    fn preserves_duplicate_names() {
        let items = load_items_from_reader("alpha\nalpha\n".as_bytes()).unwrap();

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "alpha");
        assert_eq!(items[1].name, "alpha");
        assert_ne!(items[0].id, items[1].id);
    }

    /// Confirms that fewer than two usable items returns a validation error.
    #[test]
    fn errors_when_fewer_than_two_items_exist() {
        let error = load_items_from_reader("only one\n\n".as_bytes()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
