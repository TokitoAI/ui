//! The description of one menu row for [`MenuUi`](super::MenuUi): its label,
//! icon, shortcut and state, plus the checkbox state a toggle item carries.
use super::menu::MenuRow;

/// How an item is coloured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MenuItemVariant {
    /// The foreground colour.
    #[default]
    Default,
    /// The destructive colour, for an action that deletes or discards.
    Destructive,
}

/// The state of a checkbox item.
///
/// ```
/// use tokito_ui::components::CheckState;
/// assert_eq!(CheckState::from(true), CheckState::Checked);
/// assert_eq!(CheckState::Indeterminate.toggled(), CheckState::Checked);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CheckState {
    #[default]
    Unchecked,
    Checked,
    /// Some but not all of what the item stands for is on. A click turns it on.
    Indeterminate,
}

impl CheckState {
    /// The state a click moves to: checked becomes unchecked, anything else
    /// becomes checked.
    #[must_use]
    pub fn toggled(self) -> Self {
        match self {
            Self::Checked => Self::Unchecked,
            Self::Unchecked | Self::Indeterminate => Self::Checked,
        }
    }
}

impl From<bool> for CheckState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// One row of a menu: a label with an optional icon and shortcut.
///
/// Pass it to [`MenuUi::item`](super::MenuUi::item) or one of the checkbox,
/// radio and submenu methods.
///
/// ```
/// use tokito_ui::components::{MenuItem, MenuItemVariant};
/// let delete = MenuItem::new("Delete")
///     .icon(tokito_ui::icons::ph::TRASH)
///     .shortcut("⌫")
///     .variant(MenuItemVariant::Destructive);
/// # let _ = delete;
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct MenuItem<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    shortcut: Option<&'a str>,
    inset: bool,
    variant: MenuItemVariant,
    disabled: bool,
    keep_open: bool,
    typeahead: Option<&'a str>,
}

impl<'a> MenuItem<'a> {
    /// An item with `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            shortcut: None,
            inset: false,
            variant: MenuItemVariant::Default,
            disabled: false,
            keep_open: false,
            typeahead: None,
        }
    }
    /// A Phosphor glyph before the label.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }
    /// A muted shortcut at the end (shadcn `DropdownMenuShortcut`).
    pub fn shortcut(mut self, kbd: &'a str) -> Self {
        self.shortcut = Some(kbd);
        self
    }
    /// Leave room for an icon or check, so the label lines up with the rows
    /// that have one.
    pub fn inset(mut self, yes: bool) -> Self {
        self.inset = yes;
        self
    }
    /// Colour the item.
    pub fn variant(mut self, variant: MenuItemVariant) -> Self {
        self.variant = variant;
        self
    }
    /// Dim the item and skip it in keyboard navigation. It stays visible.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    /// A click does not close the menu (Radix `onSelect` with `preventDefault`).
    pub fn keep_open(mut self, yes: bool) -> Self {
        self.keep_open = yes;
        self
    }
    /// What typeahead matches instead of the label (Radix `textValue`).
    pub fn typeahead_label(mut self, text: &'a str) -> Self {
        self.typeahead = Some(text);
        self
    }

    /// The row this item paints as.
    pub(super) fn row(&self) -> MenuRow<'a> {
        let mut row = MenuRow::new(self.label)
            .indent(self.inset)
            .destructive(self.variant == MenuItemVariant::Destructive)
            .disabled(self.disabled)
            .keep_open(self.keep_open);
        row.icon = self.icon;
        row.hint = self.shortcut.unwrap_or("");
        row.typeahead = self.typeahead;
        row
    }
}
