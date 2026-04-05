//! Low-level terminal lifecycle and frame output management.
//!
//! This module owns alternate-screen setup/teardown, cursor visibility, and
//! byte-level frame writes to avoid extra formatting overhead per frame.

use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode},
};
use std::io::{self, Write};

/// Terminal handle that keeps rendering in an alternate screen buffer.
pub struct Terminal {
    /// Shared stdout stream used for all escape sequences and frame data.
    stdout: io::Stdout,
}

impl Terminal {
    /// Enters raw mode and initializes the alternate screen for animation.
    pub fn new(clear_screen: bool) -> Self {
        enable_raw_mode().ok();

        let mut stdout = io::stdout();
        stdout.write_all(b"\x1b[?1049h").ok();
        execute!(stdout, Hide).ok();

        if clear_screen {
            stdout.write_all(b"\x1b[48;5;17m\x1b[2J\x1b[H").ok();
        } else {
            stdout.write_all(b"\x1b[H").ok();
        }

        stdout.flush().ok();

        Terminal { stdout }
    }

    /// Sets terminal/window title using common control-sequence variants.
    pub fn set_title(&mut self, title: &str) {
        self.stdout.write_all(b"\x1bk").ok();
        self.stdout.write_all(title.as_bytes()).ok();
        self.stdout.write_all(b"\x1b\\").ok();

        self.stdout.write_all(b"\x1b]1;").ok();
        self.stdout.write_all(title.as_bytes()).ok();
        self.stdout.write_all(b"\x1b\\").ok();

        self.stdout.write_all(b"\x1b]2;").ok();
        self.stdout.write_all(title.as_bytes()).ok();
        self.stdout.write_all(b"\x1b\\").ok();

        self.stdout.flush().ok();
    }

    /// Writes a full frame and flushes output to keep animation smooth.
    ///
    /// Newlines are translated to CRLF to support terminals that require
    /// carriage returns for correct cursor positioning.
    pub fn write_frame(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.contains(&b'\n') {
            let mut translated = Vec::with_capacity(data.len() + data.len() / 8);
            for &byte in data {
                if byte == b'\n' {
                    translated.push(b'\r');
                }
                translated.push(byte);
            }
            self.stdout.write_all(&translated)?;
        } else {
            self.stdout.write_all(data)?;
        }
        self.stdout.flush()?;
        Ok(data.len())
    }
}

impl Drop for Terminal {
    /// Restores terminal state when rendering ends or the process exits.
    fn drop(&mut self) {
        self.stdout.write_all(b"\x1b[0m").ok();
        self.stdout.write_all(b"\x1b[?1049l").ok();
        execute!(self.stdout, Show).ok();
        self.stdout.flush().ok();
        disable_raw_mode().ok();
    }
}
