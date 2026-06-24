use serde::{Deserialize, Serialize};
use ulid::Ulid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockId(pub String);

impl BlockId {
    pub fn new() -> Self {
        BlockId(Ulid::new().to_string())
    }
}

impl Default for BlockId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for BlockId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageId(pub String);

impl PageId {
    pub fn new() -> Self {
        PageId(Ulid::new().to_string())
    }
}

impl Default for PageId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for PageId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Paragraph { text: String },
    Heading { level: u8, text: String },
    BulletItem { text: String },
    NumberedItem { text: String },
    Todo { checked: bool, text: String },
    Toggle { text: String },
    Quote { text: String },
    Callout { text: String },
    Code { lang: Option<String>, code: String },
    Divider,
    Raw { text: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub id: BlockId,
    pub kind: BlockKind,
    pub children: Vec<Block>,
}

impl Block {
    pub fn new(kind: BlockKind) -> Self {
        Block {
            id: BlockId::new(),
            kind,
            children: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    pub id: PageId,
    pub title: String,
    pub created: String,
    pub updated: String,
    pub icon: Option<String>,
    pub blocks: Vec<Block>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_new_has_unique_ids_and_no_children() {
        let a = Block::new(BlockKind::Paragraph {
            text: "hello".into(),
        });
        let b = Block::new(BlockKind::Paragraph {
            text: "world".into(),
        });
        assert_ne!(a.id.0, b.id.0);
        assert!(a.children.is_empty());
        assert!(matches!(a.kind, BlockKind::Paragraph { .. }));
    }

    #[test]
    fn ids_are_nonempty_ulids() {
        let p = PageId::new();
        assert_eq!(p.0.len(), 26); // ULID canonical length
    }
}
