//! Character-to-color palette for terminal background rendering.
//!
//! Animation frames are encoded as ASCII symbols. This module maps each symbol
//! to a precomputed ANSI 256-color background escape sequence for fast writes.

/// Lookup table from byte value to optional palette color.
pub struct Palette {
    /// Dense index by ASCII codepoint.
    colors: [Option<PaletteColor>; 256],
}

#[derive(Clone, Copy)]
/// Encoded ANSI 256-color background escape sequence.
pub struct PaletteColor {
    /// Raw escape bytes written directly into the output buffer.
    escape: &'static [u8],
}

impl PaletteColor {
    /// Constructs a palette color from a terminal 256-color index.
    pub const fn from_idx(idx: u8) -> Self {
        let escape: &'static [u8] = match idx {
            1 => b"\x1b[48;5;1m",
            2 => b"\x1b[48;5;2m",
            3 => b"\x1b[48;5;3m",
            4 => b"\x1b[48;5;4m",
            5 => b"\x1b[48;5;5m",
            6 => b"\x1b[48;5;6m",
            7 => b"\x1b[48;5;7m",
            8 => b"\x1b[48;5;8m",
            9 => b"\x1b[48;5;9m",
            16 => b"\x1b[48;5;16m",
            17 => b"\x1b[48;5;17m",
            18 => b"\x1b[48;5;18m",
            19 => b"\x1b[48;5;19m",
            33 => b"\x1b[48;5;33m",
            118 => b"\x1b[48;5;118m",
            162 => b"\x1b[48;5;162m",
            175 => b"\x1b[48;5;175m",
            196 => b"\x1b[48;5;196m",
            214 => b"\x1b[48;5;214m",
            226 => b"\x1b[48;5;226m",
            230 => b"\x1b[48;5;230m",
            231 => b"\x1b[48;5;231m",
            240 => b"\x1b[48;5;240m",
            _ => b"\x1b[48;5;0m",
        };
        PaletteColor { escape }
    }

    /// Returns the raw ANSI background-color escape bytes.
    pub fn ansi_256_bg(self) -> &'static [u8] {
        self.escape
    }
}

impl Palette {
    /// Creates an empty palette with no character mappings.
    pub const fn new() -> Self {
        Palette {
            colors: [None; 256],
        }
    }

    /// Populates default mappings used by the Nyan Cat frame encoding.
    pub fn init_256(&mut self) {
        self.colors[',' as usize] = Some(PaletteColor::from_idx(17));
        self.colors['.' as usize] = Some(PaletteColor::from_idx(231));
        self.colors['\'' as usize] = Some(PaletteColor::from_idx(16));
        self.colors['@' as usize] = Some(PaletteColor::from_idx(230));
        self.colors['$' as usize] = Some(PaletteColor::from_idx(175));
        self.colors['-' as usize] = Some(PaletteColor::from_idx(162));
        self.colors['>' as usize] = Some(PaletteColor::from_idx(196));
        self.colors['&' as usize] = Some(PaletteColor::from_idx(214));
        self.colors['+' as usize] = Some(PaletteColor::from_idx(226));
        self.colors['#' as usize] = Some(PaletteColor::from_idx(118));
        self.colors['=' as usize] = Some(PaletteColor::from_idx(33));
        self.colors[';' as usize] = Some(PaletteColor::from_idx(19));
        self.colors['*' as usize] = Some(PaletteColor::from_idx(240));
        self.colors['%' as usize] = Some(PaletteColor::from_idx(175));
    }

    /// Looks up the mapped palette color for a frame symbol.
    pub fn get(&self, c: char) -> Option<PaletteColor> {
        self.colors[c as usize]
    }
}
