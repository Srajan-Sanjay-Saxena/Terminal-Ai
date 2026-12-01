use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Position, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, List, ListItem, ListState, Paragraph, Wrap},
};

use super::{App, Sender};
use crate::ui::{gradient::gradient_line, theme::Theme};
use crate::welcome::KEYS_HELP;

const MAX_MENU_ROWS: usize = 8;
const PROMPT: &str = "› ";

pub fn draw(frame: &mut Frame, app: &App) {
    let theme = &app.theme;
    let accent = theme.accent;

    // Paint the whole window with the theme background and primary text color.
    // Later widgets set only their own fg/bg, so they inherit this background.
    frame.render_widget(
        Block::new().style(Style::new().bg(theme.bg).fg(theme.fg)),
        frame.area(),
    );

    // Help opens as a separate page over the chat.
    if app.help_open {
        draw_help(
            frame,
            frame.area(),
            theme,
            &app.menu.commands_overview(),
            app.help_scroll,
        );
        return;
    }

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

    // Messages (or the landing panel when the chat is empty)
    let dim = Style::new().fg(theme.dim);
    if app.messages.is_empty() {
        draw_empty_state(frame, messages_area, theme);
    } else {
        let lines: Vec<Line> = app
            .messages
            .iter()
            .flat_map(|m| match m.sender {
                Sender::User => vec![Line::from(vec![
                    Span::styled("You  ", Style::new().fg(theme.user).bold()),
                    Span::raw(m.text.clone()),
                ])],
                // System messages may span several lines (e.g. /help).
                Sender::System => m
                    .text
                    .lines()
                    .map(|l| Line::from(l.to_string()).fg(theme.system))
                    .collect(),
            })
            .collect();
        let scroll = (lines.len() as u16).saturating_sub(messages_area.height);
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((scroll, 0)),
            messages_area,
        );
    }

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
                        spans.push(Span::styled("  ›", Style::new().fg(accent)));
                    }
                    ListItem::new(Line::from(spans))
                })
                .collect()
        };
        let list = List::new(rows)
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(Style::new().fg(accent))
                    .title(format!(" {} ", app.menu.get_menu_title())),
            )
            .highlight_style(
                Style::new()
                    .fg(theme.highlight_fg)
                    .bg(accent)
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
        Span::styled(PROMPT, Style::new().fg(accent).bold()),
        Span::raw(app.input.as_str()),
    ]);
    let cursor_x = input_area.x + 1 + input_line.width() as u16;
    frame.render_widget(
        Paragraph::new(input_line).block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(accent)),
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
            Span::styled(format!("   model: {model}"), Style::new().fg(theme.status)),
        ])),
        status_area,
    );
}

/// The landing panel shown when the chat has no messages yet: a gradient
/// title, a tagline, and a short guide to the commands.
fn draw_empty_state(frame: &mut Frame, area: Rect, theme: &Theme) {
    let dim = Style::new().fg(theme.dim);
    let accent = Style::new().fg(theme.accent).add_modifier(Modifier::BOLD);

    // Centered header: title, tagline, divider, section heading.
    let header: Vec<Line> = vec![
        gradient_line("T E R M I N A L — A I", rgb(theme.accent), rgb(theme.user)),
        Line::raw(""),
        Line::from("Your AI coding agent, right in the terminal")
            .style(Style::new().fg(theme.fg).add_modifier(Modifier::ITALIC)),
        Line::raw(""),
        Line::from("─".repeat(44)).style(dim),
        Line::raw(""),
        Line::from("Getting started").style(accent),
        Line::raw(""),
    ];

    // Left-aligned command list: label column + description.
    let entry = |label: &'static str, desc: &'static str| {
        Line::from(vec![
            Span::styled(format!("{label:<10}"), Style::new().fg(theme.accent)),
            Span::styled(desc.to_string(), Style::new().fg(theme.fg)),
        ])
    };
    let entries: Vec<Line> = vec![
        entry("/", "Open the command menu"),
        entry("/help", "Show all commands and key bindings"),
        entry("Settings", "Theme, permissions, API keys"),
        entry("Models", "Claude · Codex · Gemini"),
        entry("Chats", "Start, resume, or clear a conversation"),
    ];

    let footer: Vec<Line> = vec![
        Line::raw(""),
        Line::from("Type a message and press Enter · Ctrl+C to quit").style(dim),
    ];

    // Stack the three blocks, vertically centered as a group.
    let [header_area, list_area, footer_area] = Layout::vertical([
        Constraint::Length(header.len() as u16),
        Constraint::Length(entries.len() as u16),
        Constraint::Length(footer.len() as u16),
    ])
    .flex(Flex::Center)
    .areas(area);

    // The command list sits in a fixed-width column, centered horizontally,
    // so the labels line up instead of each line being centered on its own.
    let [list_col] = Layout::horizontal([Constraint::Length(46)])
        .flex(Flex::Center)
        .areas(list_area);

    frame.render_widget(
        Paragraph::new(header).alignment(Alignment::Center),
        header_area,
    );
    frame.render_widget(Paragraph::new(entries).alignment(Alignment::Left), list_col);
    frame.render_widget(
        Paragraph::new(footer).alignment(Alignment::Center),
        footer_area,
    );
}

/// Read the RGB components out of a `Color::Rgb`. Falls back to white.
fn rgb(color: Color) -> (u8, u8, u8) {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (255, 255, 255),
    }
}

/// Full-screen help page: the command tree and key bindings, scrollable.
/// Closed with q or Esc (handled in `App::on_help_key`).
fn draw_help(frame: &mut Frame, area: Rect, theme: &Theme, overview: &str, scroll: u16) {
    let heading = Style::new().fg(theme.accent).add_modifier(Modifier::BOLD);

    let mut lines: Vec<Line> = vec![Line::from("Commands").style(heading), Line::raw("")];
    lines.extend(
        overview
            .lines()
            .map(|l| Line::from(l.to_string()).fg(theme.fg)),
    );
    lines.push(Line::raw(""));
    for l in KEYS_HELP.lines() {
        let style = if l == "Keys" {
            heading
        } else {
            Style::new().fg(theme.fg)
        };
        lines.push(Line::from(l.to_string()).style(style));
    }

    // Clamp the scroll so you cannot page past the end.
    let inner_height = area.height.saturating_sub(2); // minus top/bottom border
    let max_scroll = (lines.len() as u16).saturating_sub(inner_height);
    let scroll = scroll.min(max_scroll);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.accent))
        .title(" Help ")
        .title_bottom(" ↑↓ scroll · q/Esc close ");

    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        area,
    );
}
