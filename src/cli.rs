//! Command-line interface definitions and semantic accessors.
//!
//! The [`Args`] type owns the raw flags parsed by `clap`, while helper methods
//! expose their intent in domain terms used by the renderer and runtime loop.

use clap::Parser;

#[allow(clippy::struct_excessive_bools)]
#[derive(Parser, Debug, Clone)]
#[command(name = "nyancat")]
#[command(version = "0.1.0")]
#[command(about = "Terminal Nyancat", long_about = None)]
/// Parsed command-line arguments controlling playback and presentation.
pub struct Args {
    /// Disables the elapsed-time status line.
    #[arg(short = 'n', long = "no-counter", help = "Do not display the timer")]
    pub no_counter: bool,

    /// Prevents setting the terminal title bar text.
    #[arg(short = 's', long = "no-title", help = "Do not set the titlebar text")]
    pub no_title: bool,

    /// Keeps previous frame contents instead of clearing between frames.
    #[arg(
        short = 'e',
        long = "no-clear",
        help = "Do not clear the display between frames"
    )]
    pub no_clear: bool,

    /// Frame pacing delay in milliseconds.
    #[arg(
        short = 'd',
        long = "delay",
        default_value = "90",
        help = "Delay between frames in milliseconds"
    )]
    pub delay: u32,

    /// Optional maximum number of frames to render.
    #[arg(
        short = 'f',
        long = "frames",
        help = "Number of frames to display, 0 for infinite"
    )]
    pub frames: Option<u32>,

    /// Optional top crop boundary in source-frame row coordinates.
    #[arg(
        short = 'r',
        long = "min-rows",
        help = "Crop the animation from the top"
    )]
    pub min_rows: Option<i32>,

    /// Optional bottom crop boundary in source-frame row coordinates.
    #[arg(
        short = 'R',
        long = "max-rows",
        help = "Crop the animation from the bottom"
    )]
    pub max_rows: Option<i32>,

    /// Optional left crop boundary in source-frame column coordinates.
    #[arg(
        short = 'c',
        long = "min-cols",
        help = "Crop the animation from the left"
    )]
    pub min_cols: Option<i32>,

    /// Optional right crop boundary in source-frame column coordinates.
    #[arg(
        short = 'C',
        long = "max-cols",
        help = "Crop the animation from the right"
    )]
    pub max_cols: Option<i32>,

    /// Target auto-crop width in source-frame columns.
    #[arg(
        short = 'W',
        long = "width",
        help = "Crop the animation to the given width"
    )]
    pub width: Option<i32>,

    /// Target auto-crop height in source-frame rows.
    #[arg(
        short = 'H',
        long = "height",
        help = "Crop the animation to the given height"
    )]
    pub height: Option<i32>,

    /// Enables startup introduction text (reserved for compatibility).
    #[arg(
        short = 'i',
        long = "intro",
        help = "Show introduction/information at startup"
    )]
    pub intro: bool,

    #[cfg(feature = "audio-mp3")]
    /// Path to an MP3 file to loop while animating.
    #[arg(
        short = 'a',
        long = "audio",
        help = "Path to MP3 audio file for playback"
    )]
    pub audio: Option<String>,

    #[cfg(feature = "audio-mp3")]
    /// Starts playback muted when audio support is enabled.
    #[arg(short = 'm', long = "mute", help = "Disable sound effects")]
    pub mute: bool,
}

impl Args {
    /// Returns whether the elapsed-time counter should be displayed.
    pub fn show_counter(&self) -> bool {
        !self.no_counter
    }

    /// Returns whether window-title escape sequences should be emitted.
    pub fn set_title(&self) -> bool {
        !self.no_title
    }

    /// Returns whether each frame should repaint the background first.
    pub fn clear_screen(&self) -> bool {
        !self.no_clear
    }

    /// Returns configured frame delay in milliseconds.
    pub fn delay_ms(&self) -> u64 {
        u64::from(self.delay)
    }

    /// Returns optional frame-count limit.
    pub fn frame_count(&self) -> Option<u32> {
        self.frames
    }

    /// Returns optional top crop boundary.
    pub fn min_row(&self) -> Option<i32> {
        self.min_rows
    }

    /// Returns optional bottom crop boundary.
    pub fn max_row(&self) -> Option<i32> {
        self.max_rows
    }

    /// Returns optional left crop boundary.
    pub fn min_col(&self) -> Option<i32> {
        self.min_cols
    }

    /// Returns optional right crop boundary.
    pub fn max_col(&self) -> Option<i32> {
        self.max_cols
    }

    /// Returns requested auto-crop width.
    pub fn auto_width(&self) -> Option<i32> {
        self.width
    }

    /// Returns requested auto-crop height.
    pub fn auto_height(&self) -> Option<i32> {
        self.height
    }

    /// Returns whether auto-crop width mode is active.
    pub fn use_auto_width(&self) -> bool {
        self.width.is_some()
    }

    /// Returns whether auto-crop height mode is active.
    pub fn use_auto_height(&self) -> bool {
        self.height.is_some()
    }

    #[cfg(feature = "audio-mp3")]
    /// Returns configured audio file path when audio support is enabled.
    pub fn audio_file(&self) -> Option<&String> {
        self.audio.as_ref()
    }

    #[cfg(not(feature = "audio-mp3"))]
    /// Returns no audio file when audio support is disabled at compile time.
    pub fn audio_file(&self) -> Option<&String> {
        let _ = self;
        None
    }

    #[cfg(feature = "audio-mp3")]
    /// Returns whether playback should start muted.
    pub fn is_muted(&self) -> bool {
        self.mute
    }

    #[cfg(not(feature = "audio-mp3"))]
    /// Returns `false` when audio support is disabled at compile time.
    pub fn is_muted(&self) -> bool {
        let _ = self;
        false
    }
}
