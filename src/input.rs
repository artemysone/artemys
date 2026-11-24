//! A one-line text box used by find, search, pickers and prompts.

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Style;
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Debug, Default)]
pub struct Input {
    pub text: String,
    /// Cursor position in chars.
    pub cursor: usize,
    /// When true the whole text is selected and typing replaces it.
    pub all_selected: bool,
}

impl Input {
    pub fn with(text: &str) -> Self {
        Input { text: text.to_string(), cursor: text.chars().count(), all_selected: false }
    }

    pub fn set(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = text.chars().count();
        self.all_selected = false;
    }

    pub fn select_all(&mut self) {
        self.all_selected = !self.text.is_empty();
        self.cursor = self.text.chars().count();
    }

    fn byte(&self, ch: usize) -> usize {
        self.text.char_indices().nth(ch).map(|(b, _)| b).unwrap_or(self.text.len())
    }

    fn take_selection(&mut self) -> bool {
        if self.all_selected {
            self.text.clear();
            self.cursor = 0;
            self.all_selected = false;
            true
        } else {
            false
        }
    }

    pub fn insert(&mut self, s: &str) {
        self.take_selection();
        let s: String = s.chars().filter(|c| *c != '\n' && *c != '\r').collect();
        let b = self.byte(self.cursor);
        self.text.insert_str(b, &s);
        self.cursor += s.chars().count();
    }

    /// Handle a key. Returns true when the text changed.
    pub fn key(&mut self, k: KeyEvent) -> bool {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        let n = self.text.chars().count();
        match k.code {
            KeyCode::Char('a') if ctrl => {
                self.select_all();
                false
            }
            KeyCode::Char('u') if ctrl => {
                self.text.clear();
                self.cursor = 0;
                self.all_selected = false;
                true
            }
            KeyCode::Char('w') if ctrl => self.delete_word(),
            KeyCode::Char(c) if !ctrl => {
                self.insert(&c.to_string());
                true
            }
            KeyCode::Backspace if alt || ctrl => self.delete_word(),
            KeyCode::Backspace => {
                if self.take_selection() {
                    return true;
                }
                if self.cursor > 0 {
                    let b = self.byte(self.cursor - 1);
                    self.text.remove(b);
                    self.cursor -= 1;
                    return true;
                }
                false
            }
            KeyCode::Delete => {
                if self.take_selection() {
                    return true;
                }
                if self.cursor < n {
                    let b = self.byte(self.cursor);
                    self.text.remove(b);
                    return true;
                }
                false
            }
            KeyCode::Left => {
                self.all_selected = false;
                if alt || ctrl {
                    let chars: Vec<char> = self.text.chars().collect();
                    self.cursor = crate::text::word_left(&chars, self.cursor);
                } else {
                    self.cursor = self.cursor.saturating_sub(1);
                }
                false
            }
            KeyCode::Right => {
                self.all_selected = false;
                if alt || ctrl {
                    let chars: Vec<char> = self.text.chars().collect();
                    self.cursor = crate::text::word_right(&chars, self.cursor);
                } else {
                    self.cursor = (self.cursor + 1).min(n);
                }
                false
            }
            KeyCode::Home => {
                self.all_selected = false;
                self.cursor = 0;
                false
            }
            KeyCode::End => {
                self.all_selected = false;
                self.cursor = n;
                false
            }
            _ => false,
        }
    }

    fn delete_word(&mut self) -> bool {
        if self.take_selection() {
            return true;
        }
        let chars: Vec<char> = self.text.chars().collect();
        let to = crate::text::word_left(&chars, self.cursor);
        if to == self.cursor {
            return false;
        }
        let (a, b) = (self.byte(to), self.byte(self.cursor));
        self.text.replace_range(a..b, "");
        self.cursor = to;
        true
    }

    /// Click inside the box at column `x` (relative to its left edge).
    pub fn click(&mut self, x: u16, width: u16) {
        self.all_selected = false;
        let off = self.scroll_offset(width);
        let mut col = 0usize;
        let target = x as usize;
        let mut idx = off;
        for (i, c) in self.text.chars().enumerate().skip(off) {
            let w = c.width().unwrap_or(1);
            // Clicking the left half of a character puts the cursor before it.
            if target < col + w.div_ceil(2) {
                idx = i;
                break;
            }
            col += w;
            idx = i + 1;
        }
        self.cursor = idx.min(self.text.chars().count());
    }

    fn scroll_offset(&self, width: u16) -> usize {
        let w = width.saturating_sub(1) as usize;
        let before: Vec<char> = self.text.chars().take(self.cursor).collect();
        let mut col = 0;
        let mut start = before.len();
        while start > 0 {
            let cw = before[start - 1].width().unwrap_or(1);
            if col + cw > w {
                break;
            }
            col += cw;
            start -= 1;
        }
        start
    }

    /// Draw into `area`. Returns the cursor position for the terminal.
    pub fn render(
        &self,
        buf: &mut Buffer,
        area: Rect,
        style: Style,
        sel_style: Style,
        placeholder: &str,
        ph_style: Style,
    ) -> (u16, u16) {
        buf.set_style(area, style);
        if self.text.is_empty() {
            buf.set_stringn(area.x, area.y, placeholder, area.width as usize, ph_style);
            return (area.x, area.y);
        }
        let off = self.scroll_offset(area.width);
        let mut x = area.x;
        let mut cursor_x = area.x;
        for (i, c) in self.text.chars().enumerate().skip(off) {
            if i == self.cursor {
                cursor_x = x;
            }
            let w = c.width().unwrap_or(1) as u16;
            if x + w > area.x + area.width {
                break;
            }
            let st = if self.all_selected { sel_style } else { style };
            buf.set_stringn(x, area.y, c.to_string(), w as usize, st);
            x += w.max(1);
        }
        if self.cursor >= self.text.chars().count() {
            cursor_x = x;
        }
        (cursor_x.min(area.x + area.width.saturating_sub(1)), area.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(c: KeyCode) -> KeyEvent {
        KeyEvent::new(c, KeyModifiers::NONE)
    }

    #[test]
    fn editing() {
        let mut i = Input::default();
        for c in "helo".chars() {
            i.key(key(KeyCode::Char(c)));
        }
        i.key(key(KeyCode::Left));
        i.key(key(KeyCode::Char('l')));
        assert_eq!(i.text, "hello");
        i.key(key(KeyCode::Home));
        i.key(key(KeyCode::Delete));
        assert_eq!(i.text, "ello");
        i.select_all();
        i.key(key(KeyCode::Char('x')));
        assert_eq!(i.text, "x");
    }
}
