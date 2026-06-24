use note_core::markdown::{parse_blocks, serialize_blocks};
use note_core::model::{Block, BlockKind};
use proptest::prelude::*;

/// Compare two block trees ignoring ids (body ids are not persisted in v1).
fn eq_ignoring_ids(a: &[Block], b: &[Block]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b)
        .all(|(x, y)| x.kind == y.kind && eq_ignoring_ids(&x.children, &y.children))
}

fn text_strategy() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 ]{1,40}"
        .prop_map(|s| s.trim().to_string())
        .prop_filter("nonempty", |s| !s.is_empty())
}

fn leaf_block() -> impl Strategy<Value = Block> {
    prop_oneof![
        text_strategy().prop_map(|t| Block::new(BlockKind::Paragraph { text: t })),
        (1u8..=3, text_strategy())
            .prop_map(|(l, t)| Block::new(BlockKind::Heading { level: l, text: t })),
        (any::<bool>(), text_strategy()).prop_map(|(c, t)| Block::new(BlockKind::Todo {
            checked: c,
            text: t
        })),
        text_strategy().prop_map(|t| Block::new(BlockKind::Quote { text: t })),
        text_strategy().prop_map(|t| Block::new(BlockKind::Callout { text: t })),
        Just(Block::new(BlockKind::Divider)),
    ]
}

proptest! {
    #[test]
    fn roundtrip_preserves_block_kinds(blocks in proptest::collection::vec(leaf_block(), 0..12)) {
        let serialized = serialize_blocks(&blocks);
        let reparsed = parse_blocks(&serialized);
        prop_assert!(eq_ignoring_ids(&blocks, &reparsed),
            "round-trip mismatch.\ninput: {:#?}\nserialized:\n{}\nreparsed: {:#?}",
            blocks, serialized, reparsed);
    }
}
