mod menu;
mod view;

use anyhow::Result;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use crate::ui::theme::Theme;
use crate::welcome::KEYS_HELP;
use menu::{Action, Menu};

enum Sender {
    User,
    System,
}

struct Message {
    sender: Sender,
    text: String,
}

struct App {
    input: String,
    messages: Vec<Message>,
    menu: Menu,
    /// Model picked through the `/` menu, e.g. "Claude › Sonnet".
    model: Option<String>,
    theme: Theme,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            input: String::new(),
            messages: vec![],
            menu: Menu::new(),
            model: None,
            theme: Theme::default(),
            should_quit: false,
        }
    }

    /// Text typed after the `/`, used to filter the top-level menu.
    fn filter(&self) -> String {
        self.input.strip_prefix('/').unwrap_or("").to_string()
    }

    fn on_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }
        let filter = self.filter();
        // The slash menu is open whenever the input starts with `/`.
        match (self.input.starts_with('/'), key.code) {
            // Slash menu open (input starts with `/`)
            (true, KeyCode::Up) => self.menu.move_selection(-1, &filter),
            (true, KeyCode::Down) => self.menu.move_selection(1, &filter),
            (true, KeyCode::Enter | KeyCode::Tab | KeyCode::Right) => {
                if let Some(action) = self.menu.activate(&filter) {
                    self.finalize_menu_selection(action);
                }
            }
            (true, KeyCode::Left) => {
                self.menu.back();
            }
            (true, KeyCode::Esc) => {
                if !self.menu.back() {
                    self.input.clear();
                }
            }
            (true, KeyCode::Backspace) => {
                if !self.menu.back() {
                    self.input.pop();
                    self.menu.selected = 0;
                }
            }
            (true, KeyCode::Char(c)) if !self.menu.is_drilled() => {
                self.input.push(c);
                self.menu.selected = 0;
            }

            // Plain text input
            (false, KeyCode::Char(c)) => self.input.push(c),
            (false, KeyCode::Backspace) => {
                self.input.pop();
            }
            (false, KeyCode::Enter) if !self.input.trim().is_empty() => {
                let text = std::mem::take(&mut self.input);
                self.messages.push(Message {
                    sender: Sender::User,
                    text,
                });
            }
            _ => {}
        }
    }

    /// Run the command for the menu option the user selected.
    fn finalize_menu_selection(&mut self, action: Action) {
        let text = match action {
            Action::ShowHelp => format!(
                "Commands (type / to open)\n{}\n{KEYS_HELP}",
                self.menu.commands_overview()
            ),
            Action::SetModel(model) => {
                self.model = Some(model.to_string());
                format!("✔ Model set to {model}")
            }
            Action::SetTheme(theme) => {
                self.theme = theme;
                format!("✔ Theme set to {}", theme.name)
            }
            Action::NotImplemented => "Not implemented yet.".to_string(),
        };
        self.messages.push(Message {
            sender: Sender::System,
            text,
        });
        self.input.clear();
        self.menu.reset();
    }
}

/// Run the chat screen until the user quits.
pub fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = App::new();
    while !app.should_quit {
        terminal.draw(|f| view::draw(f, &app))?;
        if let Event::Key(key) = event::read()? {
            app.on_key(key);
        }
    }
    Ok(())
}
