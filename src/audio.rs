//! Optional MP3 playback runtime used when the `audio-mp3` feature is enabled.

#[cfg(feature = "audio-mp3")]
use crate::cli::Args;

#[cfg(feature = "audio-mp3")]
use rodio::{Decoder, OutputStream, Sink, Source};
#[cfg(feature = "audio-mp3")]
use std::fs::File;
#[cfg(feature = "audio-mp3")]
use std::io::BufReader;

#[cfg(feature = "audio-mp3")]
/// Manages background audio stream lifecycle and mute state.
pub(crate) struct AudioRuntime {
    /// Path to the requested MP3 file, if provided by CLI flags.
    audio_path: Option<String>,
    /// Whether playback is currently muted.
    muted: bool,
    /// Active stream/sink guard; `None` means no playback is active.
    guard: Option<AudioGuard>,
}

#[cfg(feature = "audio-mp3")]
impl AudioRuntime {
    /// Constructs the audio runtime and starts playback when configured.
    pub(crate) fn new(args: &Args) -> Self {
        let audio_path = args.audio_file().cloned();
        let muted = args.is_muted();
        let guard = if muted {
            None
        } else {
            audio_path.as_deref().and_then(start_audio)
        };

        Self {
            audio_path,
            muted,
            guard,
        }
    }

    /// Toggles mute state and starts/stops playback accordingly.
    pub(crate) fn toggle_mute(&mut self) {
        if self.audio_path.is_none() {
            return;
        }

        self.muted = !self.muted;
        if self.muted {
            self.guard = None;
        } else {
            self.guard = self.audio_path.as_deref().and_then(start_audio);
        }
    }
}

#[cfg(feature = "audio-mp3")]
/// Opens and loops an MP3 file through the default audio output device.
///
/// Returns `None` when device initialization, file I/O, or decoding fails.
fn start_audio(audio_path: &str) -> Option<AudioGuard> {
    let (stream, stream_handle) = match OutputStream::try_default() {
        Ok(output) => output,
        Err(e) => {
            eprintln!("Warning: could not initialize audio output: {e}");
            return None;
        }
    };

    let sink = match Sink::try_new(&stream_handle) {
        Ok(sink) => sink,
        Err(e) => {
            eprintln!("Warning: could not create audio sink: {e}");
            return None;
        }
    };

    let file = match File::open(audio_path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Warning: could not open audio file '{audio_path}': {e}");
            return None;
        }
    };

    let source = match Decoder::new(BufReader::new(file)) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("Warning: could not decode MP3 file '{audio_path}': {e}");
            return None;
        }
    };

    sink.append(source.repeat_infinite());
    sink.play();

    Some(AudioGuard {
        _stream: stream,
        sink,
    })
}

#[cfg(feature = "audio-mp3")]
/// RAII holder keeping stream and sink alive for active playback.
struct AudioGuard {
    /// Output stream must stay alive for the sink to produce audio.
    _stream: OutputStream,
    /// Sink used to queue and control looping playback.
    sink: Sink,
}

#[cfg(feature = "audio-mp3")]
impl Drop for AudioGuard {
    /// Stops playback immediately when the guard is dropped.
    fn drop(&mut self) {
        self.sink.stop();
    }
}
