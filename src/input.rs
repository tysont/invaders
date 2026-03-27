//! ABOUTME: Maps keyboard events to game actions.
//! ABOUTME: Centralizes all key bindings in one place.

use crossterm::event::{KeyCode, KeyEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    MoveLeft,
    MoveRight,
    Shoot,
    Pause,
    Quit,
    Confirm,
    NavUp,
    NavDown,
}

pub fn map_key(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Left | KeyCode::Char('a') => Some(Action::MoveLeft),
        KeyCode::Right | KeyCode::Char('d') => Some(Action::MoveRight),
        KeyCode::Char(' ') => Some(Action::Shoot),
        KeyCode::Char('p') | KeyCode::Esc => Some(Action::Pause),
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Enter => Some(Action::Confirm),
        KeyCode::Up | KeyCode::Char('w') => Some(Action::NavUp),
        KeyCode::Down | KeyCode::Char('s') => Some(Action::NavDown),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn movement_keys() {
        assert_eq!(map_key(key(KeyCode::Left)), Some(Action::MoveLeft));
        assert_eq!(map_key(key(KeyCode::Right)), Some(Action::MoveRight));
        assert_eq!(map_key(key(KeyCode::Char('a'))), Some(Action::MoveLeft));
        assert_eq!(map_key(key(KeyCode::Char('d'))), Some(Action::MoveRight));
    }

    #[test]
    fn action_keys() {
        assert_eq!(map_key(key(KeyCode::Char(' '))), Some(Action::Shoot));
        assert_eq!(map_key(key(KeyCode::Char('q'))), Some(Action::Quit));
        assert_eq!(map_key(key(KeyCode::Enter)), Some(Action::Confirm));
    }

    #[test]
    fn unknown_keys_return_none() {
        assert_eq!(map_key(key(KeyCode::Char('z'))), None);
    }
}
