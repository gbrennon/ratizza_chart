use std::{io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

mod app;
mod ui;

use app::{App, InputField};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let result = run(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut app = App::default();
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, &app))?;
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                handle_key(&mut app, key);
            }
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
        return;
    }
    match key.code {
        KeyCode::Esc => app.should_quit = true,
        KeyCode::Char('q')
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && app.label_input.is_empty()
                && app.percentage_input.is_empty() =>
        {
            app.should_quit = true
        }
        KeyCode::Tab | KeyCode::BackTab => app.cycle_focus(),
        KeyCode::Enter => app.add_from_inputs(),
        KeyCode::Up => app.move_selection(-1),
        KeyCode::Down => app.move_selection(1),
        KeyCode::Char('e')
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && app.label_input.is_empty()
                && app.percentage_input.is_empty() =>
        {
            app.begin_edit()
        }
        KeyCode::Char('d')
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && app.label_input.is_empty()
                && app.percentage_input.is_empty() =>
        {
            app.delete_selected()
        }
        KeyCode::Backspace => remove_last_character(app),
        KeyCode::Char(character) => input_character(app, character),
        _ => {}
    }
}

fn input_character(app: &mut App, character: char) {
    match app.focused_field {
        InputField::Label => app.label_input.push(character),
        InputField::Percentage if character.is_ascii_digit() || character == '.' => {
            app.percentage_input.push(character)
        }
        InputField::Percentage => {}
    }
}

fn remove_last_character(app: &mut App) {
    match app.focused_field {
        InputField::Label => {
            app.label_input.pop();
        }
        InputField::Percentage => {
            app.percentage_input.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Slice;

    #[test]
    fn ctrl_e_edits_selected_slice() {
        let mut app = App::with_slices(vec![Slice::new("Cheese", 25.0)]);
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL),
        );
        assert_eq!(app.label_input, "Cheese");
        assert_eq!(app.percentage_input, "25");
    }

    #[test]
    fn bare_e_does_not_edit_selected_slice() {
        let mut app = App::with_slices(vec![Slice::new("Cheese", 25.0)]);
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
        );
        assert_eq!(app.label_input, "e");
        assert!(app.percentage_input.is_empty());
    }
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;
    use crate::app::Slice;

    #[test]
    fn ctrl_d_deletes_selected_slice() {
        let mut app = App::with_slices(vec![Slice::new("Cheese", 25.0)]);
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
        );
        assert!(app.slices.is_empty());
    }

    #[test]
    fn ctrl_q_quits_but_bare_q_is_input() {
        let mut app = App::default();
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
        );
        assert_eq!(app.label_input, "q");
        assert!(!app.should_quit);

        app.label_input.clear();
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        );
        assert!(app.should_quit);
    }
}
