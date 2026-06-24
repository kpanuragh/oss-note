use crate::command::{apply, Command};
use crate::model::Page;
use crate::page_file::CoreError;

pub struct History {
    undo: Vec<Command>,
    redo: Vec<Command>,
}

impl History {
    pub fn new() -> Self {
        History {
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn apply(&mut self, page: &mut Page, cmd: Command) -> Result<(), CoreError> {
        let result = apply(page, cmd)?;
        self.undo.push(result.inverse);
        self.redo.clear();
        Ok(())
    }

    pub fn undo(&mut self, page: &mut Page) -> Result<bool, CoreError> {
        let Some(cmd) = self.undo.pop() else {
            return Ok(false);
        };
        let result = apply(page, cmd)?;
        self.redo.push(result.inverse);
        Ok(true)
    }

    pub fn redo(&mut self, page: &mut Page) -> Result<bool, CoreError> {
        let Some(cmd) = self.redo.pop() else {
            return Ok(false);
        };
        let result = apply(page, cmd)?;
        self.undo.push(result.inverse);
        Ok(true)
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::model::{Block, BlockKind, Page, PageId};

    fn empty_page() -> Page {
        Page {
            id: PageId::new(),
            title: "t".into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: vec![],
        }
    }

    #[test]
    fn undo_then_redo_restores_state() {
        let mut page = empty_page();
        let mut hist = History::new();
        let block = Block::new(BlockKind::Paragraph { text: "x".into() });
        hist.apply(&mut page, Command::InsertBlock { index: 0, block })
            .unwrap();
        assert_eq!(page.blocks.len(), 1);

        assert!(hist.undo(&mut page).unwrap());
        assert_eq!(page.blocks.len(), 0);

        assert!(hist.redo(&mut page).unwrap());
        assert_eq!(page.blocks.len(), 1);
    }

    #[test]
    fn undo_on_empty_history_returns_false() {
        let mut page = empty_page();
        let mut hist = History::new();
        assert!(!hist.undo(&mut page).unwrap());
    }

    #[test]
    fn apply_after_undo_clears_redo() {
        let mut page = empty_page();
        let mut hist = History::new();

        // Apply initial command
        hist.apply(
            &mut page,
            Command::InsertBlock {
                index: 0,
                block: Block::new(BlockKind::Paragraph {
                    text: "first".into(),
                }),
            },
        )
        .unwrap();
        assert_eq!(page.blocks.len(), 1);

        // Undo brings page back to empty
        assert!(hist.undo(&mut page).unwrap());
        assert_eq!(page.blocks.len(), 0);

        // Apply new command clears redo stack
        hist.apply(
            &mut page,
            Command::InsertBlock {
                index: 0,
                block: Block::new(BlockKind::Paragraph {
                    text: "second".into(),
                }),
            },
        )
        .unwrap();

        // Redo must return false since redo stack was cleared
        assert!(
            !hist.redo(&mut page).unwrap(),
            "redo must return false after a new apply cleared the redo stack"
        );

        // Page must have exactly one block (the "second" one)
        assert_eq!(page.blocks.len(), 1);
    }

    #[test]
    fn redo_on_empty_history_returns_false() {
        let mut page = empty_page();
        let mut hist = History::new();
        assert!(!hist.redo(&mut page).unwrap());
    }
}
