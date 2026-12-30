use super::*;
use text::CharIndex;

// Nie dekodujemy ciągów „⟨U+…⟩” wpisanych dosłownie. Znacznik i znak
// oryginalny zajmują różne liczby pozycji w edytorze.
#[derive(Default)]
pub struct Address {
    pub original: String,
    shown: String,
}
impl Address {
    pub fn set(&mut self, url: &str) {
        self.original = url.to_owned();
        self.shown = visible(url);
    }
    fn offset(&self, col: CharIndex, end: bool) -> usize {
        let mut at = 0;
        for (byte, c) in self.original.char_indices() {
            let len = if marked(c) { visible(&c.to_string()).chars().count() } else { 1 };
            if col.0 == at {
                return byte;
            }
            if col.0 < at + len {
                return byte + if end { c.len_utf8() } else { 0 };
            }
            at += len;
        }
        self.original.len()
    }
}
impl TextBuffer for Address {
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        &self.shown
    }
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Self>()
    }
    fn insert_text(&mut self, text: &str, index: CharIndex) -> usize {
        let at = self.offset(index, true);
        self.original.insert_str(at, text);
        self.shown = visible(&self.original);
        visible(text).chars().count()
    }
    fn delete_char_range(&mut self, range: std::ops::Range<CharIndex>) {
        if range.is_empty() {
            return;
        }
        let bytes = self.offset(range.start, false)..self.offset(range.end, true);
        self.original.replace_range(bytes, "");
        self.shown = visible(&self.original);
    }
}
fn marked(c: char) -> bool {
    c != ' '
        && (c.is_whitespace()
            || c.is_control()
            || matches!(c as u32,
        0xad|0x34f|0x61c|0x115f|0x1160|0x17b4..=0x17b5|0x180b..=0x180f|
        0x200b..=0x200f|0x202a..=0x202e|0x2060..=0x206f|0x2800|0x3164|0xfe00..=0xfe0f|
        0xfeff|0xffa0|0xfff9..=0xfffb|0xe0000..=0xe007f|0xe0100..=0xe01ef))
}
pub fn visible(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if marked(c) { out.push_str(&format!("⟨U+{:04X}⟩", c as u32)) } else { out.push(c) }
    }
    out
}
#[test]
fn pasted_url() {
    let mut a = Address::default();
    a.insert_text("> ż\u{a0}a⟨U+00A0⟩", CharIndex(0));
    assert_eq!(a.as_str(), "> ż⟨U+00A0⟩a⟨U+00A0⟩");
    assert_eq!(a.original, "> ż\u{a0}a⟨U+00A0⟩");
    a.delete_char_range(CharIndex(4)..CharIndex(5));
    assert_eq!(a.original, "> ża⟨U+00A0⟩");
}
