use serde::Serialize;
use std::path::{Path, PathBuf};

use note_core::storage::PageNode;
use note_core::{CoreError, History, Workspace};
use note_core::model::Page;

use crate::state::{GuiState, OpenPage};

#[derive(Debug, Clone, Serialize)]
pub struct TreeNode {
    pub id: String,
    pub title: String,
    pub rel_path: String,
    pub depth: usize,
    pub has_children: bool,
}

fn ws<'a>(state: &'a GuiState) -> Result<&'a Workspace, CoreError> {
    state.ws.as_ref().ok_or_else(|| CoreError::Conflict("no workspace open".into()))
}

pub fn open_workspace(state: &mut GuiState, path: &str) -> Result<(), CoreError> {
    let workspace = Workspace::open(path)?;
    state.ws = Some(workspace);
    state.open = None;
    Ok(())
}

pub fn get_tree(state: &GuiState) -> Result<Vec<TreeNode>, CoreError> {
    let tree = ws(state)?.tree()?;
    let mut out = Vec::new();
    flatten(&tree, 0, &mut out);
    Ok(out)
}

pub fn get_page(state: &mut GuiState, rel: &str) -> Result<Page, CoreError> {
    let workspace = state.ws.as_ref().ok_or_else(|| CoreError::Conflict("no workspace open".into()))?;
    let page = workspace.load_page(Path::new(rel))?;
    let returned = page.clone();
    state.open = Some(OpenPage {
        rel_path: PathBuf::from(rel),
        page,
        history: History::new(),
    });
    Ok(returned)
}

fn flatten(nodes: &[PageNode], depth: usize, out: &mut Vec<TreeNode>) {
    for n in nodes {
        out.push(TreeNode {
            id: n.id.0.clone(),
            title: n.title.clone(),
            rel_path: n.rel_path.display().to_string(),
            depth,
            has_children: !n.children.is_empty(),
        });
        flatten(&n.children, depth + 1, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::GuiState;
    use note_core::model::{Block, BlockKind, Page, PageId};
    use note_core::Workspace;
    use std::path::Path;

    pub(crate) fn seeded(dir: &std::path::Path) -> Workspace {
        let mut ws = Workspace::open(dir).unwrap();
        let page = Page {
            id: PageId::new(), title: "Home".into(), created: String::new(),
            updated: String::new(), icon: None,
            blocks: vec![Block::new(BlockKind::Paragraph { text: "hello".into() })],
        };
        ws.save_page(Path::new("Home.md"), &page).unwrap();
        ws
    }

    #[test]
    fn open_then_tree_lists_pages() {
        let dir = tempfile::tempdir().unwrap();
        let _ = seeded(dir.path());
        let mut state = GuiState::new();
        open_workspace(&mut state, dir.path().to_str().unwrap()).unwrap();
        let tree = get_tree(&state).unwrap();
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].title, "Home");
        assert_eq!(tree[0].depth, 0);
        assert!(!tree[0].has_children);
    }

    #[test]
    fn tree_without_workspace_errors() {
        let state = GuiState::new();
        assert!(get_tree(&state).is_err());
    }

    #[test]
    fn get_page_opens_and_returns_blocks() {
        let dir = tempfile::tempdir().unwrap();
        let _ = seeded(dir.path());
        let mut state = GuiState::new();
        open_workspace(&mut state, dir.path().to_str().unwrap()).unwrap();
        let page = get_page(&mut state, "Home.md").unwrap();
        assert_eq!(page.title, "Home");
        assert_eq!(page.blocks.len(), 1);
        assert!(state.open.is_some());
        assert_eq!(state.open.as_ref().unwrap().rel_path, std::path::Path::new("Home.md"));
    }
}
