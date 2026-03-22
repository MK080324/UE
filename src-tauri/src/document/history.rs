use ropey::Rope;

/// A single reversible edit: at `pos`, `old_text` was replaced with `new_text`.
#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub pos: usize,
    pub old_text: String,
    pub new_text: String,
}

impl HistoryEntry {
    pub fn new(pos: usize, old_text: String, new_text: String) -> Self {
        Self {
            pos,
            old_text,
            new_text,
        }
    }

    fn memory_size(&self) -> usize {
        self.old_text.len() + self.new_text.len()
    }
}

/// A group of edits applied as a single batch (one undo/redo step).
///
/// Entries are stored in **application order** (highest position first),
/// matching the order produced by `apply_edits` which sorts descending.
#[derive(Debug, Clone)]
pub struct EditGroup {
    pub entries: Vec<HistoryEntry>,
}

impl EditGroup {
    pub fn new(entries: Vec<HistoryEntry>) -> Self {
        Self { entries }
    }

    fn memory_size(&self) -> usize {
        self.entries.iter().map(|e| e.memory_size()).sum()
    }
}

/// Result of an undo/redo operation: the affected char range.
#[allow(dead_code)]
pub struct AffectedRange {
    pub char_start: usize,
    pub char_end: usize,
}

/// Undo/redo history with memory cap.
pub struct EditHistory {
    undo_stack: Vec<EditGroup>,
    redo_stack: Vec<EditGroup>,
    /// Maximum total bytes of stored text across both stacks.
    max_memory_bytes: usize,
    current_memory_bytes: usize,
}

/// Default memory cap: 50 MB.
const DEFAULT_MAX_MEMORY: usize = 50 * 1024 * 1024;

impl EditHistory {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_memory_bytes: DEFAULT_MAX_MEMORY,
            current_memory_bytes: 0,
        }
    }

    /// Push a new edit group onto the undo stack, clearing the redo stack.
    pub fn push(&mut self, group: EditGroup) {
        // New edit invalidates redo history.
        for g in self.redo_stack.drain(..) {
            self.current_memory_bytes = self.current_memory_bytes.saturating_sub(g.memory_size());
        }

        self.current_memory_bytes += group.memory_size();
        self.undo_stack.push(group);

        self.trim_memory();
    }

    /// Undo the most recent edit group, applying reverse edits to the rope.
    ///
    /// Returns the affected char range, or `None` if nothing to undo.
    pub fn undo(&mut self, rope: &mut Rope) -> Option<AffectedRange> {
        let group = self.undo_stack.pop()?;

        let mut min_pos = usize::MAX;
        let mut max_pos = 0usize;

        // Reverse application order: iterate entries from last to first
        // (low position to high position).
        for entry in group.entries.iter().rev() {
            let new_char_len = entry.new_text.chars().count();
            let end = entry.pos + new_char_len;

            // Remove the "new" text and insert the "old" text.
            if new_char_len > 0 {
                rope.remove(entry.pos..end);
            }
            if !entry.old_text.is_empty() {
                rope.insert(entry.pos, &entry.old_text);
            }

            let old_char_len = entry.old_text.chars().count();
            min_pos = min_pos.min(entry.pos);
            max_pos = max_pos.max(entry.pos + old_char_len);
        }

        self.redo_stack.push(group);

        Some(AffectedRange {
            char_start: min_pos,
            char_end: max_pos,
        })
    }

    /// Redo the most recently undone edit group.
    ///
    /// Returns the affected char range, or `None` if nothing to redo.
    pub fn redo(&mut self, rope: &mut Rope) -> Option<AffectedRange> {
        let group = self.redo_stack.pop()?;

        let mut min_pos = usize::MAX;
        let mut max_pos = 0usize;

        // Re-apply in original order (high position to low position).
        for entry in &group.entries {
            let old_char_len = entry.old_text.chars().count();
            let end = entry.pos + old_char_len;

            if old_char_len > 0 {
                rope.remove(entry.pos..end);
            }
            if !entry.new_text.is_empty() {
                rope.insert(entry.pos, &entry.new_text);
            }

            let new_char_len = entry.new_text.chars().count();
            min_pos = min_pos.min(entry.pos);
            max_pos = max_pos.max(entry.pos + new_char_len);
        }

        self.undo_stack.push(group);

        Some(AffectedRange {
            char_start: min_pos,
            char_end: max_pos,
        })
    }

    #[allow(dead_code)]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    #[allow(dead_code)]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Drop the oldest undo entries until memory usage is within the cap.
    fn trim_memory(&mut self) {
        while self.current_memory_bytes > self.max_memory_bytes && !self.undo_stack.is_empty() {
            let oldest = self.undo_stack.remove(0);
            self.current_memory_bytes = self
                .current_memory_bytes
                .saturating_sub(oldest.memory_size());
        }
    }
}

