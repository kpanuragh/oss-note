use std::collections::HashSet;
use std::path::{Path, PathBuf};

use note_core::model::{Block, BlockKind, Page};
use note_core::storage::PageNode;
use note_core::{Command, CoreError, History, Workspace};

use crate::action::{Action, Focus, Mode};
use crate::block_text::{block_text, with_text};

pub struct OpenPage {
    pub rel_path: PathBuf,
    pub page: Page,
    pub history: History,
    pub selected: usize,
    pub dirty: bool,
}

pub struct AppState {
    pub ws: Workspace,
    pub tree: Vec<PageNode>,
    pub flat_tree: Vec<(usize, PageNode)>,
    pub collapsed: HashSet<String>,
    pub sidebar_sel: usize,
    pub open: Option<OpenPage>,
    pub mode: Mode,
    pub focus: Focus,
    pub status: String,
    pub should_quit: bool,
    pub insert_buf: String,
    pub slash_sel: usize,
    pub search_query: String,
    pub search_results: Vec<note_core::SearchHit>,
    pub search_sel: usize,
}

/// Recursively flatten the tree into (depth, node) rows, skipping children of
/// nodes whose id is in `collapsed`.
fn flatten_respecting_collapsed(
    nodes: &[PageNode],
    collapsed: &HashSet<String>,
    depth: usize,
    out: &mut Vec<(usize, PageNode)>,
) {
    for n in nodes {
        out.push((depth, n.clone()));
        if !collapsed.contains(&n.id.0) {
            flatten_respecting_collapsed(&n.children, collapsed, depth + 1, out);
        }
    }
}

impl AppState {
    pub fn new(ws: Workspace) -> Result<Self, CoreError> {
        let tree = ws.tree()?;
        let collapsed = HashSet::new();
        let mut flat = Vec::new();
        flatten_respecting_collapsed(&tree, &collapsed, 0, &mut flat);
        Ok(AppState {
            ws,
            tree,
            flat_tree: flat,
            collapsed,
            sidebar_sel: 0,
            open: None,
            mode: Mode::Normal,
            focus: Focus::Sidebar,
            status: String::from("Tab: switch pane  /: search  q: quit"),
            should_quit: false,
            insert_buf: String::new(),
            slash_sel: 0,
            search_query: String::new(),
            search_results: Vec::new(),
            search_sel: 0,
        })
    }

    pub fn refresh_tree(&mut self) -> Result<(), CoreError> {
        self.tree = self.ws.tree()?;
        self.rebuild_flat();
        if self.sidebar_sel >= self.flat_tree.len() {
            self.sidebar_sel = self.flat_tree.len().saturating_sub(1);
        }
        Ok(())
    }

