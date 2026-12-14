//! PyO3 bindings for the `audio_utils` core crate.
//!
//! The Python package is a thin shell over this module (`audio_utils._core`);
//! most audio/IO logic remains in Python (pydub, ffmpeg, mutagen, pyaudio, etc.).

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

pyo3::create_exception!(_core, AudioUtilsError, PyRuntimeError, "audio_utils core error");

fn to_pyerr(err: audio_utils::Error) -> PyErr {
    AudioUtilsError::new_err(err.to_string())
}

type PyResult<T> = Result<T, PyErr>;

fn conv<T>(r: audio_utils::Result<T>) -> PyResult<T> {
    r.map_err(to_pyerr)
}

/// Example placeholder: currently no pure core functions are exposed.
/// Add Rust implementations here when porting pure logic.
#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("AudioUtilsError", m.py().get_type::<AudioUtilsError>())?;
    Ok(())
}
