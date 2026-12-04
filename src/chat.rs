mod menu;
mod view;

use anyhow::Result;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use crate::ui::theme::Theme;
use menu::{Action, Activation, Menu};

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
    /// When true, the help overlay is shown instead of the chat.
    help_open: bool,
    /// Vertical scroll offset of the help overlay.
    help_scroll: u16,
    /// Request a full screen repaint on the next frame (recovers from the
    /// partial-update glitches some terminals show after big changes).
    needs_full_redraw: bool,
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
            help_open: false,
            help_scroll: 0,
            needs_full_redraw: false,
            should_quit: false,
        }
    }

    /// Text typed after the `/`, used to filter the current menu level.
    fn filter(&self) -> String {
        self.input.strip_prefix('/').unwrap_or("").to_string()
    }

    /// Reset the filter to empty (just `/`) when the menu level changes.
    fn clear_filter(&mut self) {
        self.input = "/".to_string();
        self.menu.selected = 0;
    }

    fn on_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }
        if self.help_open {
            self.on_help_key(key.code);
            return;
        }
        let filter = self.filter();
        // The slash menu is open whenever the input starts with `/`.
        match (self.input.starts_with('/'), key.code) {
            // Slash menu open (input starts with `/`)
            (true, KeyCode::Up) => self.menu.move_selection(-1, &filter),
            (true, KeyCode::Down) => self.menu.move_selection(1, &filter),
            (true, KeyCode::Enter | KeyCode::Tab | KeyCode::Right) => {
                match self.menu.activate(&filter) {
                    Activation::Chosen(action) => self.finalize_menu_selection(action),
                    // Entered a sub-menu: start filtering its children fresh.
                    Activation::Entered => self.clear_filter(),
                    Activation::Empty => {}
                }
            }
            (true, KeyCode::Left) => {
                if self.menu.back() {
                    self.clear_filter();
                }
            }
            (true, KeyCode::Esc) => {
                if self.menu.back() {
                    self.clear_filter();
                } else {
                    self.input.clear();
                }
            }
            (true, KeyCode::Backspace) => {
                if !self.filter().is_empty() {
                    // Delete a character of the current level's filter.
                    self.input.pop();
                    self.menu.selected = 0;
                } else if self.menu.back() {
                    // Filter already empty: go up a level.
                    self.clear_filter();
                } else {
                    // At the top with an empty filter: delete the `/` to close.
                    self.input.pop();
                }
            }
            (true, KeyCode::Char(c)) => {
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

    /// Keys while the help overlay is open: scroll, or close with q/Esc.
    fn on_help_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.help_open = false;
                self.needs_full_redraw = true;
            }
            KeyCode::Up => self.help_scroll = self.help_scroll.saturating_sub(1),
            KeyCode::Down => self.help_scroll = self.help_scroll.saturating_add(1),
            _ => {}
        }
    }

    /// Run the command for the menu option the user selected.
    fn finalize_menu_selection(&mut self, action: Action) {
        self.input.clear();
        self.menu.reset();
        self.needs_full_redraw = true;

        let text = match action {
            Action::ShowHelp => {
                self.help_open = true;
                self.help_scroll = 0;
                return;
            }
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
    }
}

/// Run the chat screen until the user quits.
pub fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = App::new();
    // Start from a clean screen so nothing from the welcome screen lingers.
    terminal.clear()?;
    while !app.should_quit {
        if app.needs_full_redraw {
            terminal.clear()?;
            app.needs_full_redraw = false;
        }
        terminal.draw(|f| view::draw(f, &app))?;
        if let Event::Key(key) = event::read()? {
            // Ctrl+L forces a full repaint, the usual way to recover a
            // terminal whose display has become garbled.
            if key.code == KeyCode::Char('l') && key.modifiers.contains(KeyModifiers::CONTROL) {
                terminal.clear()?;
                continue;
            }
            app.on_key(key);
        }
    }
    Ok(())
}
