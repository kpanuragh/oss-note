use note_core::model::BlockKind;

pub fn block_text(kind: &BlockKind) -> &str {
    match kind {
        BlockKind::Paragraph { text }
        | BlockKind::Heading { text, .. }
        | BlockKind::BulletItem { text }
        | BlockKind::NumberedItem { text }
        | BlockKind::Todo { text, .. }
        | BlockKind::Toggle { text }
        | BlockKind::Quote { text }
        | BlockKind::Callout { text }
        | BlockKind::Raw { text } => text,
        BlockKind::Code { code, .. } => code,
        BlockKind::Divider => "",
    }
}

pub fn with_text(kind: &BlockKind, text: String) -> BlockKind {
    match kind {
        BlockKind::Paragraph { .. } => BlockKind::Paragraph { text },
        BlockKind::Heading { level, .. } => BlockKind::Heading {
            level: *level,
            text,
        },
        BlockKind::BulletItem { .. } => BlockKind::BulletItem { text },
        BlockKind::NumberedItem { .. } => BlockKind::NumberedItem { text },
        BlockKind::Todo { checked, .. } => BlockKind::Todo {
            checked: *checked,
            text,
        },
        BlockKind::Toggle { .. } => BlockKind::Toggle { text },
        BlockKind::Quote { .. } => BlockKind::Quote { text },
        BlockKind::Callout { .. } => BlockKind::Callout { text },
        BlockKind::Code { lang, .. } => BlockKind::Code {
            lang: lang.clone(),
            code: text,
        },
        BlockKind::Raw { .. } => BlockKind::Raw { text },
        BlockKind::Divider => BlockKind::Divider,
    }
}

#[allow(dead_code)]
pub fn display_label(kind: &BlockKind) -> &'static str {
    match kind {
        BlockKind::Paragraph { .. } => "Paragraph",
        BlockKind::Heading { level: 1, .. } => "Heading 1",
        BlockKind::Heading { level: 2, .. } => "Heading 2",
        BlockKind::Heading { .. } => "Heading 3",
        BlockKind::BulletItem { .. } => "Bullet",
        BlockKind::NumberedItem { .. } => "Numbered",
        BlockKind::Todo { .. } => "To-do",
        BlockKind::Toggle { .. } => "Toggle",
        BlockKind::Quote { .. } => "Quote",
        BlockKind::Callout { .. } => "Callout",
        BlockKind::Code { .. } => "Code",
        BlockKind::Divider => "Divider",
        BlockKind::Raw { .. } => "Raw",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_text_from_each_kind() {
        assert_eq!(
            block_text(&BlockKind::Paragraph { text: "hi".into() }),
            "hi"
        );
        assert_eq!(
            block_text(&BlockKind::Code {
                lang: None,
                code: "x=1".into()
            }),
            "x=1"
        );
        assert_eq!(block_text(&BlockKind::Divider), "");
        assert_eq!(
            block_text(&BlockKind::Todo {
                checked: true,
                text: "t".into()
            }),
            "t"
        );
    }

    #[test]
    fn with_text_preserves_variant_and_fields() {
        let h = with_text(
            &BlockKind::Heading {
                level: 2,
                text: "old".into(),
            },
            "new".into(),
        );
        assert!(matches!(h, BlockKind::Heading { level: 2, text } if text == "new"));

        let todo = with_text(
            &BlockKind::Todo {
                checked: true,
                text: "a".into(),
            },
            "b".into(),
        );
        assert!(matches!(todo, BlockKind::Todo { checked: true, text } if text == "b"));

        let code = with_text(
            &BlockKind::Code {
                lang: Some("rs".into()),
                code: "a".into(),
            },
            "b".into(),
        );
        assert!(
            matches!(code, BlockKind::Code { lang: Some(l), code } if l == "rs" && code == "b")
        );

        // Divider ignores text, stays Divider
        assert!(matches!(
            with_text(&BlockKind::Divider, "x".into()),
            BlockKind::Divider
        ));
    }
}
