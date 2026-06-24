use note_core::index::Index;
use note_core::model::{Block, BlockKind, Page, PageId};
use note_core::storage::Storage;
use std::path::Path;

fn page(title: &str, body: &str) -> Page {
    Page {
        id: PageId::new(),
        title: title.into(),
        created: String::new(),
        updated: String::new(),
        icon: None,
        blocks: vec![Block::new(BlockKind::Paragraph { text: body.into() })],
    }
}

#[test]
fn rebuild_then_search_finds_page() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open(dir.path()).unwrap();
    storage
        .write_page(Path::new("Alpha.md"), &page("Alpha", "the quick brown fox"))
        .unwrap();
    storage
        .write_page(Path::new("Beta.md"), &page("Beta", "lazy dog sleeps"))
        .unwrap();

    let mut index = Index::open(&storage).unwrap();
    index.rebuild(&storage).unwrap();

    let hits = index.search("fox").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Alpha");
}

#[test]
fn backlinks_are_tracked() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open(dir.path()).unwrap();

    let target = page("Target", "I am linked");
    let target_id = target.id.0.clone();
    let mut source = page("Source", "see also");
    source.blocks.push(Block::new(BlockKind::Paragraph {
        text: format!("[[{target_id}]]"),
    }));

    storage.write_page(Path::new("Target.md"), &target).unwrap();
    storage.write_page(Path::new("Source.md"), &source).unwrap();

    let mut index = Index::open(&storage).unwrap();
    index.rebuild(&storage).unwrap();

    let back = index.backlinks(&target_id).unwrap();
    assert_eq!(back.len(), 1);
    assert_eq!(back[0], source.id.0);
}

#[test]
fn second_rebuild_does_not_duplicate() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open(dir.path()).unwrap();
    storage
        .write_page(Path::new("Alpha.md"), &page("Alpha", "the quick brown fox"))
        .unwrap();

    let mut index = Index::open(&storage).unwrap();
    index.rebuild(&storage).unwrap();
    index.rebuild(&storage).unwrap();

    let hits = index.search("fox").unwrap();
    assert_eq!(hits.len(), 1);
}
