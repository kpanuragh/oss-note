use crate::model::{Block, BlockKind};

/// Serialize a block slice to Markdown. Nested children indent 2 spaces/level.
pub fn serialize_blocks(blocks: &[Block]) -> String {
    let mut out = String::new();
    write_blocks(blocks, 0, &mut out);
    // Ensure exactly one trailing newline
    while out.ends_with("\n\n") {
        out.pop();
    }
    out
}

fn write_blocks(blocks: &[Block], depth: usize, out: &mut String) {
    for (i, block) in blocks.iter().enumerate() {
        write_block(block, depth, out);
        // If this is a list-like block and the next block is NOT list-like, add a blank line.
        // Only fire when the block has no children: if it HAS children, the last child's own
        // output already governs trailing spacing, and adding another \n would triple-newline.
        if is_list_like(&block.kind)
            && block.children.is_empty()
            && i + 1 < blocks.len()
            && !is_list_like(&blocks[i + 1].kind)
        {
            out.push('\n');
        }
    }
}

/// True for block kinds that live in a tight run (no blank line between siblings).
fn is_list_like(kind: &BlockKind) -> bool {
    matches!(
        kind,
        BlockKind::BulletItem { .. }
            | BlockKind::NumberedItem { .. }
            | BlockKind::Todo { .. }
            | BlockKind::Toggle { .. }
    )
}

fn write_block(block: &Block, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    match &block.kind {
        BlockKind::Heading { level, text } => {
            let hashes = "#".repeat((*level).clamp(1, 6) as usize);
            out.push_str(&format!("{pad}{hashes} {text}\n\n"));
        }
        BlockKind::Paragraph { text } => {
            out.push_str(&format!("{pad}{text}\n\n"));
        }
        BlockKind::BulletItem { text } => {
            out.push_str(&format!("{pad}- {text}\n"));
        }
        BlockKind::NumberedItem { text } => {
            out.push_str(&format!("{pad}1. {text}\n"));
        }
        BlockKind::Todo { checked, text } => {
            let mark = if *checked { "x" } else { " " };
            out.push_str(&format!("{pad}- [{mark}] {text}\n"));
        }
        BlockKind::Toggle { text } => {
            out.push_str(&format!("{pad}- {text} <!-- note:toggle -->\n"));
        }
        BlockKind::Quote { text } => {
            out.push_str(&format!("{pad}> {text}\n\n"));
        }
        BlockKind::Callout { text } => {
            out.push_str(&format!("{pad}> {text} <!-- note:callout -->\n\n"));
        }
        BlockKind::Code { lang, code } => {
            let lang = lang.clone().unwrap_or_default();
            out.push_str(&format!("{pad}```{lang}\n{code}\n{pad}```\n\n"));
        }
        BlockKind::Divider => {
            out.push_str(&format!("{pad}---\n\n"));
        }
        BlockKind::Raw { text } => {
            out.push_str(&format!("{pad}{text}\n\n"));
        }
    }
    write_blocks(&block.children, depth + 1, out);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, BlockKind};

    fn blk(kind: BlockKind) -> Block {
        Block::new(kind)
    }

    #[test]
    fn serializes_core_blocks() {
        let blocks = vec![
            blk(BlockKind::Heading {
                level: 1,
                text: "Title".into(),
            }),
            blk(BlockKind::Paragraph {
                text: "Hello world".into(),
            }),
            blk(BlockKind::Todo {
                checked: false,
                text: "Ship v1".into(),
            }),
            blk(BlockKind::Todo {
                checked: true,
                text: "Done".into(),
            }),
            blk(BlockKind::BulletItem {
                text: "a point".into(),
            }),
            blk(BlockKind::Quote {
                text: "wisdom".into(),
            }),
            blk(BlockKind::Callout {
                text: "note me".into(),
            }),
            blk(BlockKind::Code {
                lang: Some("rust".into()),
                code: "fn main() {}".into(),
            }),
            blk(BlockKind::Divider),
        ];
        let out = serialize_blocks(&blocks);
        let expected = "\
# Title

Hello world

- [ ] Ship v1
- [x] Done
- a point

> wisdom

> note me <!-- note:callout -->

```rust
fn main() {}
```

---
";
        assert_eq!(out, expected);
    }

    #[test]
    fn serializes_nested_bullets_with_two_space_indent() {
        let mut parent = blk(BlockKind::BulletItem {
            text: "parent".into(),
        });
        parent.children.push(blk(BlockKind::BulletItem {
            text: "child".into(),
        }));
        let out = serialize_blocks(&[parent]);
        assert_eq!(out, "- parent\n  - child\n");
    }

    #[test]
    fn nested_nonlist_child_does_not_triple_newline() {
        let mut parent = blk(BlockKind::BulletItem {
            text: "parent".into(),
        });
        parent.children.push(blk(BlockKind::Paragraph {
            text: "child".into(),
        }));
        let blocks = vec![
            parent,
            blk(BlockKind::Paragraph {
                text: "after".into(),
            }),
        ];
        let out = serialize_blocks(&blocks);
        assert!(
            !out.contains("\n\n\n"),
            "unexpected triple newline:\n{out:?}"
        );
    }
}
