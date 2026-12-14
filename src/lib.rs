//! Core Rust library for audio_utils.
//!
//! Most functionality currently remains in Python glue (pydub/ffmpeg/mutagen/pyaudio/etc.).
//! Pure helpers can be added here over time.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, Error>;
