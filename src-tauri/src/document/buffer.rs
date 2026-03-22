use ropey::Rope;
use serde::Deserialize;

use crate::document::history::{AffectedRange, EditGroup, EditHistory, HistoryEntry};
use crate::error::{AppError, AppResult};

/// A single edit operation: replace the byte range [from, to) with `insert`.
#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct EditOp {
    /// Start char index (0-based).
    pub from: usize,
    /// End char index (0-based, exclusive).
    pub to: usize,
    /// Text to insert at the `from` position after removing [from, to).
    pub insert: String,
}

/// Text buffer backed by Ropey, serving as the shadow copy on the Rust side.
pub struct DocumentBuffer {
    rope: Rope,
    history: EditHistory,
}

impl DocumentBuffer {
    /// Create a new buffer from a UTF-8 string.
    pub fn from_str(text: &str) -> Self {
        Self {
            rope: Rope::from_str(text),
            history: EditHistory::new(),
        }
    }

    /// Get the full text content as a String.
    #[allow(dead_code)]
    pub fn to_string_content(&self) -> String {
        self.rope.to_string()
    }

    /// Get a reference to the internal Rope.
    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    /// Get the total number of lines.
    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    /// Get the total number of chars.
    #[allow(dead_code)]
    pub fn char_count(&self) -> usize {
        self.rope.len_chars()
    }

    /// Convert a byte offset to a char offset in the rope.
    #[allow(dead_code)]
    pub fn byte_to_char(&self, byte_idx: usize) -> usize {
        self.rope.byte_to_char(byte_idx)
    }

    /// Convert a char index to a 0-based line number.
    pub fn char_to_line(&self, char_idx: usize) -> usize {
        self.rope
            .char_to_line(char_idx.min(self.rope.len_chars().saturating_sub(1)))
    }

    /// Apply a batch of edit operations (without recording history).
    ///
    /// Edits are applied in reverse order (highest offset first) so that
    /// earlier offsets remain valid after later edits.
    pub fn apply_edits(&mut self, edits: &[EditOp]) -> AppResult<()> {
        let mut sorted_edits: Vec<&EditOp> = edits.iter().collect();
        sorted_edits.sort_by(|a, b| b.from.cmp(&a.from));

        let total_chars = self.rope.len_chars();

        for edit in sorted_edits {
            if edit.from > total_chars || edit.to > total_chars {
                return Err(AppError::Other(format!(
                    "Edit range [{}, {}) out of bounds (document has {} chars)",
                    edit.from, edit.to, total_chars
                )));
            }
            if edit.from > edit.to {
                return Err(AppError::Other(format!(
                    "Invalid edit range: from ({}) > to ({})",
                    edit.from, edit.to
                )));
            }

            if edit.from != edit.to {
                self.rope.remove(edit.from..edit.to);
            }
            if !edit.insert.is_empty() {
                self.rope.insert(edit.from, &edit.insert);
            }
        }

        Ok(())
    }

    /// Apply a batch of edit operations AND record them in the undo history.
    ///
    /// Used for large-file mode where Rust owns the undo stack.
    pub fn apply_edits_with_history(&mut self, edits: &[EditOp]) -> AppResult<()> {
        let mut sorted_edits: Vec<&EditOp> = edits.iter().collect();
        sorted_edits.sort_by(|a, b| b.from.cmp(&a.from));

        let total_chars = self.rope.len_chars();
        let mut entries = Vec::new();

        for edit in sorted_edits {
            if edit.from > total_chars || edit.to > total_chars {
                return Err(AppError::Other(format!(
                    "Edit range [{}, {}) out of bounds (document has {} chars)",
                    edit.from, edit.to, total_chars
                )));
            }
            if edit.from > edit.to {
                return Err(AppError::Other(format!(
                    "Invalid edit range: from ({}) > to ({})",
                    edit.from, edit.to
                )));
            }

            // Capture old text before applying.
            let old_text = if edit.from != edit.to {
                self.rope.slice(edit.from..edit.to).to_string()
            } else {
                String::new()
            };

            // Apply the edit.
            if edit.from != edit.to {
                self.rope.remove(edit.from..edit.to);
            }
            if !edit.insert.is_empty() {
                self.rope.insert(edit.from, &edit.insert);
            }

            entries.push(HistoryEntry::new(edit.from, old_text, edit.insert.clone()));
        }

        if !entries.is_empty() {
            self.history.push(EditGroup::new(entries));
        }

        Ok(())
    }

    /// Undo the most recent edit group.
    ///
    /// Returns the affected char range, or `None` if nothing to undo.
    pub fn undo(&mut self) -> Option<AffectedRange> {
        self.history.undo(&mut self.rope)
    }

