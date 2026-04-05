//! Utilities for formatting the elapsed-time status line.

/// Builds a centered status line reporting elapsed nyan time.
///
/// The returned string is either padded to exactly `width` columns or truncated
/// when the message would overflow the available terminal width.
pub fn generate_counter_line(seconds: u64, width: usize) -> String {
    if width == 0 {
        return String::new();
    }

    let text = format!("You have nyaned for {seconds} seconds");
    if text.len() >= width {
        return text[..width].to_string();
    }

    let left_padding = (width - text.len()) / 2;
    let right_padding = width - text.len() - left_padding;

    let mut line = String::with_capacity(width);
    line.push_str(&" ".repeat(left_padding));
    line.push_str(&text);
    line.push_str(&" ".repeat(right_padding));
    line
}
