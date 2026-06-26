use anyhow::{Context, Result};
use note_core::Workspace;

mod action;
mod app;
mod block_text;
mod ui;

fn main() -> Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let ws = Workspace::open(&path).context("failed to open workspace")?;
    let tree = ws.tree().context("failed to read page tree")?;
    println!("Opened workspace at {path}; {} top-level page(s):", tree.len());
    for node in &tree {
        println!("  - {} ({})", node.title, node.rel_path.display());
    }
    Ok(())
}