    /// Redo the most recently undone edit group.
    ///
    /// Returns the affected char range, or `None` if nothing to redo.
    pub fn redo(&mut self) -> Option<AffectedRange> {
        self.history.redo(&mut self.rope)
    }

    /// Get text content for a range of lines [start_line, end_line).
    /// Lines are 0-based. end_line is clamped to total line count.
    pub fn get_lines_text(&self, start_line: usize, end_line: usize) -> AppResult<String> {
        let total = self.rope.len_lines();
        if start_line >= total {
            return Err(AppError::Other(format!(
                "start_line {} out of bounds (document has {} lines)",
                start_line, total
            )));
        }
        let clamped_end = end_line.min(total);

        let start_char = self.rope.line_to_char(start_line);
        let end_char = if clamped_end >= total {
            self.rope.len_chars()
        } else {
            self.rope.line_to_char(clamped_end)
        };

        Ok(self.rope.slice(start_char..end_char).to_string())
    }

    /// Get the char index at the start of a given line (0-based).
    /// Accepts line values in 0..=len_lines() (len_lines() returns len_chars()).
    pub fn line_to_char_idx(&self, line: usize) -> AppResult<usize> {
        let total = self.rope.len_lines();
        if line > total {
            return Err(AppError::Other(format!(
                "Line {} out of bounds (document has {} lines)",
                line, total
            )));
        }
        Ok(self.rope.line_to_char(line))
    }

