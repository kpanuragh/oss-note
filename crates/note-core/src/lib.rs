//! note-core: the shared document model, storage, and command layer.

pub mod model;
pub mod markdown;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
