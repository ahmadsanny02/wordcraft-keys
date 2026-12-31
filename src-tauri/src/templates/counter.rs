use serde::{Deserialize, Serialize};

use super::schema::NumberingScheme;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocumentCounter {
    pub chapter: u32,
    pub sub1: u32,
    pub sub2: u32,
    pub sub3: u32,
    #[serde(default)]
    pub deep: [u32; 5], // levels 5..9
    pub figure: u32,
    pub table: u32,
    pub appendix: u32,
    #[serde(default)]
    pub list_format_idx: usize,
}

impl Default for DocumentCounter {
    fn default() -> Self {
        Self {
            chapter: 0,
            sub1: 0,
            sub2: 0,
            sub3: 0,
            deep: [0; 5],
            figure: 0,
            table: 0,
            appendix: 0,
            list_format_idx: 0,
        }
    }
}

impl DocumentCounter {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn next_chapter(&mut self) -> u32 {
        self.chapter += 1;
        self.sub1 = 0;
        self.sub2 = 0;
        self.sub3 = 0;
        self.deep = [0; 5];
        self.figure = 0;
        self.table = 0;
        self.chapter
    }

    pub fn next_deep_heading(&mut self, level: u8) -> Vec<u32> {
        let lvl = level.clamp(5, 9) as usize;
        if self.chapter == 0 {
            self.chapter = 1;
        }
        if self.sub1 == 0 {
            self.sub1 = 1;
        }
        if self.sub2 == 0 {
            self.sub2 = 1;
        }
        if self.sub3 == 0 {
            self.sub3 = 1;
        }
        let idx = lvl - 5;
        for i in 0..idx {
            if self.deep[i] == 0 {
                self.deep[i] = 1;
            }
        }
        self.deep[idx] += 1;
        for i in (idx + 1)..5 {
            self.deep[i] = 0;
        }
        let mut parts = vec![self.chapter, self.sub1, self.sub2, self.sub3];
        parts.extend_from_slice(&self.deep[..=idx]);
        parts
    }

    pub fn cycle_list_format(&mut self) -> &'static str {
        const FORMATS: &[&str] = &[
            "numbered",
            "numberedParen",
            "upperLetter",
            "lowerLetter",
            "lowerLetterDot",
            "lowerRoman",
        ];
        let fmt = FORMATS[self.list_format_idx % FORMATS.len()];
        self.list_format_idx = (self.list_format_idx + 1) % FORMATS.len();
        fmt
    }

    pub fn next_sub1(&mut self) -> (u32, u32) {
        if self.chapter == 0 {
            self.chapter = 1;
        }
        self.sub1 += 1;
        self.sub2 = 0;
        self.sub3 = 0;
        (self.chapter, self.sub1)
    }

    pub fn next_sub2(&mut self) -> (u32, u32, u32) {
        if self.chapter == 0 {
            self.chapter = 1;
        }
        if self.sub1 == 0 {
            self.sub1 = 1;
        }
        self.sub2 += 1;
        self.sub3 = 0;
        (self.chapter, self.sub1, self.sub2)
    }

    pub fn next_sub3(&mut self) -> (u32, u32, u32, u32) {
        if self.chapter == 0 {
            self.chapter = 1;
        }
        if self.sub1 == 0 {
            self.sub1 = 1;
        }
        if self.sub2 == 0 {
            self.sub2 = 1;
        }
        self.sub3 += 1;
        (self.chapter, self.sub1, self.sub2, self.sub3)
    }

    pub fn next_figure(&mut self) -> (u32, u32) {
        let chap = self.chapter.max(1);
        self.figure += 1;
        (chap, self.figure)
    }

    pub fn next_table(&mut self) -> (u32, u32) {
        let chap = self.chapter.max(1);
        self.table += 1;
        (chap, self.table)
    }

    pub fn next_appendix(&mut self) -> u32 {
        self.appendix += 1;
        self.appendix
    }

    pub fn format_number(n: u32, scheme: &NumberingScheme) -> String {
        match scheme {
            NumberingScheme::None => String::new(),
            NumberingScheme::RomanUpper => to_roman(n),
            NumberingScheme::RomanLower => to_roman(n).to_lowercase(),
            NumberingScheme::Decimal => n.to_string(),
            NumberingScheme::AlphaUpper => to_alpha_upper(n),
            NumberingScheme::AlphaLower => to_alpha_lower(n),
        }
    }

    /// Reconstruct the exact active counter at `caret_para_idx` by scanning
    /// paragraphs from the start of the document up to the caret.
    /// This guarantees that jumping back to `BAB I` (even after `BAB II`/`III` exist)
    /// produces `1.1`, `1.2`, etc. instead of `2.1` or `3.1`.
    pub fn sync_from_blocks(blocks: &[serde_json::Value], caret_para_idx: usize) -> Self {
        let mut c = Self::default();
        for block in blocks {
            let idx = block
                .get("index")
                .and_then(serde_json::Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(usize::MAX);
            if idx > caret_para_idx {
                break;
            }
            let style = block
                .get("style")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let text = block
                .get("text")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .trim();

            if style == "Heading1" || style == "Heading 1" {
                if let Some(chap_num) = parse_bab_chapter_number(text) {
                    c.chapter = chap_num;
                    c.sub1 = 0;
                    c.sub2 = 0;
                    c.sub3 = 0;
                    c.deep = [0; 5];
                    c.figure = 0;
                    c.table = 0;
                    continue;
                }
                if text.to_uppercase().starts_with("LAMPIRAN ") && idx < caret_para_idx {
                    c.appendix += 1;
                    continue;
                }
            }

            if idx >= caret_para_idx {
                continue;
            }

            match style {
                "Heading2" | "Heading 2" => {
                    if text.to_uppercase().starts_with("LAMPIRAN ") {
                        c.appendix += 1;
                        continue;
                    }
                    if c.chapter == 0 {
                        c.chapter = 1;
                    }
                    c.sub1 += 1;
                    c.sub2 = 0;
                    c.sub3 = 0;
                }
                "Heading3" | "Heading 3" => {
                    if c.chapter == 0 {
                        c.chapter = 1;
                    }
                    if c.sub1 == 0 {
                        c.sub1 = 1;
                    }
                    c.sub2 += 1;
                    c.sub3 = 0;
                }
                "Heading4" | "Heading 4" => {
                    if c.chapter == 0 {
                        c.chapter = 1;
                    }
                    if c.sub1 == 0 {
                        c.sub1 = 1;
                    }
                    if c.sub2 == 0 {
                        c.sub2 = 1;
                    }
                    c.sub3 += 1;
                }
                _ => {
                    let lower = text.to_lowercase();
                    if lower.starts_with("gambar ") {
                        c.figure += 1;
                    } else if lower.starts_with("tabel ") {
                        c.table += 1;
                    }
                }
            }
        }
        c
    }
}

