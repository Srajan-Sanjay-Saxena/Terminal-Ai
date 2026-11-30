use crate::ui::theme::Theme;

/// What happens when a leaf menu item is selected.
///
/// Every variant must be handled in `App::finalize_menu_selection`, so adding
/// one here forces the handler to deal with it (the compiler checks the match).
#[derive(Clone)]
pub enum Action {
    /// Show the list of commands and key bindings.
    ShowHelp,
    /// Set the active model. Holds the display name, e.g. "Claude › Sonnet".
    SetModel(&'static str),
    /// Switch the color palette.
    SetTheme(Theme),
    /// A leaf that has no behavior wired up yet.
    NotImplemented,
}

/// One entry in the slash-command menu.
///
/// A group has `children` and no `action`. A leaf has an `action` and no
/// children. The two constructors (`group`, `leaf`) enforce that split.
pub struct MenuItem {
    pub label: &'static str,
    pub description: &'static str,
    pub children: Vec<MenuItem>,
    pub action: Option<Action>,
}

impl MenuItem {
    /// A group you drill into. Shows a `›` marker and has no action.
    pub(super) fn group(
        label: &'static str,
        description: &'static str,
        children: Vec<MenuItem>,
    ) -> Self {
        Self {
            label,
            description,
            children,
            action: None,
        }
    }

    /// A final choice. Selecting it runs `action`.
    pub(super) fn leaf(label: &'static str, description: &'static str, action: Action) -> Self {
        Self {
            label,
            description,
            children: vec![],
            action: Some(action),
        }
    }

    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}
