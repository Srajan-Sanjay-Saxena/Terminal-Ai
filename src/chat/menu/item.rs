/// One entry in the slash-command menu. An item with no `children` is a final choice.
pub struct MenuItem {
    pub label: &'static str,
    pub description: &'static str,
    pub children: Vec<MenuItem>,
}

impl MenuItem {
    /// Build a menu item. Pass an empty `children` for a final choice.
    pub(super) fn new(
        label: &'static str,
        description: &'static str,
        children: Vec<MenuItem>,
    ) -> Self {
        Self {
            label,
            description,
            children,
        }
    }

    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}