pub fn from_roman(s: &str) -> Option<u32> {
    let upper = s.trim().to_uppercase();
    if upper.is_empty() {
        return None;
    }
    let val = |c: char| -> Option<u32> {
        match c {
            'I' => Some(1),
            'V' => Some(5),
            'X' => Some(10),
            'L' => Some(50),
            'C' => Some(100),
            'D' => Some(500),
            'M' => Some(1000),
            _ => None,
        }
    };
    let chars: Vec<char> = upper.chars().collect();
    let mut acc: i32 = 0;
    for i in 0..chars.len() {
        let cur = val(chars[i])? as i32;
        if i + 1 < chars.len() && cur < val(chars[i + 1])? as i32 {
            acc -= cur;
        } else {
            acc += cur;
        }
    }
    if acc > 0 { Some(acc as u32) } else { None }
}

fn parse_bab_chapter_number(text: &str) -> Option<u32> {
    let upper = text.trim().to_uppercase();
    if let Some(rest) = upper.strip_prefix("BAB ") {
        let token = rest.split_whitespace().next()?;
        if let Ok(n) = token.parse::<u32>() {
            return Some(n);
        }
        return from_roman(token);
    }
    // Latin style: "A. PENDAHULUAN"
    let bytes = upper.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_uppercase() && bytes[1] == b'.' {
        return Some((bytes[0] - b'A' + 1) as u32);
    }
    None
}

pub fn to_roman(mut num: u32) -> String {
    if num == 0 {
        return String::new();
    }
    const TABLE: &[(u32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for &(val, sym) in TABLE {
        while num >= val {
            out.push_str(sym);
            num -= val;
        }
    }
    out
}

pub fn to_alpha_upper(mut num: u32) -> String {
    if num == 0 {
        return String::new();
    }
    let mut chars = Vec::new();
    while num > 0 {
        num -= 1;
        chars.push((b'A' + (num % 26) as u8) as char);
        num /= 26;
    }
    chars.into_iter().rev().collect()
}

pub fn to_alpha_lower(num: u32) -> String {
    to_alpha_upper(num).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roman_numerals_work() {
        assert_eq!(to_roman(1), "I");
        assert_eq!(to_roman(4), "IV");
        assert_eq!(to_roman(5), "V");
        assert_eq!(to_roman(9), "IX");
        assert_eq!(to_roman(14), "XIV");
    }

    #[test]
    fn alpha_numerals_work() {
        assert_eq!(to_alpha_upper(1), "A");
        assert_eq!(to_alpha_upper(26), "Z");
        assert_eq!(to_alpha_upper(27), "AA");
        assert_eq!(to_alpha_lower(3), "c");
    }

    #[test]
    fn chapter_resets_sub_counters_and_captions() {
        let mut c = DocumentCounter::default();
        assert_eq!(c.next_chapter(), 1);
        assert_eq!(c.next_sub1(), (1, 1));
        assert_eq!(c.next_sub2(), (1, 1, 1));
        assert_eq!(c.next_figure(), (1, 1));
        assert_eq!(c.next_table(), (1, 1));

        assert_eq!(c.next_chapter(), 2);
        assert_eq!(c.next_sub1(), (2, 1));
        assert_eq!(c.next_figure(), (2, 1));
        assert_eq!(c.next_table(), (2, 1));
    }

    #[test]
    fn sync_from_blocks_tracks_chapter_at_caret_even_when_later_chapters_exist() {
        let blocks = vec![
            serde_json::json!({"index": 0, "style": "Heading1", "text": "BAB I PENDAHULUAN"}),
            serde_json::json!({"index": 1, "style": "Normal", "text": ""}),
            serde_json::json!({"index": 2, "style": "Heading1", "text": "BAB II GAMBARAN UMUM"}),
            serde_json::json!({"index": 3, "style": "Heading1", "text": "BAB III METODE"}),
        ];
        // Caret is at index 1 (under BAB I, even though BAB II and BAB III exist below!)
        let mut synced = DocumentCounter::sync_from_blocks(&blocks, 1);
        assert_eq!(synced.chapter, 1);
        assert_eq!(synced.next_sub1(), (1, 1));
    }
}
