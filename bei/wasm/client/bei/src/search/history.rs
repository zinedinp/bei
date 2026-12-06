//! Earlier searches, stepped through with Alt+Up and Alt+Down.

const LIMIT: usize = 20;

#[derive(Debug, Default)]
pub struct History {
    entries: Vec<String>,
    /// How far back Alt+Up went; 0 is the text being typed.
    back: usize,
}

impl History {
    /// Enter: keeps `value` as the newest entry.
    pub fn remember(&mut self, value: &str) {
        if value.is_empty() {
            return;
        }
        self.entries.retain(|h| h != value);
        self.entries.push(value.to_owned());
        if self.entries.len() > LIMIT {
            self.entries.remove(0);
        }
        self.back = 0;
    }

    /// Typing starts the history over.
    pub fn reset(&mut self) {
        self.back = 0;
    }

    /// Steps `by` back (negative: forward); the text to show when it moved.
    pub fn recall(&mut self, by: isize) -> Option<String> {
        let back = self.back.saturating_add_signed(by).min(self.entries.len());
        if back == self.back {
            return None;
        }
        self.back = back;
        Some(match back.checked_sub(1) {
            Some(i) => self.entries[self.entries.len() - 1 - i].clone(),
            None => String::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_back_and_forth() {
        let mut history = History::default();
        history.remember("stone");
        history.remember("dirt");
        history.remember("");
        assert_eq!(history.recall(1).as_deref(), Some("dirt"));
        assert_eq!(history.recall(1).as_deref(), Some("stone"));
        assert_eq!(history.recall(1), None, "no older entry");
        assert_eq!(history.recall(-1).as_deref(), Some("dirt"));
        assert_eq!(history.recall(-1).as_deref(), Some(""));
        assert_eq!(history.recall(-1), None);
        history.remember("stone");
        assert_eq!(
            history.recall(1).as_deref(),
            Some("stone"),
            "moved to the front"
        );
    }
}
