use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block as TuiBlock, Borders, Clear, List, ListItem, Paragraph};
use ratatui::Frame;

use crate::action::{Focus, Mode};
use crate::app::AppState;
use crate::block_text::{block_text, display_label};

pub fn render(f: &mut Frame, app: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(f.area());
    let body = chunks[0];
    let status = chunks[1];

    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(body);

    render_sidebar(f, app, panes[0]);
    render_editor(f, app, panes[1]);

    // status line
    let status_text = format!("[{}] {}", mode_label(app.mode), app.status);
    f.render_widget(Paragraph::new(status_text), status);

    if app.mode == Mode::Search {
        render_search(f, app, body);
    } else if app.mode == Mode::SlashMenu {
        render_slash(f, app, body);
    }
}

fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Normal => "NORMAL",
        Mode::Insert => "INSERT",
        Mode::Search => "SEARCH",
        Mode::SlashMenu => "SLASH",
    }
}

fn render_sidebar(f: &mut Frame, app: &AppState, area: Rect) {
    let focused = app.focus == Focus::Sidebar;
    let items: Vec<ListItem> = app
        .flat_tree
        .iter()
        .enumerate()
        .map(|(i, (depth, node))| {
            let indent = "  ".repeat(*depth);
            let marker = if focused && i == app.sidebar_sel {
                "> "
            } else {
                "  "
            };
            let expand = if !node.children.is_empty() {
                if app.collapsed.contains(&node.id.0) {
                    "▸ "
                } else {
                    "▾ "
                }
            } else {
                "  "
            };
            ListItem::new(format!("{marker}{indent}{expand}{}", node.title))
        })
        .collect();
    let border = TuiBlock::default().borders(Borders::ALL).title("Pages");
    f.render_widget(List::new(items).block(border), area);
}

fn render_editor(f: &mut Frame, app: &AppState, area: Rect) {
    let focused = app.focus == Focus::Editor;
    let border = TuiBlock::default().borders(Borders::ALL).title(
        app.open
            .as_ref()
            .map(|o| o.page.title.clone())
            .unwrap_or_else(|| "No page".into()),
    );
    let lines: Vec<Line> = match app.open.as_ref() {
        None => vec![Line::from("Select a page in the sidebar and press Enter.")],
        Some(o) => o
            .page
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let selected = focused && i == o.selected;
                let shown = if selected && app.mode == Mode::Insert {
                    app.insert_buf.as_str()
                } else {
                    block_text(&b.kind)
                };
                let prefix = format!("{:<9} ", display_label(&b.kind));
                let line = format!("{prefix}{shown}");
                if selected {
                    Line::from(Span::styled(
                        line,
                        Style::default().add_modifier(Modifier::REVERSED),
                    ))
                } else {
                    Line::from(line)
                }
            })
            .collect(),
    };
    f.render_widget(Paragraph::new(lines).block(border), area);
}

fn render_search(f: &mut Frame, app: &AppState, area: Rect) {
    let popup = centered(area, 60, 60);
    f.render_widget(Clear, popup);
    let mut items: Vec<ListItem> = vec![ListItem::new(format!("/{}", app.search_query))];
    for (i, hit) in app.search_results.iter().enumerate() {
        let marker = if i == app.search_sel { "> " } else { "  " };
        items.push(ListItem::new(format!(
            "{marker}{} — {}",
            hit.title, hit.snippet
        )));
    }
    let border = TuiBlock::default().borders(Borders::ALL).title("Search");
    f.render_widget(List::new(items).block(border), popup);
}

fn render_slash(f: &mut Frame, app: &AppState, area: Rect) {
    let popup = centered(area, 40, 60);
    f.render_widget(Clear, popup);
    let items: Vec<ListItem> = AppState::SLASH_KINDS
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let marker = if i == app.slash_sel { "> " } else { "  " };
            ListItem::new(format!("{marker}{}", display_label(k)))
        })
        .collect();
    let border = TuiBlock::default()
        .borders(Borders::ALL)
        .title("Block type");
    f.render_widget(List::new(items).block(border), popup);
}

fn centered(area: Rect, pct_w: u16, pct_h: u16) -> Rect {
    let v = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - pct_h) / 2),
            Constraint::Percentage(pct_h),
            Constraint::Percentage((100 - pct_h) / 2),
        ])
        .split(area)[1];
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - pct_w) / 2),
            Constraint::Percentage(pct_w),
            Constraint::Percentage((100 - pct_w) / 2),
        ])
        .split(v)[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppState;
    use note_core::model::{Block, BlockKind, Page, PageId};
    use ratatui::{backend::TestBackend, Terminal};

    fn app_with_open_page() -> AppState {
        let dir = tempfile::tempdir().unwrap();
        let mut ws = note_core::Workspace::open(dir.path()).unwrap();
        let page = Page {
            id: PageId::new(),
            title: "Home".into(),
            created: String::new(),
            updated: String::new(),
            icon: None,
            blocks: vec![Block::new(BlockKind::Heading {
                level: 1,
                text: "Welcome".into(),
            })],
        };
        ws.save_page(std::path::Path::new("Home.md"), &page)
            .unwrap();
        std::mem::forget(dir); // keep temp dir alive for the test process
        let mut app = AppState::new(ws).unwrap();
        app.open_page(std::path::Path::new("Home.md")).unwrap();
        app
    }

    #[test]
    fn renders_title_and_block_text() {
        let app = app_with_open_page();
        let backend = TestBackend::new(80, 24);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render(f, &app)).unwrap();
        let buf = term.backend().buffer().clone();
        let content: String = buf.content().iter().map(|c| c.symbol()).collect();
        assert!(content.contains("Home"));
        assert!(content.contains("Welcome"));
    }
}
