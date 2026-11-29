use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, List, ListItem, ListState, Paragraph, Wrap},
};

use super::{App, Sender};

const MAX_MENU_ROWS: usize = 8;
const ACCENT: Color = Color::Rgb(120, 140, 255);
const PROMPT: &str = "› ";

pub fn draw(frame: &mut Frame, app: &App) {
    // The slash menu is open whenever the input starts with `/`.
    let menu_open = app.input.starts_with('/');
    let filter = app.filter();
    let menu_items = if menu_open {
        app.menu.filter_items_at_path(&filter)
    } else {
        vec![]
    };
    let menu_height = if menu_open {
        menu_items.len().clamp(1, MAX_MENU_ROWS) as u16 + 2
    } else {
        0
    };

    let [messages_area, menu_area, input_area, status_area] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(menu_height),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    // Messages
    let dim = Style::new().fg(Color::DarkGray);
    let lines: Vec<Line> = if app.messages.is_empty() {
        vec![Line::from("Type a message, or / for commands").style(dim)]
    } else {
        app.messages
            .iter()
            .flat_map(|m| match m.sender {
                Sender::User => vec![Line::from(vec![
                    Span::styled("You  ", Style::new().fg(Color::Cyan).bold()),
                    Span::raw(m.text.clone()),
                ])],
                // System messages may span several lines (e.g. /help).
                Sender::System => m
                    .text
                    .lines()
                    .map(|l| Line::from(l.to_string()).fg(Color::Green))
                    .collect(),
            })
            .collect()
    };
    let scroll = (lines.len() as u16).saturating_sub(messages_area.height);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        messages_area,
    );

    // Slash menu
    if menu_open {
        let rows: Vec<ListItem> = if menu_items.is_empty() {
            vec![ListItem::new("No matching commands").style(dim)]
        } else {
            menu_items
                .iter()
                .map(|item| {
                    let mut spans = vec![
                        Span::styled(format!("{:<18}", item.label), Style::new().bold()),
                        Span::styled(item.description, dim),
                    ];
                    if item.has_children() {
                        spans.push(Span::styled("  ›", Style::new().fg(ACCENT)));
                    }
                    ListItem::new(Line::from(spans))
                })
                .collect()
        };
        let list = List::new(rows)
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(Style::new().fg(ACCENT))
                    .title(format!(" {} ", app.menu.get_menu_title())),
            )
            .highlight_style(
                Style::new()
                    .fg(Color::Black)
                    .bg(ACCENT)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▸ ");
        let mut state = ListState::default();
        if !menu_items.is_empty() {
            state.select(Some(app.menu.selected.min(menu_items.len() - 1)));
        }
        frame.render_stateful_widget(list, menu_area, &mut state);
    }

    // Input box
    let input_line = Line::from(vec![
        Span::styled(PROMPT, Style::new().fg(ACCENT).bold()),
        Span::raw(app.input.as_str()),
    ]);
    let cursor_x = input_area.x + 1 + input_line.width() as u16;
    frame.render_widget(
        Paragraph::new(input_line).block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(ACCENT)),
        ),
        input_area,
    );
    frame.set_cursor_position(Position::new(cursor_x, input_area.y + 1));

    // Status bar
    let model = app.model.as_deref().unwrap_or("none");
    let hint = if menu_open {
        " ↑↓ move · Enter/→ select · ←/Esc back · Ctrl+C quit"
    } else {
        " / commands · Enter send · Ctrl+C quit"
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(hint, dim),
            Span::styled(format!("   model: {model}"), Style::new().fg(Color::Yellow)),
        ])),
        status_area,
    );
}
