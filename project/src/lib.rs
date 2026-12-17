pub mod bindings;
pub mod effects;
mod frame;
pub mod path;
pub mod schema;

pub use frame::Frames;
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};
pub const MAX_BYTES: u64 = 1024 * 1024;
pub const PLAYBACK_JS: &str = include_str!("../assets/playback.js");

pub fn load_project(path: &Path) -> io::Result<bindings::Project> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(io::Error::other("saved project exceeds 1 MiB"));
    }
    Ok(serde_json::from_slice(&bytes)?)
}
