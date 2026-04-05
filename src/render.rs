//! Rendering pipeline for converting frame glyphs into terminal escape bytes.
//!
//! The renderer computes crop bounds from CLI and terminal size, prebuilds
//! run-length encoded rows for each animation frame, and emits centered output.

use crate::animation::{FRAME_HEIGHT, FRAME_WIDTH, FRAMES};
use crate::cli::Args;
use crate::palette::Palette;
use crate::time_line::generate_counter_line;

#[derive(Clone, Copy, Debug)]
/// Inclusive/exclusive crop rectangle in source-frame coordinates.
pub struct CropBounds {
    /// First row included in the crop.
    pub min_row: i32,
    /// First row excluded from the crop.
    pub max_row: i32,
    /// First column included in the crop.
    pub min_col: i32,
    /// First column excluded from the crop.
    pub max_col: i32,
}

impl CropBounds {
    /// Builds crop bounds from CLI options and current terminal geometry.
    pub fn from_config(args: &Args, term_width: u16, term_height: u16) -> Self {
        let frame_width = i32::try_from(FRAME_WIDTH).expect("frame width fits i32");
        let frame_height = i32::try_from(FRAME_HEIGHT).expect("frame height fits i32");

        let mut min_row: i32;
        let mut max_row: i32;
        let mut min_col: i32;
        let mut max_col: i32;

        let use_auto_width = args.use_auto_width();
        let use_auto_height = args.use_auto_height();
        let auto_mode = !use_auto_width
            && !use_auto_height
            && args.min_col().is_none()
            && args.max_col().is_none()
            && args.min_row().is_none()
            && args.max_row().is_none();

        if let Some(mr) = args.min_row() {
            min_row = mr;
        } else {
            min_row = 0;
        }

        if let Some(mr) = args.max_row() {
            max_row = mr;
        } else {
            max_row = frame_height;
        }

        if let Some(mc) = args.min_col() {
            min_col = mc;
        } else {
            min_col = 0;
        }

        if let Some(mc) = args.max_col() {
            max_col = mc;
        } else {
            max_col = frame_width;
        }

        if use_auto_width {
            let w = args.auto_width().expect("auto width exists when enabled");
            min_col = i32::midpoint(frame_width, -w);
            max_col = i32::midpoint(frame_width, w);
        }

        if use_auto_height {
            let h = args.auto_height().expect("auto height exists when enabled");
            let terminal_height = i32::from(term_height.saturating_sub(1));
            let effective_height = h.min(terminal_height);
            min_row = i32::midpoint(frame_height, -effective_height);
            max_row = i32::midpoint(frame_height, effective_height);
        }

        if auto_mode {
            let effective_width = i32::from(term_width / 2);
            let effective_height = i32::from(term_height.saturating_sub(1));

            if args.min_row().is_none() && args.max_row().is_none() {
                min_row = i32::midpoint(frame_height, -effective_height);
                max_row = i32::midpoint(frame_height, effective_height);
            }

            if args.min_col().is_none() && args.max_col().is_none() {
                min_col = i32::midpoint(frame_width, -effective_width);
                max_col = i32::midpoint(frame_width, effective_width);
            }
        }

        if !auto_mode {
            let mut rows_adjusted =
                Self::normalize_axis(&mut min_row, &mut max_row, frame_height, true);
            let mut cols_adjusted =
                Self::normalize_axis(&mut min_col, &mut max_col, frame_width, true);

            rows_adjusted = rows_adjusted
                || Self::normalize_axis(&mut min_row, &mut max_row, frame_height, false);
            cols_adjusted = cols_adjusted
                || Self::normalize_axis(&mut min_col, &mut max_col, frame_width, false);

            if cfg!(debug_assertions) && (rows_adjusted || cols_adjusted) {
                eprintln!(
                    "debug: normalized crop bounds to rows {min_row}..{max_row} cols {min_col}..{max_col} for terminal {term_width}x{term_height}"
                );
            }

            debug_assert!(min_row >= 0 && max_row <= frame_height && min_row < max_row);
            debug_assert!(min_col >= 0 && max_col <= frame_width && min_col < max_col);
        }

        debug_assert!(min_row < max_row);
        debug_assert!(min_col < max_col);

        CropBounds {
            min_row,
            max_row,
            min_col,
            max_col,
        }
    }

