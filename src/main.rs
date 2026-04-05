//! Executable entry point and top-level runtime loop.
//!
//! This crate wires CLI parsing, terminal lifecycle, frame rendering, optional
//! audio playback, and signal handling into a single interactive animation app.

mod animation;
mod audio;
mod cli;
mod palette;
mod render;
mod terminal;
mod time_line;

#[cfg(feature = "audio-mp3")]
use crate::audio::AudioRuntime;
use clap::Parser;
use cli::Args;
use crossterm::{
    event::{Event, KeyCode, KeyEventKind, poll, read},
    terminal::size,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Stateful runtime for the terminal Nyan Cat animation session.
struct NyanCat {
    /// User configuration parsed from CLI.
    args: Args,
    /// Rendering pipeline and frame precomputation cache.
    renderer: render::Renderer,
    /// Reused byte buffer to avoid per-frame allocations.
    frame_buf: Vec<u8>,
    /// Index of the next source animation frame.
    current_frame: usize,
    /// Number of frames displayed since startup.
    frame_count: u32,
    /// Elapsed-time value shown in the optional status line.
    score: u64,
    /// Session start timestamp used to compute elapsed seconds.
    start_time: Instant,
    /// Most recent terminal width in columns.
    term_width: u16,
    /// Most recent terminal height in rows.
    term_height: u16,
    /// Shared interrupt flag set by signal handlers.
    interrupted: Arc<AtomicBool>,
    #[cfg(feature = "audio-mp3")]
    /// Optional background audio runtime.
    audio: AudioRuntime,
}

impl NyanCat {
    /// Creates a configured runtime using current terminal geometry.
    fn new(args: Args, interrupted: Arc<AtomicBool>) -> Self {
        let (term_width, term_height) = size().unwrap_or((80, 24));

        let args_clone = args.clone();

        NyanCat {
            args,
            renderer: render::Renderer::new(&args_clone, term_width, term_height),
            frame_buf: Vec::with_capacity(16384),
            current_frame: 0,
            frame_count: 0,
            score: 0,
            start_time: Instant::now(),
            term_width,
            term_height,
            interrupted,
            #[cfg(feature = "audio-mp3")]
            audio: AudioRuntime::new(&args_clone),
        }
    }

    /// Runs the animation loop until interrupted, quit, or frame limit reached.
    fn run(&mut self) {
        let delay = Duration::from_millis(self.args.delay_ms());

        let mut terminal = terminal::Terminal::new(self.args.clear_screen());

        if self.args.set_title() {
            terminal.set_title("Nyan Cat");
        }

        loop {
            if self.interrupted.load(Ordering::SeqCst) {
                break;
            }

            if let Some(limit) = self.args.frame_count()
                && self.frame_count >= limit
            {
                break;
            }

            let mut pending_resize: Option<(u16, u16)> = None;
            let mut quit = false;
            #[cfg(feature = "audio-mp3")]
            let mut toggle_mute = false;
            while poll(Duration::ZERO).ok() == Some(true) {
                match read() {
                    Ok(Event::Resize(w, h)) => pending_resize = Some((w, h)),
                    Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => match key.code {
                        KeyCode::Esc | KeyCode::Char('q' | 'Q') => {
                            quit = true;
                        }
                        #[cfg(feature = "audio-mp3")]
                        KeyCode::Char('m' | 'M') => {
                            toggle_mute = true;
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
            if quit {
                break;
            }

            #[cfg(feature = "audio-mp3")]
            if toggle_mute {
                self.audio.toggle_mute();
            }

            let now = Instant::now();

            if let Some((w, h)) = pending_resize {
                self.term_width = w;
                self.term_height = h;
                self.renderer.update_geometry(&self.args, w, h);
            }

            let counter = if self.args.show_counter() {
                self.score = now.duration_since(self.start_time).as_secs();
                Some(self.score)
            } else {
                None
            };

            let clear = self.args.clear_screen();
            self.renderer
                .render_frame(self.current_frame, &mut self.frame_buf, counter, clear);
            terminal.write_frame(&self.frame_buf).ok();

            self.frame_count += 1;
            self.current_frame = (self.current_frame + 1) % animation::FRAME_COUNT;

            let elapsed = now.elapsed();
            if let Some(remaining) = delay.checked_sub(elapsed) {
                std::thread::sleep(remaining);
            }
        }
    }
}

/// Program entry point.
///
/// Registers signal handling, parses CLI flags, and executes the animation.
fn main() {
    let interrupted = Arc::new(AtomicBool::new(false));
    let interrupted_clone = interrupted.clone();
    signal_hook::flag::register(signal_hook::consts::SIGINT, interrupted_clone).ok();

    let args = Args::parse();

    #[cfg(not(feature = "audio-mp3"))]
    {
        let _ = args.is_muted();
        let _ = args.audio_file();
    }

    let mut nyan = NyanCat::new(args, interrupted);
    nyan.run();
}
