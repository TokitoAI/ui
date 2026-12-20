//! The conversation sidebar and the rail it collapses into.
//!
//! Reach for [`conversation_sidebar`] on the Chat tab to list threads, with
//! rows from [`thread_row`](crate::studio::thread_row) or
//! [`thread_list`](crate::studio::thread_list). Swap it for
//! [`conversation_sidebar_rail`] when the user collapses it.

use crate::components::*;
use crate::icons;
use crate::studio::labels::StudioLabels;
use crate::tokens::Tokens;
use egui::{Align, Layout, Response, RichText, Role, Stroke, Ui};
use std::hash::Hash;

/// Actions emitted by the [`conversation_sidebar`] header / chrome (not the
/// individual rows, those return their own `Response`).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SidebarAction {
    /// User hit "+ New conversation".
    NewConversation,
    /// User collapsed the sidebar.
    Collapse,
    /// User asked to bring a collapsed sidebar back (from
    /// [`conversation_sidebar_rail`]).
    Expand,
}

/// The visible and spoken words of the conversation sidebar.
#[must_use]
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct ConversationSidebarOptions<'a> {
    /// `None` uses [`StudioLabels::conversations`].
    pub title: Option<&'a str>,
    /// `None` uses [`StudioLabels::new_conversation`].
    pub new_conversation: Option<&'a str>,
    /// `None` uses [`StudioLabels::collapse_sidebar`].
    pub collapse: Option<&'a str>,
    /// `None` uses [`StudioLabels::show_conversations`].
    pub expand: Option<&'a str>,
}

impl<'a> ConversationSidebarOptions<'a> {
    /// Start with every word taken from [`StudioLabels`].
    pub fn new() -> Self {
        Self::default()
    }
    /// Set the header title. It also names the navigation landmark.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }
    /// Set the name of the "new conversation" header button, shown as its
    /// tooltip and read as its accessible name.
    pub fn new_conversation(mut self, label: &'a str) -> Self {
        self.new_conversation = Some(label);
        self
    }
    /// Set the name of the collapse header button, shown as its tooltip and
    /// read as its accessible name.
    pub fn collapse(mut self, label: &'a str) -> Self {
        self.collapse = Some(label);
        self
    }
    /// Set the name of the button on [`conversation_sidebar_rail`], shown as
    /// its tooltip and read as its accessible name.
    pub fn expand(mut self, label: &'a str) -> Self {
        self.expand = Some(label);
        self
    }
}

/// What [`conversation_sidebar_with`] returns.
#[must_use]
pub struct SidebarResponse<R> {
    /// What the `body` closure returned.
    pub inner: R,
    /// The header button pressed this frame, if any.
    pub action: Option<SidebarAction>,
}

fn named_icon_button(ui: &mut Ui, t: &Tokens, glyph: &str, name: &str) -> Response {
    let glyph = crate::theme::directional_icon(ui.ctx(), glyph);
    let r = icon_button(
        ui,
        t,
        glyph,
        t.spacing.s5 + t.spacing.half,
        t.colors.subtle_foreground,
    )
    .on_hover_text(name);
    crate::a11y::button(&r, name);
    r
}

/// Draw the Chat-tab conversation sidebar with the default words and the id
/// `"conversation_sidebar"`. Use [`conversation_sidebar_with`] to set either.
///
/// Chrome only: the caller paints the rows inside `body`, usually through a
/// [`thread_list`](crate::studio::thread_list), and the body scrolls
/// vertically. The expected layout is design-scoped threads, then
/// [`sidebar_divider`], then the pinned Workshop row. It returns the header
/// button pressed this frame, if any.
///
/// See [`conversation_sidebar_with`] for keyboard and accessibility.
///
/// ```
/// # use tokito_ui::{studio::{conversation_sidebar, SidebarAction}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut collapsed = false;
/// if let Some(SidebarAction::Collapse) = conversation_sidebar(ui, &t, |ui| {
///     ui.label("rows go here");
/// }) {
///     collapsed = true;
/// }
/// assert!(!collapsed);
/// # });
/// ```
pub fn conversation_sidebar(
    ui: &mut Ui,
    t: &Tokens,
    body: impl FnOnce(&mut Ui),
) -> Option<SidebarAction> {
    conversation_sidebar_with(
        ui,
        t,
        "conversation_sidebar",
        ConversationSidebarOptions::default(),
        body,
    )
    .action
}

