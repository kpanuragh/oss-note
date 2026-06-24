use note_core::model::{Block, BlockKind, Page, PageId};
use note_core::storage::Storage;
use std::path::Path;

fn sample_page(title: &str) -> Page {
    Page {
        id: PageId::new(),
        title: title.into(),
        created: "2026-06-24T10:00:00Z".into(),
        updated: "2026-06-24T10:00:00Z".into(),
        icon: None,
        blocks: vec![Block::new(BlockKind::Paragraph {
            text: format!("body of {title}"),
        })],
    }
}

#[test]
fn writes_reads_and_lists_pages() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open(dir.path()).unwrap();

    let projects = sample_page("Projects");
    let roadmap = sample_page("Roadmap");
    storage
        .write_page(Path::new("Projects.md"), &projects)
        .unwrap();
    storage
        .write_page(Path::new("Projects/Roadmap.md"), &roadmap)
        .unwrap();

    let read_back = storage.read_page(Path::new("Projects.md")).unwrap();
    assert_eq!(read_back.title, "Projects");

    let tree = storage.tree().unwrap();
    let projects_node = tree.iter().find(|n| n.title == "Projects").unwrap();
    assert_eq!(projects_node.children.len(), 1);
    assert_eq!(projects_node.children[0].title, "Roadmap");
}

#[test]
fn dot_note_dir_is_ignored_in_tree() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open(dir.path()).unwrap();
    storage
        .write_page(Path::new("Top.md"), &sample_page("Top"))
        .unwrap();
    let tree = storage.tree().unwrap();
    assert_eq!(tree.len(), 1);
    assert_eq!(tree[0].title, "Top");
}

#[test]
fn reading_missing_page_returns_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::open(dir.path()).unwrap();
    let err = storage.read_page(Path::new("Nope.md")).unwrap_err();
    assert!(
        matches!(err, note_core::CoreError::NotFound(_)),
        "expected NotFound, got {err:?}"
    );
}
