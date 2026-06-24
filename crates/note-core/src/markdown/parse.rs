use crate::model::{Block, BlockKind};

/// Parse Markdown into a block tree. Never panics: unrecognized lines become
/// `Paragraph` blocks. Nesting is driven by 2-space indentation on list-like lines.
pub fn parse_blocks(input: &str) -> Vec<Block> {
    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0;
    parse_at_depth(&lines, &mut i, 0)
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn parse_at_depth(lines: &[&str], i: &mut usize, depth: usize) -> Vec<Block> {
    let want_indent = depth * 2;
    let mut blocks: Vec<Block> = Vec::new();

    while *i < lines.len() {
        let raw = lines[*i];

        if raw.trim().is_empty() {
            *i += 1;
            continue;
        }

        let indent = indent_of(raw);
        if indent < want_indent {
            break; // belongs to an outer level
        }
        if indent > want_indent {
            // Deeper indent: attach as children of the previous block.
            if let Some(parent) = blocks.last_mut() {
                let kids = parse_at_depth(lines, i, depth + 1);
                parent.children.extend(kids);
                continue;
            } else {
                // No parent to attach to; treat as raw at this level.
            }
        }

        let content = raw.get(want_indent..).unwrap_or("");

        // Fenced code block (may span multiple lines).
        if let Some(lang) = content.strip_prefix("```") {
            let lang = if lang.trim().is_empty() {
                None
            } else {
                Some(lang.trim().to_string())
            };
            *i += 1;
            let mut code_lines: Vec<String> = Vec::new();
            while *i < lines.len() {
                let l = lines[*i];
                if l.get(want_indent..).unwrap_or("").trim_start() == "```" {
                    *i += 1;
                    break;
                }
                // Code content lines are stored verbatim (the serializer does not
                // indent them with the block's own pad), so use the raw line.
                code_lines.push(l.to_string());
                *i += 1;
            }
            blocks.push(Block::new(BlockKind::Code {
                lang,
                code: code_lines.join("\n"),
            }));
            continue;
        }

        *i += 1;
        blocks.push(Block::new(classify_line(content)));
    }

    blocks
}

fn classify_line(content: &str) -> BlockKind {
    let trimmed = content.trim_end();

    if trimmed == "---" {
        return BlockKind::Divider;
    }
    if let Some(rest) = trimmed.strip_prefix("###### ") {
        return BlockKind::Heading {
            level: 6,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("##### ") {
        return BlockKind::Heading {
            level: 5,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("#### ") {
        return BlockKind::Heading {
            level: 4,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("### ") {
        return BlockKind::Heading {
            level: 3,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("## ") {
        return BlockKind::Heading {
            level: 2,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("# ") {
        return BlockKind::Heading {
            level: 1,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
        return BlockKind::Todo {
            checked: false,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("- [x] ") {
        return BlockKind::Todo {
            checked: true,
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("> ") {
        if let Some(stripped) = rest.strip_suffix(" <!-- note:callout -->") {
            return BlockKind::Callout {
                text: stripped.to_string(),
            };
        }
        return BlockKind::Quote {
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("- ") {
        if let Some(stripped) = rest.strip_suffix(" <!-- note:toggle -->") {
            return BlockKind::Toggle {
                text: stripped.to_string(),
            };
        }
        return BlockKind::BulletItem {
            text: rest.to_string(),
        };
    }
    if let Some(rest) = trimmed.strip_prefix("1. ") {
        return BlockKind::NumberedItem {
            text: rest.to_string(),
        };
    }
    BlockKind::Paragraph {
        text: trimmed.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BlockKind;

    #[test]
    fn parses_heading_and_paragraph() {
        let blocks = parse_blocks("# Title\n\nHello world\n");
        assert!(
            matches!(&blocks[0].kind, BlockKind::Heading { level: 1, text } if text == "Title")
        );
        assert!(matches!(&blocks[1].kind, BlockKind::Paragraph { text } if text == "Hello world"));
    }

    #[test]
    fn parses_todo_states() {
        let blocks = parse_blocks("- [ ] open\n- [x] done\n");
        assert!(
            matches!(&blocks[0].kind, BlockKind::Todo { checked: false, text } if text == "open")
        );
        assert!(
            matches!(&blocks[1].kind, BlockKind::Todo { checked: true, text } if text == "done")
        );
    }

    #[test]
    fn parses_callout_annotation() {
        let blocks = parse_blocks("> hi <!-- note:callout -->\n");
        assert!(matches!(&blocks[0].kind, BlockKind::Callout { text } if text == "hi"));
    }

    #[test]
    fn parses_fenced_code_with_lang() {
        let blocks = parse_blocks("```rust\nfn main() {}\n```\n");
        assert!(
            matches!(&blocks[0].kind, BlockKind::Code { lang: Some(l), code } if l == "rust" && code == "fn main() {}")
        );
    }

    #[test]
    fn parses_nested_bullets() {
        let blocks = parse_blocks("- parent\n  - child\n");
        assert!(matches!(&blocks[0].kind, BlockKind::BulletItem { text } if text == "parent"));
        assert_eq!(blocks[0].children.len(), 1);
        assert!(
            matches!(&blocks[0].children[0].kind, BlockKind::BulletItem { text } if text == "child")
        );
    }

    #[test]
    fn parses_heading_levels_four_to_six() {
        let blocks = parse_blocks("#### a\n##### b\n###### c\n");
        assert!(matches!(&blocks[0].kind, BlockKind::Heading { level: 4, text } if text == "a"));
        assert!(matches!(&blocks[1].kind, BlockKind::Heading { level: 5, text } if text == "b"));
        assert!(matches!(&blocks[2].kind, BlockKind::Heading { level: 6, text } if text == "c"));
    }

    #[test]
    fn does_not_panic_on_multibyte_input() {
        let input = "  €uro note\n- café\n  - naïve child\n€\n";
        let blocks = parse_blocks(input);
        assert!(!blocks.is_empty());
    }
}