    /// Replace the entire buffer content.
    pub fn set_content(&mut self, text: &str) {
        self.rope = Rope::from_str(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_str_basic() {
        let buf = DocumentBuffer::from_str("hello world");
        assert_eq!(buf.to_string_content(), "hello world");
        assert_eq!(buf.char_count(), 11);
        assert_eq!(buf.line_count(), 1);
    }

    #[test]
    fn from_str_multiline() {
        let buf = DocumentBuffer::from_str("line1\nline2\nline3\n");
        assert_eq!(buf.line_count(), 4); // Ropey counts trailing newline as extra line
        assert_eq!(buf.char_count(), 18);
    }

    #[test]
    fn from_str_empty() {
        let buf = DocumentBuffer::from_str("");
        assert_eq!(buf.to_string_content(), "");
        assert_eq!(buf.char_count(), 0);
        assert_eq!(buf.line_count(), 1); // Ropey: empty rope has 1 line
    }

    #[test]
    fn apply_edits_insert() {
        let mut buf = DocumentBuffer::from_str("hello world");
        buf.apply_edits(&[EditOp {
            from: 5,
            to: 5,
            insert: " beautiful".to_string(),
        }])
        .unwrap();
        assert_eq!(buf.to_string_content(), "hello beautiful world");
    }

    #[test]
    fn apply_edits_delete() {
        let mut buf = DocumentBuffer::from_str("hello world");
        buf.apply_edits(&[EditOp {
            from: 5,
            to: 11,
            insert: String::new(),
        }])
        .unwrap();
        assert_eq!(buf.to_string_content(), "hello");
    }

    #[test]
    fn apply_edits_replace() {
        let mut buf = DocumentBuffer::from_str("hello world");
        buf.apply_edits(&[EditOp {
            from: 6,
            to: 11,
            insert: "rust".to_string(),
        }])
        .unwrap();
        assert_eq!(buf.to_string_content(), "hello rust");
    }

    #[test]
    fn apply_edits_batch_multiple() {
        let mut buf = DocumentBuffer::from_str("aabbcc");
        buf.apply_edits(&[
            EditOp {
                from: 0,
                to: 2,
                insert: "xx".to_string(),
            },
            EditOp {
                from: 4,
                to: 6,
                insert: "zz".to_string(),
            },
        ])
        .unwrap();
        assert_eq!(buf.to_string_content(), "xxbbzz");
    }

    #[test]
    fn apply_edits_out_of_bounds() {
        let mut buf = DocumentBuffer::from_str("abc");
        let result = buf.apply_edits(&[EditOp {
            from: 0,
            to: 10,
            insert: String::new(),
        }]);
        assert!(result.is_err());
    }

    #[test]
    fn apply_edits_invalid_range() {
        let mut buf = DocumentBuffer::from_str("abc");
        let result = buf.apply_edits(&[EditOp {
            from: 2,
            to: 1,
            insert: String::new(),
        }]);
        assert!(result.is_err());
    }

    #[test]
    fn apply_edits_on_empty_document() {
        let mut buf = DocumentBuffer::from_str("");
        buf.apply_edits(&[EditOp {
            from: 0,
            to: 0,
            insert: "new content".to_string(),
        }])
        .unwrap();
        assert_eq!(buf.to_string_content(), "new content");
    }

    #[test]
    fn set_content_replaces_all() {
        let mut buf = DocumentBuffer::from_str("old text");
        buf.set_content("new text");
        assert_eq!(buf.to_string_content(), "new text");
        assert_eq!(buf.char_count(), 8);
    }

    #[test]
    fn set_content_to_empty() {
        let mut buf = DocumentBuffer::from_str("some text");
        buf.set_content("");
        assert_eq!(buf.to_string_content(), "");
        assert_eq!(buf.char_count(), 0);
    }

    #[test]
    fn unicode_content() {
        let mut buf = DocumentBuffer::from_str("你好世界");
        assert_eq!(buf.char_count(), 4);
        buf.apply_edits(&[EditOp {
            from: 2,
            to: 4,
            insert: "朋友".to_string(),
        }])
        .unwrap();
        assert_eq!(buf.to_string_content(), "你好朋友");
    }

    #[test]
    fn get_lines_text_basic() {
        let buf = DocumentBuffer::from_str("line0\nline1\nline2\nline3\n");
        let text = buf.get_lines_text(0, 2).unwrap();
        assert_eq!(text, "line0\nline1\n");
    }

    #[test]
    fn get_lines_text_full_range() {
        let buf = DocumentBuffer::from_str("a\nb\nc");
        let text = buf.get_lines_text(0, 3).unwrap();
        assert_eq!(text, "a\nb\nc");
    }

    #[test]
    fn get_lines_text_clamped_end() {
        let buf = DocumentBuffer::from_str("a\nb\nc");
        let text = buf.get_lines_text(0, 100).unwrap();
        assert_eq!(text, "a\nb\nc");
    }

    #[test]
    fn get_lines_text_single_line() {
        let buf = DocumentBuffer::from_str("line0\nline1\nline2\n");
        let text = buf.get_lines_text(1, 2).unwrap();
        assert_eq!(text, "line1\n");
    }

    #[test]
    fn get_lines_text_out_of_bounds() {
        let buf = DocumentBuffer::from_str("a\nb");
        let result = buf.get_lines_text(10, 20);
        assert!(result.is_err());
    }

    #[test]
    fn line_to_char_idx_basic() {
        let buf = DocumentBuffer::from_str("abc\ndef\nghi");
        assert_eq!(buf.line_to_char_idx(0).unwrap(), 0);
        assert_eq!(buf.line_to_char_idx(1).unwrap(), 4);
        assert_eq!(buf.line_to_char_idx(2).unwrap(), 8);
    }

    #[test]
    fn line_to_char_idx_end_sentinel() {
        let buf = DocumentBuffer::from_str("abc\ndef");
        assert_eq!(buf.line_to_char_idx(2).unwrap(), 7);
    }

    #[test]
    fn line_to_char_idx_out_of_bounds() {
        let buf = DocumentBuffer::from_str("abc");
        let result = buf.line_to_char_idx(5);
        assert!(result.is_err());
    }

    #[test]
    fn apply_edits_with_history_and_undo() {
        let mut buf = DocumentBuffer::from_str("hello world");

        buf.apply_edits_with_history(&[EditOp {
            from: 6,
            to: 11,
            insert: "rust".to_string(),
        }])
        .unwrap();
        assert_eq!(buf.to_string_content(), "hello rust");

        let range = buf.undo().unwrap();
        assert_eq!(buf.to_string_content(), "hello world");
        assert_eq!(range.char_start, 6);

        let range = buf.redo().unwrap();
        assert_eq!(buf.to_string_content(), "hello rust");
        assert_eq!(range.char_start, 6);
    }

    #[test]
    fn apply_edits_with_history_batch_undo() {
        let mut buf = DocumentBuffer::from_str("aabbcc");
        buf.apply_edits_with_history(&[
            EditOp {
                from: 0,
                to: 2,
                insert: "xx".to_string(),
            },
            EditOp {
                from: 4,
                to: 6,
                insert: "zz".to_string(),
            },
        ])
        .unwrap();
        assert_eq!(buf.to_string_content(), "xxbbzz");

        buf.undo().unwrap();
        assert_eq!(buf.to_string_content(), "aabbcc");
    }

    #[test]
    fn char_to_line_basic() {
        let buf = DocumentBuffer::from_str("abc\ndef\nghi");
        assert_eq!(buf.char_to_line(0), 0);
        assert_eq!(buf.char_to_line(3), 0); // the \n char
        assert_eq!(buf.char_to_line(4), 1); // start of "def"
        assert_eq!(buf.char_to_line(8), 2); // start of "ghi"
    }
}
