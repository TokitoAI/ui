use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{Align, Layout, Response, RichText, Role, Stroke, Ui};
use std::hash::Hash;

/// Actions emitted by the [`conversation_sidebar`] header / chrome (not the
/// individual rows — those return their own `Response`).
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
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct ConversationSidebarOptions<'a> {
    pub title: &'a str,
    pub new_conversation: &'a str,
    pub collapse: &'a str,
    pub expand: &'a str,
}

impl Default for ConversationSidebarOptions<'_> {
    fn default() -> Self {
        Self {
            title: "Conversations",
            new_conversation: "New conversation",
            collapse: "Collapse sidebar",
            expand: "Show conversations",
        }
    }
}

impl<'a> ConversationSidebarOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }
    pub fn new_conversation(mut self, label: &'a str) -> Self {
        self.new_conversation = label;
        self
    }
    pub fn collapse(mut self, label: &'a str) -> Self {
        self.collapse = label;
        self
    }
    pub fn expand(mut self, label: &'a str) -> Self {
        self.expand = label;
        self
    }
}

/// What [`conversation_sidebar_with`] returns.
#[must_use]
pub struct SidebarResponse<R> {
    pub inner: R,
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

/// The Chat-tab conversation sidebar.
///
/// Chrome only — the caller paints the rows inside `body`, usually through a
/// [`thread_list`](crate::studio::thread_list). The expected layout is:
/// design-scoped threads, then
/// [`sidebar_divider`], then the pinned Workshop row.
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
/// The sidebar is a `Role::Navigation` landmark named by the title. Its
/// header buttons are named "New conversation" and "Collapse sidebar"; Tab
/// reaches them before the list.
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
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut action = None;
    let mut inner = None;
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .inner_margin(egui::Margin::same((t.spacing.s2) as i8))
        .show(ui, |ui| {
            crate::a11y::group(ui, id, Role::Navigation, opts.title, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(opts.title)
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
                        if named_icon_button(ui, t, icons::ph::CARET_DOUBLE_LEFT, opts.collapse)
                            .clicked()
                        {
                            action = Some(SidebarAction::Collapse);
                        }
                        if named_icon_button(ui, t, icons::ph::PLUS, opts.new_conversation)
                            .clicked()
                        {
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
                    .show(ui, |ui| {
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
pub fn conversation_sidebar_rail(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: ConversationSidebarOptions<'_>,
) -> Option<SidebarAction> {
    let id = ui.make_persistent_id(id_salt);
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s1_5 as i8,
            t.spacing.s2 as i8,
        ))
        .show(ui, |ui| {
            crate::a11y::group(ui, id, Role::Navigation, opts.title, |ui| {
                ui.vertical_centered(|ui| {
                    let r = named_icon_button(ui, t, icons::ph::CARET_DOUBLE_RIGHT, opts.expand);
                    crate::a11y::expanded(&r, false);
                    if r.clicked() {
                        action = Some(SidebarAction::Expand);
                    }
                });
            });
        });
    action
}
