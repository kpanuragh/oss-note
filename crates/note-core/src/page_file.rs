use serde::{Deserialize, Serialize};

use crate::markdown::{parse_blocks, serialize_blocks};
use crate::model::{Page, PageId};

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
}

#[derive(Debug, Serialize, Deserialize)]
struct FrontMatter {
    id: String,
    title: String,
    created: String,
    updated: String,
    #[serde(default)]
    icon: Option<String>,
}

/// Split `---\n...\n---\n` frontmatter from the body. Returns (Some(yaml), body)
/// or (None, whole_input) if no well-formed frontmatter block is present.
fn split_frontmatter(text: &str) -> (Option<&str>, &str) {
    let rest = match text.strip_prefix("---\n") {
        Some(r) => r,
        None => return (None, text),
    };
    if let Some(end) = rest.find("\n---\n") {
        let yaml = &rest[..end];
        let body = &rest[end + "\n---\n".len()..];
        (Some(yaml), body)
    } else {
        (None, text)
    }
}

pub fn parse_page(text: &str) -> Result<Page, CoreError> {
    let (yaml, body) = split_frontmatter(text);
    let blocks = parse_blocks(body);

    let fm: Option<FrontMatter> = yaml.and_then(|y| serde_yaml::from_str(y).ok());
    let page = match fm {
        Some(fm) => Page {
            id: PageId(fm.id),
            title: fm.title,
            created: fm.created,
            updated: fm.updated,
            icon: fm.icon,
            blocks,
        },
        None => Page {
            id: PageId::new(),
            title: String::new(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks,
        },
    };
    Ok(page)
}

pub fn serialize_page(page: &Page) -> String {
    let fm = FrontMatter {
        id: page.id.0.clone(),
        title: page.title.clone(),
        created: page.created.clone(),
        updated: page.updated.clone(),
        icon: page.icon.clone(),
    };
    let yaml = serde_yaml::to_string(&fm).unwrap_or_default();
    let body = serialize_blocks(&page.blocks);
    format!("---\n{yaml}---\n{body}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BlockKind;

    #[test]
    fn round_trips_a_page() {
        let text = "\
---
id: 01J8X2ABCDEFGHJKMNPQRSTVWX
title: Roadmap
created: 2026-06-24T10:00:00Z
updated: 2026-06-24T10:00:00Z
icon: null
---
# Roadmap

- [ ] Ship v1
";
        let page = parse_page(text).unwrap();
        assert_eq!(page.id.0, "01J8X2ABCDEFGHJKMNPQRSTVWX");
        assert_eq!(page.title, "Roadmap");
        assert!(
            matches!(&page.blocks[0].kind, BlockKind::Heading { level: 1, text } if text == "Roadmap")
        );

        let out = serialize_page(&page);
        let reparsed = parse_page(&out).unwrap();
        assert_eq!(reparsed.id.0, page.id.0);
        assert_eq!(reparsed.title, page.title);
    }

    #[test]
    fn missing_frontmatter_degrades_gracefully() {
        let page = parse_page("Just some text\n").unwrap();
        assert_eq!(page.id.0.len(), 26); // generated id
        assert_eq!(page.blocks.len(), 1);
    }
}
