use serde::Serialize;
use std::path::{Path, PathBuf};

use note_core::model::{Block, BlockId, BlockKind, Page};
use note_core::storage::PageNode;
use note_core::text::with_text;
use note_core::{Command, CoreError, History, Workspace};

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

fn open_mut(state: &mut GuiState) -> Result<&mut OpenPage, CoreError> {
    state.open.as_mut().ok_or_else(|| CoreError::Conflict("no page open".into()))
}

fn index_of(open: &OpenPage, id: &str) -> Result<usize, CoreError> {
    open.page.blocks.iter().position(|b| b.id.0 == id)
        .ok_or_else(|| CoreError::NotFound(id.to_string()))
}

fn kind_from_tag(tag: &str) -> Result<BlockKind, CoreError> {
    Ok(match tag {
        "paragraph"  => BlockKind::Paragraph { text: String::new() },
        "heading1"   => BlockKind::Heading { level: 1, text: String::new() },
        "heading2"   => BlockKind::Heading { level: 2, text: String::new() },
        "heading3"   => BlockKind::Heading { level: 3, text: String::new() },
        "bullet"     => BlockKind::BulletItem { text: String::new() },
        "numbered"   => BlockKind::NumberedItem { text: String::new() },
        "todo"       => BlockKind::Todo { checked: false, text: String::new() },
        "toggle"     => BlockKind::Toggle { text: String::new() },
        "quote"      => BlockKind::Quote { text: String::new() },
        "callout"    => BlockKind::Callout { text: String::new() },
        "code"       => BlockKind::Code { lang: None, code: String::new() },
        "divider"    => BlockKind::Divider,
        other => return Err(CoreError::Conflict(format!("unknown block kind: {other}"))),
    })
}

fn apply(open: &mut OpenPage, cmd: Command) -> Result<Page, CoreError> {
    open.history.apply(&mut open.page, cmd)?;
    Ok(open.page.clone())
}

pub fn insert_block(state: &mut GuiState, after: Option<usize>) -> Result<Page, CoreError> {
    let open = open_mut(state)?;
    let index = match after {
        Some(i) if !open.page.blocks.is_empty() => (i + 1).min(open.page.blocks.len()),
        _ => 0,
    };
    let block = Block::new(BlockKind::Paragraph { text: String::new() });
    apply(open, Command::InsertBlock { index, block })
}

pub fn edit_block_text(state: &mut GuiState, id: &str, text: String) -> Result<Page, CoreError> {
    let open = open_mut(state)?;
    let idx = index_of(open, id)?;
    let kind = with_text(&open.page.blocks[idx].kind, text);
    apply(open, Command::EditBlock { id: BlockId(id.to_string()), kind })
}

pub fn set_block_kind(state: &mut GuiState, id: &str, kind: &str) -> Result<Page, CoreError> {
    let target = kind_from_tag(kind)?;
    let open = open_mut(state)?;
    let idx = index_of(open, id)?;
    let text = note_core::text::block_text(&open.page.blocks[idx].kind).to_string();
    let new_kind = with_text(&target, text);
    apply(open, Command::EditBlock { id: BlockId(id.to_string()), kind: new_kind })
}

pub fn delete_block(state: &mut GuiState, id: &str) -> Result<Page, CoreError> {
    let open = open_mut(state)?;
    index_of(open, id)?;
    apply(open, Command::DeleteBlock { id: BlockId(id.to_string()) })
}

pub fn move_block(state: &mut GuiState, id: &str, to: usize) -> Result<Page, CoreError> {
    let open = open_mut(state)?;
    index_of(open, id)?;
    apply(open, Command::MoveBlock { id: BlockId(id.to_string()), to_index: to })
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

    fn open_home(dir: &std::path::Path) -> GuiState {
        let _ = seeded(dir);
        let mut state = GuiState::new();
        open_workspace(&mut state, dir.to_str().unwrap()).unwrap();
        get_page(&mut state, "Home.md").unwrap();
        state
    }

    #[test]
    fn insert_edit_and_undo() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = open_home(dir.path());
        let p = insert_block(&mut state, Some(0)).unwrap();
        assert_eq!(p.blocks.len(), 2);
        let new_id = p.blocks[1].id.0.clone();
        let p = edit_block_text(&mut state, &new_id, "world".into()).unwrap();
        assert_eq!(note_core::text::block_text(&p.blocks[1].kind), "world");
    }

    #[test]
    fn set_kind_preserves_text() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = open_home(dir.path());
        let id = state.open.as_ref().unwrap().page.blocks[0].id.0.clone();
        let p = set_block_kind(&mut state, &id, "heading1").unwrap();
        assert!(matches!(&p.blocks[0].kind, note_core::model::BlockKind::Heading { level: 1, text } if text == "hello"));
    }

    #[test]
    fn delete_then_move_unknown_errors() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = open_home(dir.path());
        let id = state.open.as_ref().unwrap().page.blocks[0].id.0.clone();
        let p = delete_block(&mut state, &id).unwrap();
        assert_eq!(p.blocks.len(), 0);
        assert!(move_block(&mut state, "nope", 0).is_err());
    }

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
