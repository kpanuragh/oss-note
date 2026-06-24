//! note-core: the shared document model, storage, and command layer.

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
