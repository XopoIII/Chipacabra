//! Decoding of command output captured from external processes.
//!
//! Windows console programs write in the console OEM code page when stdout is
//! redirected. On Russian Windows that is CP866, not UTF-8, so decoding those
//! bytes as UTF-8 lossily used to turn localised winget and installer messages
//! into replacement characters. Valid UTF-8 (macOS, Linux, WSL) is returned as
//! is; other bytes are decoded as CP866.

use std::borrow::Cow;

/// CP866 characters for bytes `0x80..=0xFF`.
const CP866_HIGH: [char; 128] = [
    '\u{0410}', '\u{0411}', '\u{0412}', '\u{0413}', '\u{0414}', '\u{0415}', '\u{0416}', '\u{0417}',
    '\u{0418}', '\u{0419}', '\u{041A}', '\u{041B}', '\u{041C}', '\u{041D}', '\u{041E}', '\u{041F}',
    '\u{0420}', '\u{0421}', '\u{0422}', '\u{0423}', '\u{0424}', '\u{0425}', '\u{0426}', '\u{0427}',
    '\u{0428}', '\u{0429}', '\u{042A}', '\u{042B}', '\u{042C}', '\u{042D}', '\u{042E}', '\u{042F}',
    '\u{0430}', '\u{0431}', '\u{0432}', '\u{0433}', '\u{0434}', '\u{0435}', '\u{0436}', '\u{0437}',
    '\u{0438}', '\u{0439}', '\u{043A}', '\u{043B}', '\u{043C}', '\u{043D}', '\u{043E}', '\u{043F}',
    '\u{2591}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{2561}', '\u{2562}', '\u{2556}',
    '\u{2555}', '\u{2563}', '\u{2551}', '\u{2557}', '\u{255D}', '\u{255C}', '\u{255B}', '\u{2510}',
    '\u{2514}', '\u{2534}', '\u{252C}', '\u{251C}', '\u{2500}', '\u{253C}', '\u{255E}', '\u{255F}',
    '\u{255A}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256C}', '\u{2567}',
    '\u{2568}', '\u{2564}', '\u{2565}', '\u{2559}', '\u{2558}', '\u{2552}', '\u{2553}', '\u{256B}',
    '\u{256A}', '\u{2518}', '\u{250C}', '\u{2588}', '\u{2584}', '\u{258C}', '\u{2590}', '\u{2580}',
    '\u{0440}', '\u{0441}', '\u{0442}', '\u{0443}', '\u{0444}', '\u{0445}', '\u{0446}', '\u{0447}',
    '\u{0448}', '\u{0449}', '\u{044A}', '\u{044B}', '\u{044C}', '\u{044D}', '\u{044E}', '\u{044F}',
    '\u{0401}', '\u{0451}', '\u{0404}', '\u{0454}', '\u{0407}', '\u{0457}', '\u{040E}', '\u{045E}',
    '\u{00B0}', '\u{2219}', '\u{00B7}', '\u{221A}', '\u{2116}', '\u{00A4}', '\u{25A0}', '\u{00A0}',
];

/// Decodes captured stdout/stderr bytes without corrupting OEM text.
///
/// Windows tools such as `wsl.exe` print UTF-16LE with or without a BOM.
/// Those bytes are detected before UTF-8/CP866 because plain ASCII halves of
/// UTF-16 text are valid UTF-8 (and contain NUL bytes).
pub fn decode_console(bytes: &[u8]) -> Cow<'_, str> {
    if let Some(text) = decode_utf16(bytes) {
        return Cow::Owned(text);
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Cow::Borrowed(text);
    }
    let mut decoded = String::with_capacity(bytes.len());
    for byte in bytes {
        if *byte < 0x80 {
            decoded.push(char::from(*byte));
        } else {
            decoded.push(CP866_HIGH[usize::from(*byte - 0x80)]);
        }
    }
    Cow::Owned(decoded)
}

