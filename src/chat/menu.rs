//! Slash-command menu: a small tree of options you can drill into.

pub struct MenuItem {
    pub label: &'static str,
    pub description: &'static str,
    pub children: Vec<MenuItem>,
}

impl MenuItem {
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}

fn leaf(label: &'static str, description: &'static str) -> MenuItem {
    MenuItem {
        label,
        description,
        children: vec![],
    }
}

fn group(label: &'static str, description: &'static str, children: Vec<MenuItem>) -> MenuItem {
    MenuItem {
        label,
        description,
        children,
    }
}

/// The full command tree shown after typing `/`.
fn build_tree() -> Vec<MenuItem> {
    vec![
        group(
            "Settings",
            "Configure Terminal-AI",
            vec![
                leaf("Theme", "Change colors"),
                leaf("Permissions", "Control what the agent may do"),
                leaf("API keys", "Manage provider keys"),
            ],
        ),
        group(
            "Models",
            "Choose the AI model",
            vec![
                group(
                    "Claude",
                    "Anthropic",
                    vec![
                        leaf("Opus", "Most capable"),
                        leaf("Sonnet", "Balanced"),
                        leaf("Haiku", "Fastest"),
                    ],
                ),
                group(
                    "Codex",
                    "OpenAI",
                    vec![
                        leaf("GPT-5 Codex", "Best for coding"),
                        leaf("GPT-5 Codex Mini", "Faster, cheaper"),
                    ],
                ),
                group(
                    "Gemini",
                    "Google",
                    vec![
                        leaf("2.5 Pro", "Most capable"),
                        leaf("2.5 Flash", "Balanced"),
                        leaf("2.5 Flash-Lite", "Fastest"),
                    ],
                ),
            ],
        ),
        group(
            "Chats",
            "Manage conversations",
            vec![
                leaf("New chat", "Start a fresh conversation"),
                leaf("Resume chat", "Continue a previous conversation"),
                leaf("Clear chat", "Clear the current conversation"),
            ],
        ),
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

    pub fn is_drilled(&self) -> bool {
        !self.path.is_empty()
    }

    /// "Commands" at the top level, otherwise e.g. "Models › Claude".
    pub fn breadcrumb(&self) -> String {
        if self.path.is_empty() {
            "Commands".into()
        } else {
            self.path.join(" › ")
        }
    }

    fn level(&self) -> &[MenuItem] {
        let mut items = &self.root[..];
        for label in &self.path {
            if let Some(item) = items.iter().find(|i| i.label == *label) {
                items = &item.children;
            }
        }
        items
    }

    /// Items at the current level. `filter` only applies at the top level.
    pub fn items(&self, filter: &str) -> Vec<&MenuItem> {
        let filter = filter.to_lowercase();
        self.level()
            .iter()
            .filter(|i| self.is_drilled() || i.label.to_lowercase().contains(&filter))
            .collect()
    }

    pub fn move_selection(&mut self, delta: isize, filter: &str) {
        let len = self.items(filter).len();
        if len > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
        }
    }

    /// Drill into the selected group, or return the full path if it is a leaf.
    pub fn activate(&mut self, filter: &str) -> Option<Vec<&'static str>> {
        let (label, has_children) = {
            let item = *self.items(filter).get(self.selected)?;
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
