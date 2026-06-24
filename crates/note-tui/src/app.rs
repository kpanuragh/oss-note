use std::path::{Path, PathBuf};

use note_core::model::Page;
use note_core::storage::PageNode;
use note_core::{CoreError, History, Workspace};

use crate::action::{Focus, Mode};

pub struct OpenPage {
    #[allow(dead_code)]
    pub rel_path: PathBuf,
    pub page: Page,
    #[allow(dead_code)]
    pub history: History,
    pub selected: usize,
    pub dirty: bool,
}

pub struct AppState {
    pub ws: Workspace,
    #[allow(dead_code)]
    pub tree: Vec<PageNode>,
    pub flat_tree: Vec<(usize, PageNode)>,
    #[allow(dead_code)]
    pub sidebar_sel: usize,
    pub open: Option<OpenPage>,
    #[allow(dead_code)]
    pub mode: Mode,
    pub focus: Focus,
    #[allow(dead_code)]
    pub status: String,
    #[allow(dead_code)]
    pub should_quit: bool,
    #[allow(dead_code)]
    pub insert_buf: String,
}

/// Flatten the tree into (depth, node) rows for sidebar rendering and selection.
fn flatten(nodes: &[PageNode], depth: usize, out: &mut Vec<(usize, PageNode)>) {
    for n in nodes {
        out.push((depth, n.clone()));
        flatten(&n.children, depth + 1, out);
    }
}

impl AppState {
    pub fn new(ws: Workspace) -> Result<Self, CoreError> {
        let tree = ws.tree()?;
        let mut flat = Vec::new();
        flatten(&tree, 0, &mut flat);
        Ok(AppState {
            ws,
            tree,
            flat_tree: flat,
            sidebar_sel: 0,
            open: None,
            mode: Mode::Normal,
            focus: Focus::Sidebar,
            status: String::from("Tab: switch pane  /: search  q: quit"),
            should_quit: false,
            insert_buf: String::new(),
        })
    }

    #[allow(dead_code)]
    pub fn refresh_tree(&mut self) -> Result<(), CoreError> {
        self.tree = self.ws.tree()?;
        let mut flat = Vec::new();
        flatten(&self.tree, 0, &mut flat);
        self.flat_tree = flat;
        if self.sidebar_sel >= self.flat_tree.len() {
            self.sidebar_sel = self.flat_tree.len().saturating_sub(1);
        }
        Ok(())
    }

    pub fn open_page(&mut self, rel: &Path) -> Result<(), CoreError> {
        let page = self.ws.load_page(rel)?;
        self.open = Some(OpenPage {
            rel_path: rel.to_path_buf(),
            page,
            history: History::new(),
            selected: 0,
            dirty: false,
        });
        self.focus = Focus::Editor;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use note_core::model::{Block, BlockKind, Page, PageId};
    use note_core::Workspace;
    use std::path::Path;

    fn seeded_ws() -> (tempfile::TempDir, Workspace) {
        let dir = tempfile::tempdir().unwrap();
        let mut ws = Workspace::open(dir.path()).unwrap();
        let page = Page {
            id: PageId::new(),
            title: "Home".into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: vec![Block::new(BlockKind::Paragraph { text: "hello".into() })],
        };
        ws.save_page(Path::new("Home.md"), &page).unwrap();
        (dir, ws)
    }

    #[test]
    fn new_loads_tree() {
        let (_d, ws) = seeded_ws();
        let app = AppState::new(ws).unwrap();
        assert_eq!(app.flat_tree.len(), 1);
        assert_eq!(app.flat_tree[0].1.title, "Home");
        assert!(app.open.is_none());
    }

    #[test]
    fn open_page_loads_blocks() {
        let (_d, ws) = seeded_ws();
        let mut app = AppState::new(ws).unwrap();
        app.open_page(Path::new("Home.md")).unwrap();
        let open = app.open.as_ref().unwrap();
        assert_eq!(open.page.title, "Home");
        assert_eq!(open.page.blocks.len(), 1);
        assert_eq!(open.selected, 0);
        assert!(!open.dirty);
    }
}
