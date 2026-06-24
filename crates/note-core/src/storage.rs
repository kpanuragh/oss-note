use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Page, PageId};
use crate::page_file::{parse_page, serialize_page, CoreError};

pub struct Storage {
    root: PathBuf,
}

#[derive(Debug, Clone)]
pub struct PageNode {
    pub id: PageId,
    pub title: String,
    pub rel_path: PathBuf,
    pub children: Vec<PageNode>,
}

impl Storage {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, CoreError> {
        let root = root.into();
        fs::create_dir_all(root.join(".note")).map_err(|e| CoreError::Io(e.to_string()))?;
        Ok(Storage { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn write_page(&self, rel_path: &Path, page: &Page) -> Result<(), CoreError> {
        let abs = self.root.join(rel_path);
        if let Some(parent) = abs.parent() {
            fs::create_dir_all(parent).map_err(|e| CoreError::Io(e.to_string()))?;
        }
        fs::write(&abs, serialize_page(page)).map_err(|e| CoreError::Io(e.to_string()))
    }

    pub fn read_page(&self, rel_path: &Path) -> Result<Page, CoreError> {
        let abs = self.root.join(rel_path);
        let text = fs::read_to_string(&abs).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                CoreError::NotFound(rel_path.display().to_string())
            } else {
                CoreError::Io(e.to_string())
            }
        })?;
        parse_page(&text)
    }

    pub fn tree(&self) -> Result<Vec<PageNode>, CoreError> {
        self.scan_dir(&self.root)
    }

    fn scan_dir(&self, dir: &Path) -> Result<Vec<PageNode>, CoreError> {
        let mut nodes = Vec::new();
        let entries = fs::read_dir(dir).map_err(|e| CoreError::Io(e.to_string()))?;
        for entry in entries {
            let entry = entry.map_err(|e| CoreError::Io(e.to_string()))?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".note" {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) == Some("md") {
                let rel = path.strip_prefix(&self.root).unwrap();
                let page = self.read_page(rel)?;
                let stem = path.file_stem().unwrap().to_string_lossy().to_string();
                let child_dir = dir.join(&stem);
                let children = if child_dir.is_dir() {
                    self.scan_dir(&child_dir)?
                } else {
                    Vec::new()
                };
                nodes.push(PageNode {
                    id: page.id,
                    title: page.title,
                    rel_path: rel.to_path_buf(),
                    children,
                });
            }
        }
        nodes.sort_by(|a, b| a.title.cmp(&b.title));
        Ok(nodes)
    }
}
