mod menu;
mod view;

use anyhow::Result;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use crate::welcome::KEYS_HELP;
use menu::Menu;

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
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            input: String::new(),
            messages: vec![],
            menu: Menu::new(),
            model: None,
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
                if let Some(path) = self.menu.activate(&filter) {
                    self.choose(path);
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

    /// A leaf option was selected.
    fn choose(&mut self, path: Vec<&'static str>) {
        let text = if path == ["Help"] {
            format!(
                "Commands (type / to open)\n{}\n{KEYS_HELP}",
                self.menu.commands_overview()
            )
        } else {
            if path.first() == Some(&"Models") && path.len() > 1 {
                self.model = Some(path[1..].join(" › "));
            }
            format!("✔ {}", path.join(" › "))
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