    /// Normalizes one axis, optionally clamping to valid frame limits.
    ///
    /// Returns `true` when the bounds were adjusted.
    fn normalize_axis(min: &mut i32, max: &mut i32, limit: i32, clamp: bool) -> bool {
        let original_min = *min;
        let original_max = *max;

        if clamp {
            *min = (*min).clamp(0, limit);
            *max = (*max).clamp(0, limit);
        }

        if *min >= *max {
            *min = 0;
            *max = limit;
        }

        *min != original_min || *max != original_max
    }

    /// Returns cropped width in source-frame columns.
    pub fn width(&self) -> usize {
        usize::try_from(self.max_col - self.min_col).expect("crop width is non-negative")
    }

    /// Returns cropped height in source-frame rows.
    pub fn height(&self) -> usize {
        usize::try_from(self.max_row - self.min_row).expect("crop height is non-negative")
    }
}

#[derive(Clone)]
/// Precomputed render instructions for one animation frame.
pub struct RenderPlan {
    /// Per-row run-length encoded color spans.
    pub runs: Vec<Vec<ColorRun>>,
    /// Rendered frame width in source-frame columns.
    pub width: usize,
}

#[derive(Clone, Copy, Debug)]
/// Continuous span of identical color symbols in one rendered row.
pub struct ColorRun {
    /// Source glyph byte that identifies the palette color.
    pub color_idx: u8,
    /// Number of source columns in the run.
    pub len: usize,
}

/// Converts animation frames into terminal-ready byte buffers.
pub struct Renderer {
    /// Glyph-to-color mapping used for all frames.
    palette: Palette,
    /// Precomputed render plans for each animation frame.
    frame_plans: Vec<RenderPlan>,
    /// Active crop bounds defining visible source area.
    crop: CropBounds,
    /// Last known terminal width used for centering.
    term_width: u16,
    /// Last known terminal height used for auto-crop and counter line.
    term_height: u16,
}

impl Renderer {
    /// Creates a renderer, initializes palette, and prebuilds frame plans.
    pub fn new(args: &Args, term_width: u16, term_height: u16) -> Self {
        let mut palette = Palette::new();
        palette.init_256();

        let crop = CropBounds::from_config(args, term_width, term_height);

        let mut renderer = Renderer {
            palette,
            frame_plans: Vec::new(),
            crop,
            term_width,
            term_height,
        };

        renderer.rebuild_plans();
        renderer
    }

    /// Samples one source glyph for a frame coordinate.
    ///
    /// Coordinates left of the frame body synthesize rainbow trail colors,
    /// while out-of-bounds samples default to sky background.
    fn sample_color(frame_idx: usize, x: i32, y: i32) -> u8 {
        if y > 23 && y < 43 && x < 0 {
            let mod_x = ((-x + 2) % 16) / 8;
            let phase = if (frame_idx / 2).is_multiple_of(2) {
                mod_x
            } else {
                1 - mod_x
            };
            let rainbow_chars = b",,>>&&&+++###==;;;,,";
            let idx = usize::try_from(phase + y - 23).expect("rainbow index is non-negative");
            if idx < rainbow_chars.len() {
                return rainbow_chars[idx];
            }
            return b',';
        }

        let frame_height = i32::try_from(FRAME_HEIGHT).expect("frame height fits i32");
        let frame_width = i32::try_from(FRAME_WIDTH).expect("frame width fits i32");
        if x < 0 || y < 0 || y >= frame_height || x >= frame_width {
            return b',';
        }

        let frame = FRAMES[frame_idx];
        let y_idx = usize::try_from(y).expect("row index is non-negative");
        let row = frame[y_idx];
        let bytes = row.as_bytes();
        let x_idx = usize::try_from(x).expect("column index is non-negative");
        if x_idx < bytes.len() {
            return bytes[x_idx];
        }
        b','
    }

