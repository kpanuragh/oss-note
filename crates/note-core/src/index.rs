use rusqlite::Connection;

use crate::markdown::serialize_blocks;
use crate::model::Page;
use crate::page_file::CoreError;
use crate::storage::{PageNode, Storage};

pub struct Index {
    conn: Connection,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub page_id: String,
    pub title: String,
    pub snippet: String,
}

impl Index {
    pub fn open(storage: &Storage) -> Result<Self, CoreError> {
        let path = storage.root().join(".note").join("index.sqlite");
        let conn = Connection::open(path).map_err(|e| CoreError::Io(e.to_string()))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS pages (id TEXT PRIMARY KEY, title TEXT, body TEXT);
             CREATE TABLE IF NOT EXISTS links (src TEXT, dst TEXT);
             CREATE INDEX IF NOT EXISTS links_dst ON links(dst);
             CREATE VIRTUAL TABLE IF NOT EXISTS pages_fts USING fts5(id UNINDEXED, title, body);",
        )
        .map_err(|e| CoreError::Io(e.to_string()))?;
        Ok(Index { conn })
    }

    pub fn rebuild(&mut self, storage: &Storage) -> Result<(), CoreError> {
        let tree = storage.tree()?;
        let tx = self
            .conn
            .transaction()
            .map_err(|e| CoreError::Io(e.to_string()))?;
        tx.execute_batch("DELETE FROM pages; DELETE FROM links; DELETE FROM pages_fts;")
            .map_err(|e| CoreError::Io(e.to_string()))?;
        let mut flat: Vec<(String, Page)> = Vec::new();
        collect_pages(storage, &tree, &mut flat)?;
        for (_rel, page) in &flat {
            let body = serialize_blocks(&page.blocks);
            tx.execute(
                "INSERT INTO pages (id, title, body) VALUES (?1, ?2, ?3)",
                rusqlite::params![page.id.0, page.title, body],
            )
            .map_err(|e| CoreError::Io(e.to_string()))?;
            tx.execute(
                "INSERT INTO pages_fts (id, title, body) VALUES (?1, ?2, ?3)",
                rusqlite::params![page.id.0, page.title, body],
            )
            .map_err(|e| CoreError::Io(e.to_string()))?;
            for dst in extract_link_targets(&body) {
                tx.execute(
                    "INSERT INTO links (src, dst) VALUES (?1, ?2)",
                    rusqlite::params![page.id.0, dst],
                )
                .map_err(|e| CoreError::Io(e.to_string()))?;
            }
        }
        tx.commit().map_err(|e| CoreError::Io(e.to_string()))?;
        Ok(())
    }

    pub fn search(&self, query: &str) -> Result<Vec<SearchHit>, CoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, snippet(pages_fts, 2, '[', ']', '...', 8) FROM pages_fts WHERE pages_fts MATCH ?1")
            .map_err(|e| CoreError::Io(e.to_string()))?;
        let rows = stmt
            .query_map([query], |row| {
                Ok(SearchHit {
                    page_id: row.get(0)?,
                    title: row.get(1)?,
                    snippet: row.get(2)?,
                })
            })
            .map_err(|e| CoreError::Io(e.to_string()))?;
        let mut hits = Vec::new();
        for r in rows {
            hits.push(r.map_err(|e| CoreError::Io(e.to_string()))?);
        }
        Ok(hits)
    }

    pub fn backlinks(&self, page_id: &str) -> Result<Vec<String>, CoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT src FROM links WHERE dst = ?1")
            .map_err(|e| CoreError::Io(e.to_string()))?;
        let rows = stmt
            .query_map([page_id], |row| row.get::<_, String>(0))
            .map_err(|e| CoreError::Io(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| CoreError::Io(e.to_string()))?);
        }
        Ok(out)
    }
}

fn collect_pages(
    storage: &Storage,
    nodes: &[PageNode],
    out: &mut Vec<(String, Page)>,
) -> Result<(), CoreError> {
    for node in nodes {
        let page = storage.read_page(&node.rel_path)?;
        out.push((node.rel_path.display().to_string(), page));
        collect_pages(storage, &node.children, out)?;
    }
    Ok(())
}

/// Extract `[[ULID]]` targets from serialized body text.
fn extract_link_targets(body: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = body;
    while let Some(start) = rest.find("[[") {
        rest = &rest[start + 2..];
        if let Some(end) = rest.find("]]") {
            let target = rest[..end].trim().to_string();
            if !target.is_empty() {
                targets.push(target);
            }
            rest = &rest[end + 2..];
        } else {
            break;
        }
    }
    targets
}