/// [`conversation_sidebar`] with its words and a stable id.
///
/// # Keyboard
///
/// The header buttons take Tab focus before the list, and Enter or Space
/// presses them.
///
/// # Accessibility
///
/// The sidebar is a `Role::Navigation` landmark named by the title. Its
/// header buttons are named "New conversation" and "Collapse sidebar" unless
/// [`ConversationSidebarOptions`] says otherwise.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let out = conversation_sidebar_with(ui, &t, "sidebar", ConversationSidebarOptions::new(), |ui| {
///     ui.label("rows go here");
/// });
/// assert!(out.action.is_none());
/// # });
/// ```
pub fn conversation_sidebar_with<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: ConversationSidebarOptions<'_>,
    body: impl FnOnce(&mut Ui) -> R,
) -> SidebarResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    let labels = StudioLabels::get(ui.ctx());
    let title = opts.title.unwrap_or(&labels.conversations);
    let collapse = opts.collapse.unwrap_or(&labels.collapse_sidebar);
    let new_conversation = opts.new_conversation.unwrap_or(&labels.new_conversation);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut action = None;
    let mut inner = None;
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .inner_margin(egui::Margin::same((t.spacing.s2) as i8))
        .show(ui, |ui| {
            crate::a11y::group(ui, id, Role::Navigation, title, |ui| {
                crate::theme::row(ui, |ui| {
                    ui.label(
                        RichText::new(title)
                            .small()
                            .strong()
                            .color(t.colors.subtle_foreground),
                    );
                    let end = if rtl {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(end, |ui| {
                        ui.spacing_mut().item_spacing.x = t.spacing.s1;
                        if named_icon_button(ui, t, icons::ph::CARET_DOUBLE_LEFT, collapse)
                            .clicked()
                        {
                            action = Some(SidebarAction::Collapse);
                        }
                        if named_icon_button(ui, t, icons::ph::PLUS, new_conversation).clicked() {
                            action = Some(SidebarAction::NewConversation);
                        }
                    });
                });
                // Ground the title + buttons as a header band with a hairline,
                // so the controls stop reading as floating glyphs.
                ui.add_space(t.spacing.s1);
                ui.separator();
                ui.add_space(t.spacing.s2);

                egui::ScrollArea::vertical()
                    .id_salt(id.with("threads"))
                    .auto_shrink([false, false])
                    .show_themed(ui, t, |ui| {
                        inner = Some(body(ui));
                    });
            });
        });
    SidebarResponse {
        inner: inner.expect("the sidebar body always runs"),
        action,
    }
}

/// The slim rail that stands in for a collapsed [`conversation_sidebar`]: one
/// button that asks to bring it back with [`SidebarAction::Expand`]. The
/// button reports `expanded = false`.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let action = conversation_sidebar_rail(ui, &t, "rail", ConversationSidebarOptions::new());
/// assert!(action.is_none());
/// # });
/// ```
pub fn conversation_sidebar_rail(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: ConversationSidebarOptions<'_>,
) -> Option<SidebarAction> {
    let id = ui.make_persistent_id(id_salt);
    let labels = StudioLabels::get(ui.ctx());
    let title = opts.title.unwrap_or(&labels.conversations);
    let expand = opts.expand.unwrap_or(&labels.show_conversations);
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s1_5 as i8,
            t.spacing.s2 as i8,
        ))
        .show(ui, |ui| {
            crate::a11y::group(ui, id, Role::Navigation, title, |ui| {
                ui.vertical_centered(|ui| {
                    let r = named_icon_button(ui, t, icons::ph::CARET_DOUBLE_RIGHT, expand);
                    crate::a11y::expanded(&r, false);
                    if r.clicked() {
                        action = Some(SidebarAction::Expand);
                    }
                });
            });
        });
    action
}
