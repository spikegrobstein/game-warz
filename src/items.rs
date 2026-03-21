//! Item loading and validation helpers.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

use crate::elo::INITIAL_RATING;

/// An item loaded from the user-provided text file.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Stable identifier used internally for pairing and ranking.
    pub id: usize,
    /// Display name shown in the UI and final ranking output.
    pub name: String,
    /// Starting Elo rating for the current session.
    pub initial_rating: f64,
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
        items.push(parse_item_line(trimmed, id)?);
    }

    if items.len() < 2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "items file must contain at least two non-empty lines",
        ));
    }

    Ok(items)
}

/// Parses either a plain item line or a previously exported ranking line.
fn parse_item_line(line: &str, id: usize) -> io::Result<Item> {
    if let Some(item) = parse_ranked_item_line(line, id)? {
        return Ok(item);
    }

    Ok(Item {
        id,
        name: line.to_owned(),
        initial_rating: INITIAL_RATING,
    })
}

/// Parses a line in the `#. item (rating)` export format when present.
fn parse_ranked_item_line(line: &str, id: usize) -> io::Result<Option<Item>> {
    let Some((rank_prefix, rest)) = line.split_once('.') else {
        return Ok(None);
    };

    if rank_prefix.is_empty()
        || !rank_prefix
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Ok(None);
    }

    let rest = rest.trim_start();
    let Some((name, rating_text)) = rest.rsplit_once(" (") else {
        return Ok(None);
    };
    let Some(rating_text) = rating_text.strip_suffix(')') else {
        return Ok(None);
    };

    if name.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ranked item line is missing a name: '{line}'"),
        ));
    }

    let rating = rating_text.parse::<f64>().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ranked item line has an invalid rating '{rating_text}': {error}"),
        )
    })?;

    Ok(Some(Item {
        id,
        name: name.trim_end().to_owned(),
        initial_rating: rating,
    }))
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::load_items_from_reader;
    use crate::elo::INITIAL_RATING;

    /// Confirms that blank lines are ignored while valid items are preserved.
    #[test]
    fn ignores_blank_lines() {
        let items = load_items_from_reader("alpha\n\n beta \n\n gamma\n".as_bytes()).unwrap();

        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "alpha");
        assert_eq!(items[1].name, "beta");
        assert_eq!(items[2].name, "gamma");
        assert_eq!(items[0].initial_rating, INITIAL_RATING);
    }

    /// Confirms that duplicate names remain separate items with distinct identifiers.
    #[test]
    fn preserves_duplicate_names() {
        let items = load_items_from_reader("alpha\nalpha\n".as_bytes()).unwrap();

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "alpha");
        assert_eq!(items[1].name, "alpha");
        assert_ne!(items[0].id, items[1].id);
        assert_eq!(items[0].initial_rating, INITIAL_RATING);
    }

    /// Confirms that fewer than two usable items returns a validation error.
    #[test]
    fn errors_when_fewer_than_two_items_exist() {
        let error = load_items_from_reader("only one\n\n".as_bytes()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    /// Confirms that prior ranking output can be loaded as a resumed session input.
    #[test]
    fn parses_ranked_output_lines() {
        let items = load_items_from_reader("1. alpha (1520)\n2. beta (1480)\n".as_bytes()).unwrap();

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "alpha");
        assert_eq!(items[0].initial_rating, 1520.0);
        assert_eq!(items[1].name, "beta");
        assert_eq!(items[1].initial_rating, 1480.0);
    }

    /// Confirms that malformed ranking lines return a validation error.
    #[test]
    fn errors_on_invalid_ranked_output_lines() {
        let error =
            load_items_from_reader("1. alpha (oops)\n2. beta (1490)\n".as_bytes()).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
