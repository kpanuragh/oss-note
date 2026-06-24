use std::path::Path;

use crate::index::{Index, SearchHit};
use crate::model::Page;
use crate::page_file::CoreError;
use crate::storage::{PageNode, Storage};

pub struct Workspace {
    storage: Storage,
    index: Index,
}

impl Workspace {
    pub fn open(root: impl Into<std::path::PathBuf>) -> Result<Self, CoreError> {
        let storage = Storage::open(root)?;
        let mut index = Index::open(&storage)?;
        index.rebuild(&storage)?;
        Ok(Workspace { storage, index })
    }

    pub fn tree(&self) -> Result<Vec<PageNode>, CoreError> {
        self.storage.tree()
    }

    pub fn load_page(&self, rel_path: &Path) -> Result<Page, CoreError> {
        self.storage.read_page(rel_path)
    }

    pub fn save_page(&mut self, rel_path: &Path, page: &Page) -> Result<(), CoreError> {
        self.storage.write_page(rel_path, page)?;
        self.index.rebuild(&self.storage)
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchHit>, CoreError> {
        self.index.search(query)
    }
}
