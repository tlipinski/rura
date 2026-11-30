use crate::theme::Theme;
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::buffer::Buffer;
use ratatui::layout::Constraint::Length;
use ratatui::layout::{Constraint, Direction, Layout, Margin, Position, Rect};
use ratatui::prelude::Widget;
use ratatui::style::{Styled, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Shadow};
use std::cell::Cell;
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

const MAX_DIGITS: usize = 6;

pub struct DiffContextWidget {
    input: Input,
    theme: Theme,
    input_area: Cell<Rect>,
}

impl DiffContextWidget {
    pub fn new(theme: Theme) -> Self {
        Self {
            input: Input::default(),
            theme,
            input_area: Cell::new(Rect::default()),
        }
    }

    pub fn open(&mut self, current: Option<usize>) {
        self.input = Input::new(current.map(|v| v.to_string()).unwrap_or_default());
    }

    pub fn value(&self) -> Option<usize> {
        self.input.value().parse().ok()
    }

    pub fn handle_event(&mut self, event: &Event) {
        if let Event::Key(KeyEvent {
            code: KeyCode::Char(c),
            ..
        }) = event
            && (!c.is_ascii_digit() || self.input.value().len() >= MAX_DIGITS)
        {
            return;
        }
        self.input.handle_event(event);
    }

    pub fn cursor(&self) -> Position {
        let area = self.input_area.get();
        Position::new(area.x + self.input.visual_cursor() as u16, area.y)
    }
}

impl Widget for &DiffContextWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let hints = Line::from(vec![
            "Empty ".bold(),
            "No limit | ".into(),
            "Enter ".bold(),
            "Apply | ".into(),
            "Esc ".bold(),
            "Cancel".into(),
        ]);

        let width = hints.width() as u16 + 4;
        let popup_area = area.centered(Constraint::Length(width), Constraint::Length(6));
        let popup_inner_area = popup_area.inner(Margin::new(1, 1));

        let [input_box_area, hints_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Length(3), Length(1)])
            .areas(popup_inner_area);

        Clear.render(popup_area, buf);
        Block::default()
            .borders(Borders::ALL)
            .title(" Diff context lines ")
            .set_style(self.theme.popup)
            .shadow(Shadow::dark_shade())
            .render(popup_area, buf);

        self.input_area.set(input_box_area.inner(Margin::new(1, 1)));
        Paragraph::new(self.input.value())
            .block(Block::default().borders(Borders::ALL))
            .render(input_box_area, buf);

        hints.right_aligned().render(hints_area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ThemeConfig;
    use crossterm::event::KeyModifiers;

    fn widget() -> DiffContextWidget {
        DiffContextWidget::new(Theme::from_config(&ThemeConfig::default()))
    }

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn editing_value() {
        let mut w = widget();
        w.open(Some(3));
        assert_eq!(w.value(), Some(3));

        w.handle_event(&key(KeyCode::Char('5')));
        assert_eq!(w.value(), Some(35));

        w.handle_event(&key(KeyCode::Char('x')));
        assert_eq!(w.value(), Some(35));

        w.handle_event(&key(KeyCode::Backspace));
        w.handle_event(&key(KeyCode::Backspace));
        assert_eq!(w.value(), None);

        for _ in 0..10 {
            w.handle_event(&key(KeyCode::Char('9')));
        }
        assert_eq!(w.value(), Some(999_999));
    }

    #[test]
    fn opens_empty_when_unlimited() {
        let mut w = widget();
        w.open(None);
        assert_eq!(w.value(), None);
    }
}
