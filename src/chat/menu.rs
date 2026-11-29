mod item;

pub use item::MenuItem;

/// The full command tree shown after typing `/`.
fn build_tree() -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            "Settings",
            "Configure Terminal-AI",
            vec![
                MenuItem::new("Theme", "Change colors", vec![]),
                MenuItem::new("Permissions", "Control what the agent may do", vec![]),
                MenuItem::new("API keys", "Manage provider keys", vec![]),
            ],
        ),
        MenuItem::new(
            "Models",
            "Choose the AI model",
            vec![
                MenuItem::new(
                    "Claude",
                    "Anthropic",
                    vec![
                        MenuItem::new("Opus", "Most capable", vec![]),
                        MenuItem::new("Sonnet", "Balanced", vec![]),
                        MenuItem::new("Haiku", "Fastest", vec![]),
                    ],
                ),
                MenuItem::new(
                    "Codex",
                    "OpenAI",
                    vec![
                        MenuItem::new("GPT-5 Codex", "Best for coding", vec![]),
                        MenuItem::new("GPT-5 Codex Mini", "Faster, cheaper", vec![]),
                    ],
                ),
                MenuItem::new(
                    "Gemini",
                    "Google",
                    vec![
                        MenuItem::new("2.5 Pro", "Most capable", vec![]),
                        MenuItem::new("2.5 Flash", "Balanced", vec![]),
                        MenuItem::new("2.5 Flash-Lite", "Fastest", vec![]),
                    ],
                ),
            ],
        ),
        MenuItem::new(
            "Chats",
            "Manage conversations",
            vec![
                MenuItem::new("New chat", "Start a fresh conversation", vec![]),
                MenuItem::new("Resume chat", "Continue a previous conversation", vec![]),
                MenuItem::new("Clear chat", "Clear the current conversation", vec![]),
            ],
        ),
        MenuItem::new("Help", "Show all commands and keys", vec![]),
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

    pub fn is_drilled(&self) -> bool {
        !self.path.is_empty()
    }

    /// "Commands" at the top level, otherwise e.g. "Models › Claude".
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

    /// Items at the current level. `filter` only applies at the top level.
    pub fn filter_items_at_path(&self, filter: &str) -> Vec<&MenuItem> {
        let filter = filter.to_lowercase();
        self.items_at_path()
            .iter()
            .filter(|i| self.is_drilled() || i.label.to_lowercase().contains(&filter))
            .collect()
    }

    pub fn move_selection(&mut self, delta: isize, filter: &str) {
        let len = self.filter_items_at_path(filter).len();
        if len > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
        }
    }

    /// Drill into the selected group, or return the full path if it is a leaf.
    pub fn activate(&mut self, filter: &str) -> Option<Vec<&'static str>> {
        let (label, has_children) = {
            let item = *self.filter_items_at_path(filter).get(self.selected)?;
            (item.label, item.has_children())
        };
        self.path.push(label);
        self.selected = 0;
        if has_children {
            None
        } else {
            let chosen = std::mem::take(&mut self.path);
            Some(chosen)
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