    /// Rebuilds run-length encoded render plans for all animation frames.
    pub fn rebuild_plans(&mut self) {
        let frame_count = FRAMES.len();
        self.frame_plans.clear();
        self.frame_plans.reserve(frame_count);

        for frame_idx in 0..frame_count {
            let mut runs = Vec::with_capacity(self.crop.height());

            for row in self.crop.min_row..self.crop.max_row {
                let mut row_runs = Vec::new();
                let mut prev_color_idx: Option<u8> = None;
                let mut run_len: usize = 0;

                for col in self.crop.min_col..self.crop.max_col {
                    let color_idx = Self::sample_color(frame_idx, col, row);

                    if Some(color_idx) == prev_color_idx {
                        run_len += 1;
                    } else {
                        if let Some(prev) = prev_color_idx
                            && run_len > 0
                        {
                            row_runs.push(ColorRun {
                                color_idx: prev,
                                len: run_len,
                            });
                        }
                        prev_color_idx = Some(color_idx);
                        run_len = 1;
                    }
                }

                if let Some(prev) = prev_color_idx
                    && run_len > 0
                {
                    row_runs.push(ColorRun {
                        color_idx: prev,
                        len: run_len,
                    });
                }

                runs.push(row_runs);
            }

            self.frame_plans.push(RenderPlan {
                width: self.crop.width(),
                runs,
            });
        }
    }

    /// Updates terminal geometry and rebuilds plans if dimensions changed.
    ///
    /// Returns `true` when a rebuild occurred.
    pub fn update_geometry(&mut self, args: &Args, term_width: u16, term_height: u16) -> bool {
        if term_width != self.term_width || term_height != self.term_height {
            self.term_width = term_width;
            self.term_height = term_height;
            self.crop = CropBounds::from_config(args, term_width, term_height);
            self.rebuild_plans();
            true
        } else {
            false
        }
    }

    /// Renders a frame into `frame_buf` and returns written byte count.
    ///
    /// The frame is horizontally centered, optionally includes a centered timer
    /// line, and uses `clear_screen` to control full-background repainting.
    pub fn render_frame(
        &self,
        frame_idx: usize,
        frame_buf: &mut Vec<u8>,
        counter: Option<u64>,
        clear_screen: bool,
    ) -> usize {
        frame_buf.clear();

        if clear_screen {
            frame_buf.extend_from_slice(b"\x1b[48;5;17m\x1b[H");
        } else {
            frame_buf.extend_from_slice(b"\x1b[H");
        }

        let plan = &self.frame_plans[frame_idx % self.frame_plans.len()];
        let rendered_width = plan.width * 2;
        let left_padding = usize::from(self.term_width).saturating_sub(rendered_width) / 2;
        let sky_bg = self
            .palette
            .get(',')
            .map_or(&b"\x1b[48;5;17m"[..], |color| color.ansi_256_bg());

        let total_width = usize::from(self.term_width);
        let content_width = left_padding + plan.width * 2;
        let right_padding = total_width.saturating_sub(content_width);

        for row_runs in &plan.runs {
            frame_buf.extend_from_slice(sky_bg);
            for _ in 0..left_padding {
                frame_buf.push(b' ');
            }

            for run in row_runs {
                let c = run.color_idx as char;
                if let Some(color) = self.palette.get(c) {
                    let bg = color.ansi_256_bg();
                    frame_buf.extend_from_slice(bg);
                    for _ in 0..run.len {
                        frame_buf.extend_from_slice(b"  ");
                    }
                } else {
                    for _ in 0..run.len {
                        frame_buf.extend_from_slice(b"  ");
                    }
                }
            }

            if right_padding > 0 {
                frame_buf.extend_from_slice(sky_bg);
                for _ in 0..right_padding {
                    frame_buf.push(b' ');
                }
            }
            frame_buf.push(b'\n');
        }

        if let Some(seconds) = counter {
            let status_line = generate_counter_line(seconds, total_width);
            frame_buf.extend_from_slice(sky_bg);
            frame_buf.extend_from_slice(status_line.as_bytes());
            frame_buf.push(b'\n');
        }

        frame_buf.len()
    }
}
