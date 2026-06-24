use crate::model::{Block, BlockId, BlockKind, Page};
use crate::page_file::CoreError;

#[derive(Debug, Clone)]
pub enum Command {
    InsertBlock { index: usize, block: Block },
    DeleteBlock { id: BlockId },
    EditBlock { id: BlockId, kind: BlockKind },
    MoveBlock { id: BlockId, to_index: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    BlocksChanged,
}

#[derive(Debug)]
pub struct ApplyResult {
    pub inverse: Command,
    pub changes: Vec<Change>,
}

fn index_of(page: &Page, id: &BlockId) -> Option<usize> {
    page.blocks.iter().position(|b| &b.id == id)
}

pub fn apply(page: &mut Page, cmd: Command) -> Result<ApplyResult, CoreError> {
    match cmd {
        Command::InsertBlock { index, block } => {
            let idx = index.min(page.blocks.len());
            let id = block.id.clone();
            page.blocks.insert(idx, block);
            Ok(ApplyResult {
                inverse: Command::DeleteBlock { id },
                changes: vec![Change::BlocksChanged],
            })
        }
        Command::DeleteBlock { id } => {
            let idx = index_of(page, &id).ok_or_else(|| CoreError::NotFound(id.0.clone()))?;
            let removed = page.blocks.remove(idx);
            Ok(ApplyResult {
                inverse: Command::InsertBlock { index: idx, block: removed },
                changes: vec![Change::BlocksChanged],
            })
        }
        Command::EditBlock { id, kind } => {
            let idx = index_of(page, &id).ok_or_else(|| CoreError::NotFound(id.0.clone()))?;
            let old_kind = page.blocks[idx].kind.clone();
            page.blocks[idx].kind = kind;
            Ok(ApplyResult {
                inverse: Command::EditBlock { id, kind: old_kind },
                changes: vec![Change::BlocksChanged],
            })
        }
        Command::MoveBlock { id, to_index } => {
            let from = index_of(page, &id).ok_or_else(|| CoreError::NotFound(id.0.clone()))?;
            let block = page.blocks.remove(from);
            let to = to_index.min(page.blocks.len());
            page.blocks.insert(to, block);
            Ok(ApplyResult {
                inverse: Command::MoveBlock { id, to_index: from },
                changes: vec![Change::BlocksChanged],
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, BlockKind};

    fn page_with(blocks: Vec<Block>) -> crate::model::Page {
        crate::model::Page {
            id: crate::model::PageId::new(),
            title: "t".into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks,
        }
    }

    #[test]
    fn insert_then_inverse_removes() {
        let mut page = page_with(vec![]);
        let block = Block::new(BlockKind::Paragraph { text: "hi".into() });
        let res = apply(&mut page, Command::InsertBlock { index: 0, block: block.clone() }).unwrap();
        assert_eq!(page.blocks.len(), 1);
        // Applying the inverse should restore the empty state.
        apply(&mut page, res.inverse).unwrap();
        assert_eq!(page.blocks.len(), 0);
    }

    #[test]
    fn edit_replaces_kind_and_inverse_restores() {
        let block = Block::new(BlockKind::Paragraph { text: "old".into() });
        let id = block.id.clone();
        let mut page = page_with(vec![block]);
        let res = apply(&mut page, Command::EditBlock { id: id.clone(), kind: BlockKind::Paragraph { text: "new".into() } }).unwrap();
        assert!(matches!(&page.blocks[0].kind, BlockKind::Paragraph { text } if text == "new"));
        apply(&mut page, res.inverse).unwrap();
        assert!(matches!(&page.blocks[0].kind, BlockKind::Paragraph { text } if text == "old"));
    }

    #[test]
    fn delete_unknown_id_errors() {
        let mut page = page_with(vec![]);
        let err = apply(&mut page, Command::DeleteBlock { id: crate::model::BlockId::new() });
        assert!(err.is_err());
    }
}
