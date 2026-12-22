//! Source file management, byte spans, and line/column lookup for REVOLANG.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

/// Unique identifier for a loaded source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SourceId(pub u32);

/// Half-open byte offset range `[start, end)` within a source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Span {
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

impl Span {
    /// Create a new byte span.
    #[inline]
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Merge two spans into the smallest span covering both.
    #[inline]
    pub fn merge(self, other: Span) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    /// Length of the span in bytes.
    #[inline]
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Returns `true` if the span has zero length.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }
}

/// 1-based line and column coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineCol {
    /// 1-based line number.
    pub line: usize,
    /// 1-based column number (in Unicode scalar values).
    pub column: usize,
}

impl fmt::Display for LineCol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

/// A loaded REVOLANG source file with precomputed line start offsets.
#[derive(Debug, Clone)]
pub struct SourceFile {
    /// Source identifier.
    pub id: SourceId,
    /// Display name or file path.
    pub name: String,
    /// Optional filesystem path.
    pub path: Option<PathBuf>,
    /// UTF-8 source text.
    pub text: String,
    /// Byte offsets where each line starts.
    line_starts: Vec<usize>,
}

impl SourceFile {
    /// Create a new in-memory source file.
    pub fn new(id: SourceId, name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let line_starts = compute_line_starts(&text);
        Self {
            id,
            name: name.into(),
            path: None,
            text,
            line_starts,
        }
    }

    /// Load a source file from disk.
    pub fn from_path(id: SourceId, path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path_ref = path.as_ref();
        let text = std::fs::read_to_string(path_ref)?;
        let name = path_ref.display().to_string();
        let line_starts = compute_line_starts(&text);
        Ok(Self {
            id,
            name,
            path: Some(path_ref.to_path_buf()),
            text,
            line_starts,
        })
    }

    /// Convert a byte offset into 1-based line and column coordinates.
    pub fn line_col(&self, offset: usize) -> LineCol {
        let clamped = offset.min(self.text.len());
        let line_idx = match self.line_starts.binary_search(&clamped) {
            Ok(idx) => idx,
            Err(idx) => idx.saturating_sub(1),
        };
        let line_start = self.line_starts[line_idx];
        let column = self.text[line_start..clamped].chars().count() + 1;
        LineCol {
            line: line_idx + 1,
            column,
        }
    }

    /// Slice source text for a span safely.
    pub fn slice(&self, span: Span) -> &str {
        let start = span.start.min(self.text.len());
        let end = span.end.min(self.text.len()).max(start);
        &self.text[start..end]
    }
}

fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (idx, b) in text.bytes().enumerate() {
        if b == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_col_mapping_works() {
        let src = SourceFile::new(SourceId(0), "test.revo", "remember x as 1\nshow x\n");
        assert_eq!(src.line_col(0), LineCol { line: 1, column: 1 });
        assert_eq!(
            src.line_col(9),
            LineCol {
                line: 1,
                column: 10
            }
        );
        assert_eq!(src.line_col(16), LineCol { line: 2, column: 1 });
        assert_eq!(src.line_col(21), LineCol { line: 2, column: 6 });
    }

    #[test]
    fn span_merge_covers_both() {
        let a = Span::new(2, 5);
        let b = Span::new(8, 12);
        assert_eq!(a.merge(b), Span::new(2, 12));
    }
}
