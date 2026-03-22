use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use regex::Regex;
use serde::Serialize;

use crate::error::{AppError, AppResult};

/// A single search match.
#[derive(Debug, Clone, Serialize)]
pub struct SearchMatch {
    /// 0-based line number.
    pub line: usize,
    /// 0-based char column of match start within the line.
    pub col_start: usize,
    /// 0-based char column of match end within the line.
    pub col_end: usize,
    /// Full line text for display context.
    pub text: String,
}

/// Build a regex from the user's search parameters.
pub fn build_regex(query: &str, is_regex: bool, case_sensitive: bool) -> AppResult<Regex> {
    let pattern = if is_regex {
        query.to_string()
    } else {
        regex::escape(query)
    };

    let pattern = if case_sensitive {
        pattern
    } else {
        format!("(?i){pattern}")
    };

    Regex::new(&pattern).map_err(|e| AppError::Other(format!("Invalid regex: {e}")))
}

/// Search through a Ropey rope line by line, streaming results in batches.
///
/// `on_batch` is called every `batch_size` matches and once at the end.
/// Returns the total match count.
pub fn search_rope_lines<F>(
    rope: &ropey::Rope,
    re: &Regex,
    cancel: &Arc<AtomicBool>,
    batch_size: usize,
    mut on_batch: F,
) -> usize
where
    F: FnMut(&[SearchMatch], usize, bool),
{
    let mut matches: Vec<SearchMatch> = Vec::new();
    let mut total_matches: usize = 0;

    for (line_idx, line) in rope.lines().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }

        let line_str = line_to_string_trimmed(&line);

        for mat in re.find_iter(&line_str) {
            let col_start = byte_to_char_offset(&line_str, mat.start());
            let col_end = byte_to_char_offset(&line_str, mat.end());

            matches.push(SearchMatch {
                line: line_idx,
                col_start,
                col_end,
                text: line_str.clone(),
            });
            total_matches += 1;

            if matches.len() >= batch_size {
                on_batch(&matches, total_matches, false);
                matches.clear();
            }
        }
    }

    // Emit final batch.
    let is_cancelled = cancel.load(Ordering::Relaxed);
    on_batch(&matches, total_matches, !is_cancelled);

    total_matches
}

/// Convert a line `RopeSlice` to a String, trimming the trailing newline.
fn line_to_string_trimmed(line: &ropey::RopeSlice<'_>) -> String {
    let s = line.to_string();
    // Ropey lines include the trailing \n (or \r\n). Trim for display.
    s.trim_end_matches('\n').trim_end_matches('\r').to_string()
}

/// Convert a byte offset within a &str to a char offset.
fn byte_to_char_offset(text: &str, byte_offset: usize) -> usize {
    text[..byte_offset].chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ropey::Rope;

    #[test]
    fn build_regex_literal() {
        let re = build_regex("hello", false, true).unwrap();
        assert!(re.is_match("hello world"));
        assert!(!re.is_match("HELLO world"));
    }

    #[test]
    fn build_regex_case_insensitive() {
        let re = build_regex("hello", false, false).unwrap();
        assert!(re.is_match("HELLO world"));
    }

    #[test]
    fn build_regex_pattern() {
        let re = build_regex(r"\d+", true, true).unwrap();
        assert!(re.is_match("abc 123 def"));
    }

    #[test]
    fn build_regex_escaped_special() {
        let re = build_regex("[test]", false, true).unwrap();
        assert!(re.is_match("a [test] b"));
        assert!(!re.is_match("a t b")); // should not match individual chars
    }

    #[test]
    fn search_basic() {
        let rope = Rope::from_str("hello world\nfoo hello bar\nbaz\n");
        let re = build_regex("hello", false, true).unwrap();
        let cancel = Arc::new(AtomicBool::new(false));

        let mut all_matches = Vec::new();
        search_rope_lines(&rope, &re, &cancel, 100, |batch, _total, _is_final| {
            all_matches.extend_from_slice(batch);
        });

        assert_eq!(all_matches.len(), 2);
        assert_eq!(all_matches[0].line, 0);
        assert_eq!(all_matches[0].col_start, 0);
        assert_eq!(all_matches[0].col_end, 5);
        assert_eq!(all_matches[1].line, 1);
        assert_eq!(all_matches[1].col_start, 4);
    }

    #[test]
    fn search_cancel() {
        let rope = Rope::from_str("a\na\na\na\na\na\na\na\n");
        let re = build_regex("a", false, true).unwrap();
        let cancel = Arc::new(AtomicBool::new(true)); // already cancelled

        let mut all_matches = Vec::new();
        search_rope_lines(&rope, &re, &cancel, 100, |batch, _total, _is_final| {
            all_matches.extend_from_slice(batch);
        });

        // Should find zero matches since cancelled immediately
        assert_eq!(all_matches.len(), 0);
    }

    #[test]
    fn search_unicode() {
        let rope = Rope::from_str("你好世界\n你好朋友\n");
        let re = build_regex("你好", false, true).unwrap();
        let cancel = Arc::new(AtomicBool::new(false));

        let mut all_matches = Vec::new();
        search_rope_lines(&rope, &re, &cancel, 100, |batch, _total, _is_final| {
            all_matches.extend_from_slice(batch);
        });

        assert_eq!(all_matches.len(), 2);
        assert_eq!(all_matches[0].col_start, 0);
        assert_eq!(all_matches[0].col_end, 2);
    }
}