impl Default for EditHistory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_single_insert() {
        let mut rope = Rope::from_str("hello world");
        let mut history = EditHistory::new();

        // Insert " beautiful" at position 5
        let group = EditGroup::new(vec![HistoryEntry::new(
            5,
            String::new(),
            " beautiful".to_string(),
        )]);
        rope.insert(5, " beautiful");
        history.push(group);

        assert_eq!(rope.to_string(), "hello beautiful world");

        let range = history.undo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "hello world");
        assert_eq!(range.char_start, 5);
    }

    #[test]
    fn undo_single_delete() {
        let mut rope = Rope::from_str("hello beautiful world");
        let mut history = EditHistory::new();

        // Delete " beautiful" (chars 5..15)
        let group = EditGroup::new(vec![HistoryEntry::new(
            5,
            " beautiful".to_string(),
            String::new(),
        )]);
        rope.remove(5..15);
        history.push(group);

        assert_eq!(rope.to_string(), "hello world");

        let range = history.undo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "hello beautiful world");
        assert_eq!(range.char_start, 5);
    }

    #[test]
    fn undo_replace() {
        let mut rope = Rope::from_str("hello world");
        let mut history = EditHistory::new();

        // Replace "world" with "rust"
        let group = EditGroup::new(vec![HistoryEntry::new(
            6,
            "world".to_string(),
            "rust".to_string(),
        )]);
        rope.remove(6..11);
        rope.insert(6, "rust");
        history.push(group);

        assert_eq!(rope.to_string(), "hello rust");

        history.undo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "hello world");
    }

    #[test]
    fn undo_redo_roundtrip() {
        let mut rope = Rope::from_str("abc");
        let mut history = EditHistory::new();

        // Insert "X" at position 1
        rope.insert(1, "X");
        history.push(EditGroup::new(vec![HistoryEntry::new(
            1,
            String::new(),
            "X".to_string(),
        )]));
        assert_eq!(rope.to_string(), "aXbc");

        // Undo
        history.undo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "abc");

        // Redo
        history.redo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "aXbc");
    }

    #[test]
    fn undo_batch_edits() {
        let mut rope = Rope::from_str("0123456789ABCDEFGHIJ");
        let mut history = EditHistory::new();

        // Batch: replace [15,18)="FGH" with "XY", replace [5,8)="567" with "PQ"
        // Applied in high-to-low order:
        rope.remove(15..18);
        rope.insert(15, "XY");
        rope.remove(5..8);
        rope.insert(5, "PQ");

        history.push(EditGroup::new(vec![
            HistoryEntry::new(15, "FGH".to_string(), "XY".to_string()),
            HistoryEntry::new(5, "567".to_string(), "PQ".to_string()),
        ]));

        assert_eq!(rope.to_string(), "01234PQ89ABCDEXYIJ");

        // Undo entire batch
        history.undo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "0123456789ABCDEFGHIJ");

        // Redo entire batch
        history.redo(&mut rope).unwrap();
        assert_eq!(rope.to_string(), "01234PQ89ABCDEXYIJ");
    }

    #[test]
    fn new_edit_clears_redo() {
        let mut rope = Rope::from_str("abc");
        let mut history = EditHistory::new();

        rope.insert(1, "X");
        history.push(EditGroup::new(vec![HistoryEntry::new(
            1,
            String::new(),
            "X".to_string(),
        )]));

        // Undo
        history.undo(&mut rope).unwrap();
        assert!(history.can_redo());

        // New edit clears redo
        rope.insert(0, "Z");
        history.push(EditGroup::new(vec![HistoryEntry::new(
            0,
            String::new(),
            "Z".to_string(),
        )]));
        assert!(!history.can_redo());
    }

    #[test]
    fn undo_nothing_returns_none() {
        let mut rope = Rope::from_str("abc");
        let mut history = EditHistory::new();
        assert!(history.undo(&mut rope).is_none());
    }

    #[test]
    fn redo_nothing_returns_none() {
        let mut rope = Rope::from_str("abc");
        let mut history = EditHistory::new();
        assert!(history.redo(&mut rope).is_none());
    }

    #[test]
    fn memory_trim_drops_oldest() {
        let mut history = EditHistory {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_memory_bytes: 20, // tiny cap for testing
            current_memory_bytes: 0,
        };

        // Push a 10-byte entry
        history.push(EditGroup::new(vec![HistoryEntry::new(
            0,
            "12345".to_string(),
            "67890".to_string(),
        )]));
        assert_eq!(history.undo_stack.len(), 1);

        // Push another 12-byte entry — exceeds 20-byte cap
        history.push(EditGroup::new(vec![HistoryEntry::new(
            0,
            "abcdef".to_string(),
            "ghijkl".to_string(),
        )]));

        // Oldest entry should be dropped
        assert_eq!(history.undo_stack.len(), 1);
        assert_eq!(history.undo_stack[0].entries[0].old_text, "abcdef");
    }
}
