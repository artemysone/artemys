//! Helpers for working with a single line of text: grapheme boundaries,
//! display columns, word movement and soft wrapping.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Width in terminal cells of one grapheme that starts at display column `col`.
pub fn grapheme_width(g: &str, col: usize, tab: usize) -> usize {
    if g == "\t" {
        return tab - (col % tab);
    }
    if g.chars().all(|c| c.is_control()) {
        // Control characters are drawn as a single replacement symbol.
        return 1;
    }
    UnicodeWidthStr::width(g).max(1)
}

/// Display column of the character at `char_idx` within `line`.
pub fn display_col(line: &str, char_idx: usize, tab: usize) -> usize {
    let mut col = 0;
    let mut chars = 0;
    for g in line.graphemes(true) {
        if chars >= char_idx {
            break;
        }
        col += grapheme_width(g, col, tab);
        chars += g.chars().count();
    }
    col
}

/// Total display width of a line.
pub fn line_width(line: &str, tab: usize) -> usize {
    let mut col = 0;
    for g in line.graphemes(true) {
        col += grapheme_width(g, col, tab);
    }
    col
}

/// The char index of the grapheme boundary closest to display column `target`.
/// Clicking on the right half of a wide character lands after it.
pub fn char_at_col(line: &str, target: usize, tab: usize) -> usize {
    let mut col = 0;
    let mut chars = 0;
    for g in line.graphemes(true) {
        let w = grapheme_width(g, col, tab);
        if target < col + w {
            // Pick the nearer edge of this grapheme.
            if target - col > (w.saturating_sub(1)) / 2 && w > 1 && g != "\t" {
                return chars + g.chars().count();
            }
            return chars;
        }
        col += w;
        chars += g.chars().count();
    }
    chars
}

/// Char index of the previous grapheme boundary before `char_idx`.
pub fn prev_boundary(line: &str, char_idx: usize) -> usize {
    let mut last = 0;
    let mut chars = 0;
    for g in line.graphemes(true) {
        if chars >= char_idx {
            break;
        }
        last = chars;
        chars += g.chars().count();
    }
    last
}

/// Char index of the next grapheme boundary after `char_idx`.
pub fn next_boundary(line: &str, char_idx: usize) -> usize {
    let mut chars = 0;
    for g in line.graphemes(true) {
        chars += g.chars().count();
        if chars > char_idx {
            return chars;
        }
    }
    chars
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum CharClass {
    Space,
    Word,
    Punct,
}

pub fn class(c: char) -> CharClass {
    if c.is_whitespace() {
        CharClass::Space
    } else if c.is_alphanumeric() || c == '_' {
        CharClass::Word
    } else {
        CharClass::Punct
    }
}

/// Start of the word left of `idx` (skipping whitespace first), within one line.
pub fn word_left(chars: &[char], idx: usize) -> usize {
    let mut i = idx.min(chars.len());
    while i > 0 && class(chars[i - 1]) == CharClass::Space {
        i -= 1;
    }
    if i == 0 {
        return 0;
    }
    let k = class(chars[i - 1]);
    while i > 0 && class(chars[i - 1]) == k {
        i -= 1;
    }
    i
}

/// End of the word right of `idx` (skipping whitespace first), within one line.
pub fn word_right(chars: &[char], idx: usize) -> usize {
    let n = chars.len();
    let mut i = idx.min(n);
    while i < n && class(chars[i]) == CharClass::Space {
        i += 1;
    }
    if i == n {
        return n;
    }
    let k = class(chars[i]);
    while i < n && class(chars[i]) == k {
        i += 1;
    }
    i
}

/// The word (or run of same-class characters) touching `idx`.
pub fn word_at(chars: &[char], idx: usize) -> (usize, usize) {
    let n = chars.len();
    if n == 0 {
        return (0, 0);
    }
    let probe = if idx < n { idx } else { n - 1 };
    let k = class(chars[probe]);
    // Prefer a word char to the left when clicking just after a word.
    let probe = if idx > 0 && idx <= n && (idx == n || k != CharClass::Word) && class(chars[idx - 1]) == CharClass::Word
    {
        idx - 1
    } else {
        probe
    };
    let k = class(chars[probe]);
    let mut s = probe;
    while s > 0 && class(chars[s - 1]) == k {
        s -= 1;
    }
    let mut e = probe + 1;
    while e < n && class(chars[e]) == k {
        e += 1;
    }
    (s, e)
}

/// Split a line into visual rows no wider than `width` cells.
/// Returns the char index where each row starts (the first is always 0).
/// Breaks after whitespace when it can, otherwise mid-word.
pub fn wrap_starts(line: &str, width: usize, tab: usize) -> Vec<usize> {
    let mut starts = vec![0];
    if width < 2 {
        return starts;
    }
    let mut col = 0;
    let mut chars = 0;
    let mut last_space_break: Option<usize> = None;
    let mut row_start = 0;
    for g in line.graphemes(true) {
        let w = grapheme_width(g, col, tab);
        let n = g.chars().count();
        if col + w > width && chars > row_start {
            let brk = match last_space_break {
                Some(b) if b > row_start => b,
                _ => chars,
            };
            starts.push(brk);
            row_start = brk;
            last_space_break = None;
            // Recompute the column of the current position relative to the new row.
            col = display_col_range(line, brk, chars, tab);
        }
        col += w;
        chars += n;
        if g.chars().all(char::is_whitespace) {
            last_space_break = Some(chars);
        }
    }
    starts
}

fn display_col_range(line: &str, from: usize, to: usize, tab: usize) -> usize {
    let mut col = 0;
    let mut chars = 0;
    for g in line.graphemes(true) {
        if chars >= to {
            break;
        }
        if chars >= from {
            col += grapheme_width(g, col, tab);
        }
        chars += g.chars().count();
    }
    col
}

/// Leading whitespace of a line.
pub fn indent_of(line: &str) -> &str {
    let end = line.len() - line.trim_start_matches([' ', '\t']).len();
    &line[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_with_tabs_and_wide_chars() {
        assert_eq!(display_col("\tab", 1, 4), 4);
        assert_eq!(display_col("a\tb", 2, 4), 4);
        assert_eq!(display_col("日本", 1, 4), 2);
        assert_eq!(line_width("日本x", 4), 5);
        assert_eq!(char_at_col("日本x", 2, 4), 1);
        assert_eq!(char_at_col("abc", 10, 4), 3);
    }

    #[test]
    fn grapheme_steps() {
        let s = "e\u{301}x"; // e + combining acute, then x
        assert_eq!(next_boundary(s, 0), 2);
        assert_eq!(prev_boundary(s, 2), 0);
        assert_eq!(next_boundary(s, 2), 3);
    }

    #[test]
    fn words() {
        let c: Vec<char> = "foo.bar  baz".chars().collect();
        assert_eq!(word_right(&c, 0), 3);
        assert_eq!(word_right(&c, 3), 4);
        assert_eq!(word_right(&c, 7), 12);
        assert_eq!(word_left(&c, 12), 9);
        assert_eq!(word_left(&c, 9), 4);
        assert_eq!(word_at(&c, 5), (4, 7));
        assert_eq!(word_at(&c, 7), (4, 7));
    }

    #[test]
    fn wrapping() {
        assert_eq!(wrap_starts("hello world foo", 8, 4), vec![0, 6, 12]);
        assert_eq!(wrap_starts("abcdefghij", 4, 4), vec![0, 4, 8]);
        assert_eq!(wrap_starts("short", 10, 4), vec![0]);
    }
}