    /// Rebuild `flat_tree` from `tree` + `collapsed` — pure UI state, no I/O.
    fn rebuild_flat(&mut self) {
        let mut flat = Vec::new();
        flatten_respecting_collapsed(&self.tree, &self.collapsed, 0, &mut flat);
        self.flat_tree = flat;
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

    pub fn apply(&mut self, action: Action) {
        if self.mode == Mode::SlashMenu {
            match action {
                Action::MoveUp => return self.slash_move(-1),
                Action::MoveDown => return self.slash_move(1),
                Action::Confirm => return self.slash_confirm(),
                Action::Cancel => {
                    self.mode = Mode::Normal;
                    return;
                }
                _ => {}
            }
        }
        if self.mode == Mode::Search {
            match action {
                Action::InsertChar(c) => {
                    self.search_query.push(c);
                    return self.run_search();
                }
                Action::Backspace => {
                    self.search_query.pop();
                    return self.run_search();
                }
                Action::MoveUp => {
                    return {
                        self.search_sel =
                            clamp_step(self.search_sel, -1, self.search_results.len().max(1));
                    }
                }
                Action::MoveDown => {
                    return {
                        self.search_sel =
                            clamp_step(self.search_sel, 1, self.search_results.len().max(1));
                    }
                }
                Action::Confirm => return self.search_confirm(),
                Action::Cancel => {
                    self.mode = Mode::Normal;
                    return;
                }
                _ => {}
            }
        }
        match action {
            Action::Quit => self.should_quit = true,
            Action::ToggleFocus => {
                self.focus = match self.focus {
                    Focus::Sidebar => Focus::Editor,
                    Focus::Editor => Focus::Sidebar,
                };
            }
            Action::MoveUp => self.move_selection(-1),
            Action::MoveDown => self.move_selection(1),
            Action::Top => self.set_selection(0),
            Action::Bottom => self.set_selection(usize::MAX),
            Action::OpenSelected => {
                if let Some((_, node)) = self.flat_tree.get(self.sidebar_sel).cloned() {
                    if let Err(e) = self.open_page(&node.rel_path) {
                        self.status = format!("open failed: {e}");
                    }
                }
            }
            Action::NewPage => self.new_page(),
            Action::NewBlock => self.new_block(),
            Action::EnterInsert => self.enter_insert(),
            Action::InsertChar(c) => self.insert_buf.push(c),
            Action::Backspace => {
                self.insert_buf.pop();
            }
            Action::Commit => self.commit_insert(),
            Action::Cancel => {
                self.mode = Mode::Normal;
                self.insert_buf.clear();
            }
            Action::DeleteBlock => self.delete_block(),
            Action::MoveBlockUp => self.move_block(-1),
            Action::MoveBlockDown => self.move_block(1),
            Action::Undo => self.history_step(true),
            Action::Redo => self.history_step(false),
            Action::Save => self.save(),
            Action::OpenSlashMenu => self.open_slash_menu(),
            Action::OpenSearch => {
                self.mode = Mode::Search;
                self.search_query.clear();
                self.search_results.clear();
                self.search_sel = 0;
            }
            Action::ToggleExpand => {
                if self.focus == Focus::Sidebar {
                    if let Some((_, node)) = self.flat_tree.get(self.sidebar_sel).cloned() {
                        if !node.children.is_empty() {
                            let id = node.id.0.clone();
                            if self.collapsed.contains(&id) {
                                self.collapsed.remove(&id);
                            } else {
                                self.collapsed.insert(id);
                            }
                            self.rebuild_flat();
                            if self.sidebar_sel >= self.flat_tree.len() {
                                self.sidebar_sel = self.flat_tree.len().saturating_sub(1);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: i64) {
        match self.focus {
            Focus::Sidebar => {
                let n = self.flat_tree.len();
                if n == 0 {
                    return;
                }
                self.sidebar_sel = clamp_step(self.sidebar_sel, delta, n);
            }
            Focus::Editor => {
                if let Some(o) = self.open.as_mut() {
                    let n = o.page.blocks.len();
                    if n == 0 {
                        return;
                    }
                    o.selected = clamp_step(o.selected, delta, n);
                }
            }
        }
    }

    fn set_selection(&mut self, idx: usize) {
        match self.focus {
            Focus::Sidebar => {
                let n = self.flat_tree.len();
                if n > 0 {
                    self.sidebar_sel = idx.min(n - 1);
                }
            }
            Focus::Editor => {
                if let Some(o) = self.open.as_mut() {
                    let n = o.page.blocks.len();
                    if n > 0 {
                        o.selected = idx.min(n - 1);
                    }
                }
            }
        }
    }

    fn new_block(&mut self) {
        let Some(o) = self.open.as_mut() else { return };
        let index = if o.page.blocks.is_empty() {
            0
        } else {
            o.selected + 1
        };
        let block = Block::new(BlockKind::Paragraph {
            text: String::new(),
        });
        if let Err(e) = o
            .history
            .apply(&mut o.page, Command::InsertBlock { index, block })
        {
            self.status = format!("insert failed: {e}");
            return;
        }
        o.selected = index;
        o.dirty = true;
        self.insert_buf.clear();
        self.mode = Mode::Insert;
    }

    fn enter_insert(&mut self) {
        if let Some(o) = self.open.as_ref() {
            if let Some(b) = o.page.blocks.get(o.selected) {
                self.insert_buf = block_text(&b.kind).to_string();
                self.mode = Mode::Insert;
            }
        }
    }

    fn commit_insert(&mut self) {
        let buf = std::mem::take(&mut self.insert_buf);
        self.mode = Mode::Normal;
        let Some(o) = self.open.as_mut() else { return };
        let Some(b) = o.page.blocks.get(o.selected) else {
            return;
        };
        let id = b.id.clone();
        let new_kind = with_text(&b.kind, buf);
        if let Err(e) = o
            .history
            .apply(&mut o.page, Command::EditBlock { id, kind: new_kind })
        {
            self.status = format!("edit failed: {e}");
            return;
        }
        o.dirty = true;
    }

    fn delete_block(&mut self) {
        let Some(o) = self.open.as_mut() else { return };
        let Some(b) = o.page.blocks.get(o.selected) else {
            return;
        };
        let id = b.id.clone();
        if let Err(e) = o.history.apply(&mut o.page, Command::DeleteBlock { id }) {
            self.status = format!("delete failed: {e}");
            return;
        }
        if o.selected >= o.page.blocks.len() {
            o.selected = o.page.blocks.len().saturating_sub(1);
        }
        o.dirty = true;
    }

    fn move_block(&mut self, delta: i64) {
        let Some(o) = self.open.as_mut() else { return };
        let n = o.page.blocks.len();
        if n == 0 {
            return;
        }
        let Some(b) = o.page.blocks.get(o.selected) else {
            return;
        };
        let id = b.id.clone();
        let to = clamp_step(o.selected, delta, n);
        if to == o.selected {
            return;
        }
        if let Err(e) = o
            .history
            .apply(&mut o.page, Command::MoveBlock { id, to_index: to })
        {
            self.status = format!("move failed: {e}");
            return;
        }
        o.selected = to;
        o.dirty = true;
    }

    fn history_step(&mut self, undo: bool) {
        let Some(o) = self.open.as_mut() else { return };
        let res = if undo {
            o.history.undo(&mut o.page)
        } else {
            o.history.redo(&mut o.page)
        };
        match res {
            Ok(changed) => {
                if changed {
                    o.dirty = true;
                    if o.selected >= o.page.blocks.len() {
                        o.selected = o.page.blocks.len().saturating_sub(1);
                    }
                }
            }
            Err(e) => self.status = format!("history failed: {e}"),
        }
    }

    pub const SLASH_KINDS: &'static [BlockKind] = &[
        BlockKind::Paragraph {
            text: String::new(),
        },
        BlockKind::Heading {
            level: 1,
            text: String::new(),
        },
        BlockKind::Heading {
            level: 2,
            text: String::new(),
        },
        BlockKind::Heading {
            level: 3,
            text: String::new(),
        },
        BlockKind::BulletItem {
            text: String::new(),
        },
        BlockKind::NumberedItem {
            text: String::new(),
        },
        BlockKind::Todo {
            checked: false,
            text: String::new(),
        },
        BlockKind::Toggle {
            text: String::new(),
        },
        BlockKind::Quote {
            text: String::new(),
        },
        BlockKind::Callout {
            text: String::new(),
        },
        BlockKind::Code {
            lang: None,
            code: String::new(),
        },
        BlockKind::Divider,
    ];

    fn open_slash_menu(&mut self) {
        if self.open.is_some() {
            self.slash_sel = 0;
            self.mode = Mode::SlashMenu;
        }
    }

    fn slash_move(&mut self, delta: i64) {
        self.slash_sel = clamp_step(self.slash_sel, delta, Self::SLASH_KINDS.len());
    }

    fn slash_confirm(&mut self) {
        let target = Self::SLASH_KINDS[self.slash_sel].clone();
        self.mode = Mode::Normal;
        let Some(o) = self.open.as_mut() else { return };
        let Some(b) = o.page.blocks.get(o.selected) else {
            return;
        };
        let id = b.id.clone();
        // Preserve existing text into the new kind.
        let text = block_text(&b.kind).to_string();
        let new_kind = with_text(&target, text);
        if let Err(e) = o
            .history
            .apply(&mut o.page, Command::EditBlock { id, kind: new_kind })
        {
            self.status = format!("change type failed: {e}");
            return;
        }
        o.dirty = true;
    }

    fn save(&mut self) {
        let Some(rel) = self.open.as_ref().map(|o| o.rel_path.clone()) else {
            return;
        };
        // Disjoint-field borrow: &mut self.ws + &self.open.page, no whole-page clone.
        let result = {
            let o = self.open.as_ref().expect("open is Some, checked above");
            self.ws.save_page(&rel, &o.page)
        };
        match result {
            Ok(()) => {
                if let Some(o) = self.open.as_mut() {
                    o.dirty = false;
                }
                self.status = "saved".into();
                if let Err(e) = self.refresh_tree() {
                    self.status = format!("saved; tree refresh failed: {e}");
                }
            }
            Err(e) => self.status = format!("save failed: {e}"),
        }
    }

    /// Create a new top-level page "Untitled-N.md" and refresh the tree.
    pub fn new_page(&mut self) {
        use note_core::model::{Page, PageId};
        // Pick a non-colliding name.
        let mut n = 1;
        let rel = loop {
            let name = format!("Untitled-{n}.md");
            if !self
                .flat_tree
                .iter()
                .any(|(_, node)| node.rel_path == std::path::Path::new(&name))
            {
                break std::path::PathBuf::from(name);
            }
            n += 1;
        };
        let title = rel
            .file_stem()
            .expect("Untitled name always has a stem")
            .to_string_lossy()
            .to_string();
        let page = Page {
            id: PageId::new(),
            title,
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: Vec::new(),
        };
        if let Err(e) = self.ws.save_page(&rel, &page) {
            self.status = format!("create failed: {e}");
            return;
        }
        if let Err(e) = self.refresh_tree() {
            self.status = format!("created; tree refresh failed: {e}");
            return;
        }
        self.status = format!("created {}", rel.display());
    }

    fn run_search(&mut self) {
        if self.search_query.is_empty() {
            self.search_results.clear();
            self.search_sel = 0;
            return;
        }
        match self.ws.search(&self.search_query) {
            Ok(hits) => {
                self.search_results = hits;
                if self.search_sel >= self.search_results.len() {
                    self.search_sel = self.search_results.len().saturating_sub(1);
                }
            }
            Err(e) => self.status = format!("search failed: {e}"),
        }
    }

    fn search_confirm(&mut self) {
        self.mode = Mode::Normal;
        let Some(hit) = self.search_results.get(self.search_sel).cloned() else {
            return;
        };
        // Find the page's rel_path by matching id in the flattened tree.
        let rel = self
            .flat_tree
            .iter()
            .find(|(_, n)| n.id.0 == hit.page_id)
            .map(|(_, n)| n.rel_path.clone());
        if let Some(rel) = rel {
            if let Err(e) = self.open_page(&rel) {
                self.status = format!("open failed: {e}");
            }
        } else {
            self.status = format!("page {} not in tree", hit.page_id);
        }
    }
}

/// Step an index by delta within [0, len), saturating at the ends.
fn clamp_step(cur: usize, delta: i64, len: usize) -> usize {
    let max = len.saturating_sub(1) as i64;
    let next = (cur as i64 + delta).clamp(0, max);
    next as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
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
            blocks: vec![Block::new(BlockKind::Paragraph {
                text: "hello".into(),
            })],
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

    #[test]
    fn new_block_then_type_then_commit_adds_block() {
        let (_d, ws) = seeded_ws();
        let mut app = AppState::new(ws).unwrap();
        app.open_page(std::path::Path::new("Home.md")).unwrap();
        let before = app.open.as_ref().unwrap().page.blocks.len();

        app.apply(Action::NewBlock);
        for c in "world".chars() {
            app.apply(Action::InsertChar(c));
        }
        app.apply(Action::Commit);

        let page = &app.open.as_ref().unwrap().page;
        assert_eq!(page.blocks.len(), before + 1);
        let last = page.blocks.last().unwrap();
        assert_eq!(crate::block_text::block_text(&last.kind), "world");
        assert!(app.open.as_ref().unwrap().dirty);
    }

    #[test]
    fn undo_removes_the_new_block() {
        let (_d, ws) = seeded_ws();
        let mut app = AppState::new(ws).unwrap();
        app.open_page(std::path::Path::new("Home.md")).unwrap();
        let before = app.open.as_ref().unwrap().page.blocks.len();
        app.apply(Action::NewBlock);
        app.apply(Action::Commit); // commit empty edit, still added a block
        assert_eq!(app.open.as_ref().unwrap().page.blocks.len(), before + 1);
        app.apply(Action::Undo); // undo the edit
        app.apply(Action::Undo); // undo the insert
        assert_eq!(app.open.as_ref().unwrap().page.blocks.len(), before);
    }

    #[test]
    fn slash_menu_changes_block_kind_keeping_text() {
        let (_d, ws) = seeded_ws();
        let mut app = AppState::new(ws).unwrap();
        app.open_page(std::path::Path::new("Home.md")).unwrap();
        app.focus = crate::action::Focus::Editor;
        app.open.as_mut().unwrap().selected = 0; // the "hello" paragraph

        app.apply(crate::action::Action::OpenSlashMenu);
        assert_eq!(app.mode, crate::action::Mode::SlashMenu);
        // move to the Heading 1 entry
        let target = AppState::SLASH_KINDS
            .iter()
            .position(|k| matches!(k, note_core::model::BlockKind::Heading { level: 1, .. }))
            .unwrap();
        for _ in 0..target {
            app.apply(crate::action::Action::MoveDown);
        }
        app.apply(crate::action::Action::Confirm);

        let b = &app.open.as_ref().unwrap().page.blocks[0];
        assert!(
            matches!(&b.kind, note_core::model::BlockKind::Heading { level: 1, text } if text == "hello")
        );
        assert_eq!(app.mode, crate::action::Mode::Normal);
    }

    #[test]
    fn search_finds_and_opens_page() {
        let dir = tempfile::tempdir().unwrap();
        let mut ws = note_core::Workspace::open(dir.path()).unwrap();
        use note_core::model::{Block, BlockKind, Page, PageId};
        let mk = |title: &str, body: &str| Page {
            id: PageId::new(),
            title: title.into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: vec![Block::new(BlockKind::Paragraph { text: body.into() })],
        };
        ws.save_page(
            std::path::Path::new("Alpha.md"),
            &mk("Alpha", "uniquetoken here"),
        )
        .unwrap();
        ws.save_page(std::path::Path::new("Beta.md"), &mk("Beta", "nothing"))
            .unwrap();

        let mut app = AppState::new(ws).unwrap();
        app.apply(crate::action::Action::OpenSearch);
        for c in "uniquetoken".chars() {
            app.apply(crate::action::Action::InsertChar(c));
        }
        assert_eq!(app.search_results.len(), 1);
        assert_eq!(app.search_results[0].title, "Alpha");

        app.apply(crate::action::Action::Confirm);
        assert_eq!(app.open.as_ref().unwrap().page.title, "Alpha");
        assert_eq!(app.mode, crate::action::Mode::Normal);
    }

    #[test]
    fn new_page_creates_and_lists() {
        let (_d, ws) = seeded_ws();
        let mut app = AppState::new(ws).unwrap();
        let before = app.flat_tree.len();
        app.apply(crate::action::Action::NewPage);
        assert_eq!(app.flat_tree.len(), before + 1);
        assert!(app
            .flat_tree
            .iter()
            .any(|(_, n)| n.title.starts_with("Untitled-")));
    }

    #[test]
    fn toggle_expand_collapses_and_expands_children() {
        let dir = tempfile::tempdir().unwrap();
        let mut ws = Workspace::open(dir.path()).unwrap();

        let parent = Page {
            id: PageId::new(),
            title: "Projects".into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: Vec::new(),
        };
        let child = Page {
            id: PageId::new(),
            title: "Roadmap".into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: Vec::new(),
        };
        ws.save_page(Path::new("Projects.md"), &parent).unwrap();
        ws.save_page(Path::new("Projects/Roadmap.md"), &child)
            .unwrap();

        let mut app = AppState::new(ws).unwrap();
        assert_eq!(app.flat_tree.len(), 2, "parent + child expanded by default");

        app.focus = Focus::Sidebar;
        app.sidebar_sel = 0;

        app.apply(Action::ToggleExpand);
        assert_eq!(app.flat_tree.len(), 1, "child hidden after collapse");

        app.apply(Action::ToggleExpand);
        assert_eq!(app.flat_tree.len(), 2, "child back after expand");
    }

    #[test]
    fn save_persists_to_disk() {
        let (dir, ws) = seeded_ws();
        let root = dir.path().to_path_buf();
        let mut app = AppState::new(ws).unwrap();
        app.open_page(std::path::Path::new("Home.md")).unwrap();
        app.apply(Action::NewBlock);
        for c in "persisted".chars() {
            app.apply(Action::InsertChar(c));
        }
        app.apply(Action::Commit);
        app.apply(Action::Save);
        assert!(!app.open.as_ref().unwrap().dirty);

        // Reload from a fresh workspace
        let ws2 = note_core::Workspace::open(&root).unwrap();
        let reloaded = ws2.load_page(std::path::Path::new("Home.md")).unwrap();
        assert!(reloaded
            .blocks
            .iter()
            .any(|b| crate::block_text::block_text(&b.kind) == "persisted"));
    }
}
