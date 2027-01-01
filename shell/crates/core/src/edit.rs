//! A single-line text field without the drawing. Positions count characters, not bytes.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBox {
    pub text: String,
    pub caret: usize,
    /// The other end of the selection.
    pub anchor: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    Start,
    End,
}

impl TextBox {
    pub fn new(text: &str) -> Self {
        let n = text.chars().count();
        Self { text: text.into(), caret: n, anchor: n }
    }
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub fn set(&mut self, text: &str) {
        *self = Self::new(text);
    }
    pub fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }
    pub fn selected(&self) -> String {
        let (a, b) = self.selection();
        self.text.chars().skip(a).take(b - a).collect()
    }
    /// The text before a position, for measuring.
    pub fn before(&self, at: usize) -> String {
        self.text.chars().take(at).collect()
    }
    fn replace(&mut self, a: usize, b: usize, with: &str) {
        let tail: String = self.text.chars().skip(b).collect();
        self.text = self.before(a) + with + &tail;
        self.caret = a + with.chars().count();
        self.anchor = self.caret;
    }
    pub fn insert(&mut self, s: &str) {
        // One line only: pasted line breaks become spaces.
        let clean: String = s.trim_end_matches(['\r', '\n']).replace("\r\n", " ").chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let (a, b) = self.selection();
        // Nothing that is typed here is longer; a whole log pasted by mistake is.
        const MOST: usize = 2000;
        let clean: String = clean.chars().take(MOST.saturating_sub(self.len() - (b - a))).collect();
        self.replace(a, b, &clean);
    }
    fn to(&self, m: Move) -> usize {
        let c: Vec<char> = self.text.chars().collect();
        let mut i = self.caret;
        match m {
            Move::Left => i.saturating_sub(1),
            Move::Right => (i + 1).min(c.len()),
            Move::Start => 0,
            Move::End => c.len(),
            Move::WordLeft => {
                while i > 0 && c[i - 1].is_whitespace() {
                    i -= 1;
                }
                while i > 0 && !c[i - 1].is_whitespace() {
                    i -= 1;
                }
                i
            }
            Move::WordRight => {
                while i < c.len() && !c[i].is_whitespace() {
                    i += 1;
                }
                while i < c.len() && c[i].is_whitespace() {
                    i += 1;
                }
                i
            }
        }
    }
    pub fn go(&mut self, m: Move, select: bool) {
        let (a, b) = self.selection();
        self.caret = match m {
            // Arrow keys drop a selection at its edge.
            Move::Left if !select && a != b => a,
            Move::Right if !select && a != b => b,
            _ => self.to(m),
        };
        if !select {
            self.anchor = self.caret;
        }
    }
    pub fn place(&mut self, at: usize, select: bool) {
        self.caret = at.min(self.len());
        if !select {
            self.anchor = self.caret;
        }
    }
    /// The word at `at`, or the space between two.
    pub fn word_at(&self, at: usize) -> (usize, usize) {
        let c: Vec<char> = self.text.chars().collect();
        let Some(last) = c.len().checked_sub(1) else { return (0, 0) };
        let kind = |c: char| (c.is_whitespace(), c.is_alphanumeric() || c == '_');
        // Right after a word still belongs to it.
        let at = at.min(last);
        let at = if at > 0 && !kind(c[at]).1 && kind(c[at - 1]).1 { at - 1 } else { at };
        let same = |i: &usize| kind(c[*i]) == kind(c[at]);
        ((0..=at).rev().take_while(same).last().unwrap_or(at), (at..c.len()).take_while(same).last().unwrap_or(at) + 1)
    }
    /// A double click at `at`, when `had` was selected before it: the word, and all of it if it was that word already.
    pub fn double(&mut self, at: usize, had: (usize, usize)) {
        let word = self.word_at(at);
        if had == word || had == (0, self.len()) {
            return self.select_all();
        }
        (self.anchor, self.caret) = word;
    }
    pub fn select_all(&mut self) {
        (self.anchor, self.caret) = (0, self.len());
    }
    /// Delete the selection, or what `m` jumps over.
    pub fn delete(&mut self, m: Move) {
        let (a, b) = self.selection();
        if a != b {
            return self.replace(a, b, "");
        }
        let t = self.to(m);
        self.replace(t.min(self.caret), t.max(self.caret), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typing_and_deleting_polish() {
        let mut t = TextBox::default();
        for s in ["ż", "ó", "ł", "w", "\n"] {
            t.insert(s);
        }
        assert_eq!((t.text.as_str(), t.caret), ("żółw", 4));
        t.delete(Move::Left);
        t.go(Move::Start, false);
        t.delete(Move::Right);
        assert_eq!((t.text.as_str(), t.caret), ("ół", 0));
    }
    #[test]
    fn a_double_click_takes_the_word_and_then_all() {
        let mut t = TextBox::new("regar as plantas, já");
        t.double(7, (0, 0));
        assert_eq!(t.selected(), "as");
        t.double(7, t.selection());
        assert_eq!(t.selected(), t.text);
        // At the end of a word and at the end of the text.
        t.double(16, (3, 3));
        assert_eq!(t.selected(), "plantas");
        t.double(20, (3, 3));
        assert_eq!(t.selected(), "já");
        TextBox::default().double(0, (0, 0));
    }
    #[test]
    fn selections() {
        let mut t = TextBox::new("one two three");
        t.go(Move::WordLeft, true);
        assert_eq!(t.selected(), "three");
        t.insert("3");
        assert_eq!(t.text, "one two 3");
        t.select_all();
        t.go(Move::Left, false);
        assert_eq!((t.caret, t.selected().as_str()), (0, ""));
        t.go(Move::WordRight, false);
        assert_eq!(t.caret, 4);
        t.delete(Move::WordRight);
        assert_eq!(t.text, "one 3");
        t.insert("a\r\nb");
        assert_eq!(t.text, "one a b3");
    }
}
