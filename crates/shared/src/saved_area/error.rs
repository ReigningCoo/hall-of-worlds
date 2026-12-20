//! What is wrong with a Saved Area, said where: level, row and column.

use std::fmt;

/// A fault found in a Saved Area. `row` and `column` count from 1 in the
/// level's `cells` text (or `heights` for a heights fault); either is `None`
/// when the fault isn't at one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AreaError {
    pub level: Option<usize>,
    pub row: Option<usize>,
    pub column: Option<usize>,
    pub what: String,
}

impl AreaError {
    /// A fault with the whole area.
    pub(super) fn area(what: impl Into<String>) -> Self {
        Self {
            level: None,
            row: None,
            column: None,
            what: what.into(),
        }
    }

    /// A fault with level `level`.
    pub(super) fn level(level: usize, what: impl Into<String>) -> Self {
        Self {
            level: Some(level),
            ..Self::area(what)
        }
    }

    /// A fault at a row and column of level `level`'s text (from 1).
    pub(super) fn at(level: usize, row: usize, column: usize, what: impl Into<String>) -> Self {
        Self {
            level: Some(level),
            row: Some(row),
            column: Some(column),
            what: what.into(),
        }
    }
}

impl fmt::Display for AreaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(level) = self.level {
            write!(f, "level {level}")?;
            if let Some(row) = self.row {
                write!(f, ", row {row}")?;
            }
            if let Some(column) = self.column {
                write!(f, ", column {column}")?;
            }
            write!(f, ": ")?;
        }
        write!(f, "{}", self.what)
    }
}

impl std::error::Error for AreaError {}
