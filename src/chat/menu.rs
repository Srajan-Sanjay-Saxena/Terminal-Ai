mod item;

pub use item::{Action, MenuItem};

/// The result of activating the highlighted menu item.
pub enum Activation {
    /// Moved into a sub-menu (a group).
    Entered,
    /// A leaf was selected; run this action.
    Chosen(Action),
    /// Nothing to activate (the filtered list was empty).
    Empty,
}

/// The full command tree shown after typing `/`.
fn build_tree() -> Vec<MenuItem> {
    use crate::ui::theme::Theme;
    use item::Action::*;
    vec![
        MenuItem::group(
            "Settings",
            "Configure Terminal-AI",
            vec![
                MenuItem::group(
                    "Theme",
                    "Change colors",
                    vec![
                        MenuItem::leaf("Default", "Blue & violet", SetTheme(Theme::DEFAULT)),
                        MenuItem::leaf("Ocean", "Cool teal", SetTheme(Theme::OCEAN)),
                        MenuItem::leaf("Forest", "Greens", SetTheme(Theme::FOREST)),
                        MenuItem::leaf("Sunset", "Warm orange", SetTheme(Theme::SUNSET)),
                        MenuItem::leaf("Mono", "Grayscale", SetTheme(Theme::MONO)),
                    ],
                ),
                MenuItem::leaf(
                    "Permissions",
                    "Control what the agent may do",
                    NotImplemented,
                ),
                MenuItem::leaf("API keys", "Manage provider keys", NotImplemented),
            ],
        ),
        MenuItem::group(
            "Models",
            "Choose the AI model",
            vec![
                MenuItem::group(
                    "Claude",
                    "Anthropic",
                    vec![
                        MenuItem::leaf("Opus", "Most capable", SetModel("Claude › Opus")),
                        MenuItem::leaf("Sonnet", "Balanced", SetModel("Claude › Sonnet")),
                        MenuItem::leaf("Haiku", "Fastest", SetModel("Claude › Haiku")),
                    ],
                ),
                MenuItem::group(
                    "Codex",
                    "OpenAI",
                    vec![
                        MenuItem::leaf(
                            "GPT-5 Codex",
                            "Best for coding",
                            SetModel("Codex › GPT-5 Codex"),
                        ),
                        MenuItem::leaf(
                            "GPT-5 Codex Mini",
                            "Faster, cheaper",
                            SetModel("Codex › GPT-5 Codex Mini"),
                        ),
                    ],
                ),
                MenuItem::group(
                    "Gemini",
                    "Google",
                    vec![
                        MenuItem::leaf("2.5 Pro", "Most capable", SetModel("Gemini › 2.5 Pro")),
                        MenuItem::leaf("2.5 Flash", "Balanced", SetModel("Gemini › 2.5 Flash")),
                        MenuItem::leaf(
                            "2.5 Flash-Lite",
                            "Fastest",
                            SetModel("Gemini › 2.5 Flash-Lite"),
                        ),
                    ],
                ),
            ],
        ),
        MenuItem::group(
            "Chats",
            "Manage conversations",
            vec![
                MenuItem::leaf("New chat", "Start a fresh conversation", NotImplemented),
                MenuItem::leaf(
                    "Resume chat",
                    "Continue a previous conversation",
                    NotImplemented,
                ),
                MenuItem::leaf(
                    "Clear chat",
                    "Clear the current conversation",
                    NotImplemented,
                ),
            ],
        ),
        MenuItem::leaf("Help", "Show all commands and keys", ShowHelp),
    ]
}

/// Navigation state over the command tree.
pub struct Menu {
    root: Vec<MenuItem>,
    /// Labels of the groups we have drilled into (empty = top level).
    path: Vec<&'static str>,
    pub selected: usize,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            root: build_tree(),
            path: vec![],
            selected: 0,
        }
    }

    /// Every command in the tree, one per line, indented by depth.
    /// Built from the tree itself so it always matches the real menu.
    pub fn commands_overview(&self) -> String {
        fn walk(items: &[MenuItem], depth: usize, out: &mut String) {
            for item in items {
                let name = format!("{}{}", "  ".repeat(depth + 1), item.label);
                out.push_str(&format!("{name:<26}{}\n", item.description));
                walk(&item.children, depth + 1, out);
            }
        }
        let mut out = String::new();
        walk(&self.root, 0, &mut out);
        out
    }

    pub fn get_menu_title(&self) -> String {
        if self.path.is_empty() {
            "Commands".into()
        } else {
            self.path.join(" › ")
        }
    }

    fn items_at_path(&self) -> &[MenuItem] {
        let mut items = &self.root[..];
        for label in &self.path {
            if let Some(item) = items.iter().find(|i| i.label == *label) {
                items = &item.children;
            }
        }
        items
    }

    /// Children of the current level whose label contains `filter`
    /// (case-insensitive). Filtering applies at every level.
    pub fn filter_items_at_path(&self, filter: &str) -> Vec<&MenuItem> {
        let filter = filter.to_lowercase();
        self.items_at_path()
            .iter()
            .filter(|i| i.label.to_lowercase().contains(&filter))
            .collect()
    }

    pub fn move_selection(&mut self, delta: isize, filter: &str) {
        let len = self.filter_items_at_path(filter).len();
        if len > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
        }
    }

    /// Open the highlighted item (from the filtered list).
    pub fn activate(&mut self, filter: &str) -> Activation {
        let (label, action) = match self.filter_items_at_path(filter).get(self.selected) {
            Some(item) => (item.label, item.action.clone()),
            None => return Activation::Empty,
        };
        self.path.push(label);
        self.selected = 0;
        match action {
            Some(action) => Activation::Chosen(action),
            None => Activation::Entered,
        }
    }

    /// Go up one level. Returns false if already at the top.
    pub fn back(&mut self) -> bool {
        let moved = self.path.pop().is_some();
        if moved {
            self.selected = 0;
        }
        moved
    }

    pub fn reset(&mut self) {
        self.path.clear();
        self.selected = 0;
    }
}