/// Decodes UTF-16 with a BOM or BOM-less UTF-16 with NUL bytes on one byte parity.
fn decode_utf16(bytes: &[u8]) -> Option<String> {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return Some(decode_utf16_units(rest, true));
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return Some(decode_utf16_units(rest, false));
    }
    if bytes.len() < 4 || !bytes.len().is_multiple_of(2) {
        return None;
    }
    let little_nuls = bytes
        .iter()
        .enumerate()
        .filter(|(index, byte)| **byte == 0 && index % 2 == 1)
        .count();
    let big_nuls = bytes
        .iter()
        .enumerate()
        .filter(|(index, byte)| **byte == 0 && index % 2 == 0)
        .count();
    let total_nuls = bytes
        .iter()
        .map(|byte| usize::from(*byte == 0))
        .sum::<usize>();
    if total_nuls == 0 {
        return None;
    }
    let little = little_nuls == total_nuls;
    let big = big_nuls == total_nuls;
    if little == big {
        return None;
    }
    let text = decode_utf16_units(bytes, little);
    is_plausible_text(&text).then_some(text)
}

/// Decodes 2-byte UTF-16 units with the selected byte order.
fn decode_utf16_units(bytes: &[u8], little_endian: bool) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            if little_endian {
                u16::from_le_bytes(*pair)
            } else {
                u16::from_be_bytes(*pair)
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

/// Whether decoded text looks like console output rather than arbitrary bytes.
fn is_plausible_text(text: &str) -> bool {
    !text.is_empty()
        && !text.contains('\0')
        && text
            .chars()
            .all(|character| !character.is_control() || matches!(character, '\n' | '\r' | '\t'))
}

/// Converts HTML, escaped HTML or Markdown release notes into clean plain text
/// suitable for terminals (`cpc show` and TUI inspector).
pub fn format_release_notes_plain(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let decoded = if !trimmed.contains('<') && trimmed.contains("&lt;") {
        decode_html_entities(trimmed)
    } else {
        trimmed.to_owned()
    };
    if !looks_like_html(&decoded) {
        return decode_html_entities(&decoded);
    }
    let stripped = strip_html_to_plain(&decoded);
    let collapsed = collapse_blank_lines(&decode_html_entities(&stripped));
    collapsed.trim().to_owned()
}

/// Whether `text` contains HTML tags rather than plain text / pure Markdown.
fn looks_like_html(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "<h1",
        "<h2",
        "<h3",
        "<h4",
        "<p>",
        "<p ",
        "<ul",
        "<ol",
        "<li",
        "<br",
        "<div",
        "<pre",
        "<blockquote",
        "<strong",
        "<em",
        "<a ",
        "</p>",
        "</li>",
        "</h2>",
        "</h3>",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Converts HTML markup into readable terminal text, dropping script/style blocks.
fn strip_html_to_plain(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut idx = 0;
    let mut skip_until: Option<&str> = None;
    while idx < bytes.len() {
        if let Some(end_tag) = skip_until {
            let rest = &html[idx..];
            if let Some(pos) = find_ascii_ci(rest, end_tag) {
                idx += pos + end_tag.len();
                skip_until = None;
                continue;
            }
            break;
        }
        if bytes[idx] == b'<'
            && let Some(rel_end) = html[idx..].find('>')
        {
            let tag_raw = &html[idx + 1..idx + rel_end];
            let tag_name = tag_raw
                .trim()
                .trim_start_matches('/')
                .split(|c: char| c.is_ascii_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            let is_closing = tag_raw.trim_start().starts_with('/');
            idx += rel_end + 1;
            if !is_closing && tag_name == "script" {
                skip_until = Some("</script>");
                continue;
            }
            if !is_closing && tag_name == "style" {
                skip_until = Some("</style>");
                continue;
            }
            emit_html_tag_spacing(&mut out, &tag_name, is_closing);
            continue;
        }
        if let Some(ch) = html[idx..].chars().next() {
            out.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Appends newlines or list bullets matching semantic HTML tags.
fn emit_html_tag_spacing(out: &mut String, tag: &str, closing: bool) {
    match (tag, closing) {
        ("br", _) => out.push('\n'),
        ("li", false) => {
            if !out.ends_with('\n') && !out.is_empty() {
                out.push('\n');
            }
            out.push_str("- ");
        }
        (
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "div" | "ul" | "ol" | "pre"
            | "blockquote" | "tr",
            false,
        ) => {
            if !out.ends_with("\n\n") && !out.is_empty() {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
                if matches!(tag, "h1" | "h2" | "h3" | "p" | "pre" | "blockquote") {
                    out.push('\n');
                }
            }
        }
        (
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "li" | "div" | "pre" | "blockquote"
            | "tr",
            true,
        ) => {
            if !out.ends_with('\n') {
                out.push('\n');
            }
        }
        ("hr", _) => {
            if !out.ends_with('\n') && !out.is_empty() {
                out.push('\n');
            }
            out.push_str("---\n");
        }
        _ => {}
    }
}

/// Case-insensitive ASCII substring search.
fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    haystack.to_ascii_lowercase().find(needle)
}

/// Collapses runs of more than one empty line and trims trailing spaces per line.
fn collapse_blank_lines(text: &str) -> String {
    let mut lines = Vec::new();
    let mut blanks = 0_u8;
    for raw in text.lines() {
        let trimmed = raw.trim_end();
        if trimmed.trim().is_empty() {
            blanks = blanks.saturating_add(1);
            if blanks == 1 && !lines.is_empty() {
                lines.push("");
            }
        } else {
            blanks = 0;
            lines.push(trimmed);
        }
    }
    lines.join("\n")
}

/// Decodes common named and numeric HTML entities.
fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest.find(';')
            && semi <= 12
            && let Some(decoded) = decode_entity(&rest[1..semi])
        {
            out.push_str(&decoded);
            rest = &rest[semi + 1..];
            continue;
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

/// Decodes one HTML entity body (without `&` and `;`).
fn decode_entity(body: &str) -> Option<String> {
    if let Some(hex) = body.strip_prefix("#x").or_else(|| body.strip_prefix("#X")) {
        let code = u32::from_str_radix(hex, 16).ok()?;
        return char::from_u32(code).map(|ch| ch.to_string());
    }
    if let Some(dec) = body.strip_prefix('#') {
        let code = dec.parse::<u32>().ok()?;
        return char::from_u32(code).map(|ch| ch.to_string());
    }
    let mapped = match body.to_ascii_lowercase().as_str() {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => " ",
        "mdash" => "—",
        "ndash" => "–",
        "bull" => "•",
        "hellip" => "…",
        _ => return None,
    };
    Some(mapped.to_owned())
}

/// Formats a Unix timestamp as a UTC `YYYY-MM-DD` date.
#[must_use]
pub fn format_unix_date(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Normalizes an installer or package-manager install date to `YYYY-MM-DD`.
///
/// Accepts `YYYYMMDD`, `YYYY-MM-DD` and `YYYY/MM/DD` (with surrounding whitespace).
/// Returns `None` for missing, placeholder or impossible dates instead of guessing.
#[must_use]
pub fn normalize_install_date(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let digits: String;
    let (year, month, day) = match trimmed.len() {
        8 if trimmed.bytes().all(|byte| byte.is_ascii_digit()) => {
            digits = trimmed.to_owned();
            (&digits[0..4], &digits[4..6], &digits[6..8])
        }
        10 if trimmed
            .as_bytes()
            .get(4)
            .is_some_and(|byte| matches!(byte, b'-' | b'/'))
            && trimmed
                .as_bytes()
                .get(7)
                .is_some_and(|byte| matches!(byte, b'-' | b'/')) =>
        {
            let compact: String = trimmed.chars().filter(char::is_ascii_digit).collect();
            if compact.len() != 8 {
                return None;
            }
            digits = compact;
            (&digits[0..4], &digits[4..6], &digits[6..8])
        }
        _ => return None,
    };
    let year: u32 = year.parse().ok()?;
    let month: u32 = month.parse().ok()?;
    let day: u32 = day.parse().ok()?;
    if !(1970..=2200).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day > max_day {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

#[cfg(test)]
mod tests {
    use super::{decode_console, format_release_notes_plain, normalize_install_date};

    #[test]
    fn keeps_valid_utf8_unchanged() {
        assert_eq!(
            decode_console("\u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}".as_bytes()),
            "\u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}"
        );
    }

    #[test]
    fn decodes_cp866_cyrillic() {
        // "Error" in CP866.
        let bytes = [0x8E, 0xE8, 0xA8, 0xA1, 0xAA, 0xA0];
        assert_eq!(
            decode_console(&bytes),
            "\u{41e}\u{448}\u{438}\u{431}\u{43a}\u{430}"
        );
    }

    #[test]
    fn decodes_mixed_ascii_and_cp866() {
        // "exit 2: Error" in CP866.
        let mut bytes = b"exit 2: ".to_vec();
        bytes.extend_from_slice(&[0x8E, 0xE8, 0xA8, 0xA1, 0xAA, 0xA0]);
        assert_eq!(
            decode_console(&bytes),
            "exit 2: \u{41e}\u{448}\u{438}\u{431}\u{43a}\u{430}"
        );
    }

    #[test]
    fn decodes_utf16le_console_output_without_bom() {
        let expected = "\u{414}\u{438}\u{441}\u{442}\u{440}\u{438}\u{431}\u{443}\u{442}\u{438}\u{432} WSL: Ubuntu\r\n";
        let mut bytes = Vec::new();
        for unit in expected.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_console(&bytes), expected);
    }

    #[test]
    fn decodes_utf16_with_bom_in_both_byte_orders() {
        let text = "WSL: Ubuntu";
        let mut little = vec![0xFF, 0xFE];
        for unit in text.encode_utf16() {
            little.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_console(&little), text);

        let mut big = vec![0xFE, 0xFF];
        for unit in text.encode_utf16() {
            big.extend_from_slice(&unit.to_be_bytes());
        }
        assert_eq!(decode_console(&big), text);
    }

    #[test]
    fn formats_html_and_escaped_release_notes_for_terminals() {
        let html = "<h2>Optimizations</h2><h3>Menu Bar</h3><ul><li>Cached &amp; faster</li></ul><script>evil()</script>";
        let plain = format_release_notes_plain(html);
        assert!(plain.contains("Optimizations"));
        assert!(plain.contains("Menu Bar"));
        assert!(plain.contains("- Cached & faster"));
        assert!(!plain.contains("<h2>"));
        assert!(!plain.contains("evil()"));

        let escaped = "&lt;h2&gt;Fixes&lt;/h2&gt;&lt;ul&gt;&lt;li&gt;Done&lt;/li&gt;&lt;/ul&gt;";
        assert_eq!(format_release_notes_plain(escaped), "Fixes\n- Done");
    }

    #[test]
    fn normalizes_install_dates_and_rejects_placeholders() {
        assert_eq!(
            normalize_install_date("20240115").as_deref(),
            Some("2024-01-15")
        );
        assert_eq!(
            normalize_install_date(" 2024-02-29 ").as_deref(),
            Some("2024-02-29")
        );
        assert_eq!(
            normalize_install_date("2024/12/31").as_deref(),
            Some("2024-12-31")
        );
        assert_eq!(normalize_install_date("2023-02-29"), None);
        assert_eq!(normalize_install_date("2024-13-01"), None);
        assert_eq!(normalize_install_date("00000000"), None);
        assert_eq!(normalize_install_date("unknown"), None);
        assert_eq!(normalize_install_date(""), None);
    }
}
