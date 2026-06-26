use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Insert,
    Search,
    SlashMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Editor,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Quit,
    ToggleFocus,
    MoveUp,
    MoveDown,
    Top,
    Bottom,
    OpenSelected,
    NewPage,
    ToggleExpand,
    NewBlock,
    EnterInsert,
    DeleteBlock,
    MoveBlockUp,
    MoveBlockDown,
    Undo,
    Redo,
    Save,
    OpenSearch,
    OpenSlashMenu,
    InsertChar(char),
    Backspace,
    Commit,
    Cancel,
    Confirm,
}

pub fn map_key(mode: Mode, focus: Focus, key: KeyEvent) -> Option<Action> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    match mode {
        Mode::Insert => match key.code {
            KeyCode::Esc => Some(Action::Commit),
            KeyCode::Backspace => Some(Action::Backspace),
            KeyCode::Char(c) => Some(Action::InsertChar(c)),
            _ => None,
        },
        Mode::Search => match key.code {
            KeyCode::Esc => Some(Action::Cancel),
            KeyCode::Enter => Some(Action::Confirm),
            KeyCode::Backspace => Some(Action::Backspace),
            KeyCode::Up => Some(Action::MoveUp),
            KeyCode::Down => Some(Action::MoveDown),
            KeyCode::Char(c) => Some(Action::InsertChar(c)),
            _ => None,
        },
        Mode::SlashMenu => match key.code {
            KeyCode::Esc => Some(Action::Cancel),
            KeyCode::Enter => Some(Action::Confirm),
            KeyCode::Up | KeyCode::Char('k') => Some(Action::MoveUp),
            KeyCode::Down | KeyCode::Char('j') => Some(Action::MoveDown),
            _ => None,
        },
        Mode::Normal => {
            if ctrl {
                return match key.code {
                    KeyCode::Char('s') => Some(Action::Save),
                    KeyCode::Char('r') => Some(Action::Redo),
                    _ => None,
                };
            }
            match (focus, key.code) {
                (_, KeyCode::Char('q')) => Some(Action::Quit),
                (_, KeyCode::Tab) => Some(Action::ToggleFocus),
                (_, KeyCode::Char('j')) | (_, KeyCode::Down) => Some(Action::MoveDown),
                (_, KeyCode::Char('k')) | (_, KeyCode::Up) => Some(Action::MoveUp),
                (_, KeyCode::Char('g')) => Some(Action::Top),
                (_, KeyCode::Char('G')) => Some(Action::Bottom),
                (Focus::Editor, KeyCode::Char('/')) => Some(Action::OpenSlashMenu),
                (Focus::Sidebar, KeyCode::Char('/')) => Some(Action::OpenSearch),
                (_, KeyCode::Char('u')) => Some(Action::Undo),
                (Focus::Sidebar, KeyCode::Enter) => Some(Action::OpenSelected),
                (Focus::Sidebar, KeyCode::Char('o')) => Some(Action::NewPage),
                (Focus::Sidebar, KeyCode::Char(' ')) => Some(Action::ToggleExpand),
                (Focus::Editor, KeyCode::Char('o')) => Some(Action::NewBlock),
                (Focus::Editor, KeyCode::Char('i')) | (Focus::Editor, KeyCode::Enter) => {
                    Some(Action::EnterInsert)
                }
                (Focus::Editor, KeyCode::Char('x')) => Some(Action::DeleteBlock),
                (Focus::Editor, KeyCode::Char('J')) => Some(Action::MoveBlockDown),
                (Focus::Editor, KeyCode::Char('K')) => Some(Action::MoveBlockUp),
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn k(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }
    fn ctrl(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    #[test]
    fn normal_editor_movement_and_edit() {
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, k(KeyCode::Char('j'))),
            Some(Action::MoveDown)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, k(KeyCode::Char('k'))),
            Some(Action::MoveUp)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, k(KeyCode::Char('o'))),
            Some(Action::NewBlock)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, k(KeyCode::Char('i'))),
            Some(Action::EnterInsert)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, ctrl('s')),
            Some(Action::Save)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, k(KeyCode::Char('u'))),
            Some(Action::Undo)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, ctrl('r')),
            Some(Action::Redo)
        ));
    }

    #[test]
    fn insert_mode_text_entry() {
        assert!(matches!(
            map_key(Mode::Insert, Focus::Editor, k(KeyCode::Char('x'))),
            Some(Action::InsertChar('x'))
        ));
        assert!(matches!(
            map_key(Mode::Insert, Focus::Editor, k(KeyCode::Backspace)),
            Some(Action::Backspace)
        ));
        assert!(matches!(
            map_key(Mode::Insert, Focus::Editor, k(KeyCode::Esc)),
            Some(Action::Commit)
        ));
    }

    #[test]
    fn sidebar_navigation() {
        assert!(matches!(
            map_key(Mode::Normal, Focus::Sidebar, k(KeyCode::Enter)),
            Some(Action::OpenSelected)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Sidebar, k(KeyCode::Char('o'))),
            Some(Action::NewPage)
        ));
    }

    #[test]
    fn slash_and_search_are_focus_aware() {
        assert!(matches!(
            map_key(Mode::Normal, Focus::Editor, k(KeyCode::Char('/'))),
            Some(Action::OpenSlashMenu)
        ));
        assert!(matches!(
            map_key(Mode::Normal, Focus::Sidebar, k(KeyCode::Char('/'))),
            Some(Action::OpenSearch)
        ));
    }

    #[test]
    fn search_mode() {
        assert!(matches!(
            map_key(Mode::Search, Focus::Sidebar, k(KeyCode::Char('a'))),
            Some(Action::InsertChar('a'))
        ));
        assert!(matches!(
            map_key(Mode::Search, Focus::Sidebar, k(KeyCode::Enter)),
            Some(Action::Confirm)
        ));
        assert!(matches!(
            map_key(Mode::Search, Focus::Sidebar, k(KeyCode::Esc)),
            Some(Action::Cancel)
        ));
    }
}
