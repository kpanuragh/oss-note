use note_core::model::{Block, BlockKind, Page, PageId};
use note_core::{Command, History, Workspace};
use std::path::Path;

#[test]
fn end_to_end_create_edit_save_search() {
    let dir = tempfile::tempdir().unwrap();
    let mut ws = Workspace::open(dir.path()).unwrap();

    let mut page = Page {
        id: PageId::new(),
        title: "Notes".into(),
        created: String::new(),
        updated: String::new(),
        icon: None,
        blocks: vec![],
    };

    let mut hist = History::new();
    hist.apply(
        &mut page,
        Command::InsertBlock {
            index: 0,
            block: Block::new(BlockKind::Paragraph {
                text: "searchable content here".into(),
            }),
        },
    )
    .unwrap();

    ws.save_page(Path::new("Notes.md"), &page).unwrap();

    let hits = ws.search("searchable").unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Notes");

    let reloaded = ws.load_page(Path::new("Notes.md")).unwrap();
    assert_eq!(reloaded.title, "Notes");
    assert_eq!(reloaded.blocks.len(), 1);
}
