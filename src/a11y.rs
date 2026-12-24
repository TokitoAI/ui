//! AccessKit semantics for painted controls and composite widgets.
//!
//! egui reports a role and a name for its own widgets. A control that
//! TokitoUI paints by hand has neither, so this module attaches them. Reach
//! for it when you build a custom control: [`describe`] and the role helpers
//! ([`button`], [`toggle`], [`radio`], [`link`], [`heading`], [`progress`],
//! [`splitter`], [`separator`]) set role and name; [`checked`], [`selected`],
//! [`expanded`], [`invalid`], [`busy`], [`disabled`], [`required`] and
//! [`read_only`] set state; [`labelled_by`], [`described_by`] and
//! [`error_message`] link nodes; [`group`] makes a named landmark or scope;
//! [`announce`] speaks a message through a live region.
//!
//! Each `Response` helper has a `set_*` twin that takes a [`Context`] and an
//! [`Id`], for a virtual control (such as a list option) that has no
//! `Response`. Every setter edits the AccessKit node for that id and does
//! nothing while AccessKit is off. Set relationships after drawing the linked
//! nodes. A hidden or sizing target is omitted until it joins the current tree.
//!
//! ```
//! # use tokito_ui::a11y;
//! # egui::__run_test_ui(|ui| {
//! // A custom-painted toggle: role Button, name "Mute", pressed state.
//! let response = ui.allocate_response(egui::vec2(32.0, 32.0), egui::Sense::click());
//! a11y::toggle(&response, "Mute", true);
//!
//! // A named landmark around a group of controls.
//! a11y::group(ui, egui::Id::unique("sidebar"), a11y::Navigation, "Projects", |ui| {
//!     ui.label("Inbox");
//! });
//!
//! // A polite live region. Returns true only when the message changes.
//! let live = egui::accesskit::Live::Polite;
//! let said = a11y::announce(ui.ctx(), egui::Id::unique("status"), live, "Saved");
//! assert!(said);
//! # });
//! ```
use egui::{
    accesskit::{Invalid, Live, Node},
    Context, Id, InnerResponse, Response, Role, Ui, UiBuilder,
};

/// Returns `text` without icon-font glyphs, so a label such as `"\u{e1f2} Save"`
/// reads as `"Save"`.
///
/// Every character in the Unicode private-use areas (U+E000 to U+F8FF and the
/// two supplementary planes) is treated as a separator and dropped, and the
/// remaining words are rejoined with single spaces. Every accessible name
/// this module sets goes through it.
///
/// ```
/// use tokito_ui::{a11y, icons::ph};
/// assert_eq!(a11y::name(&format!("{} Save  draft", ph::FLOPPY_DISK)), "Save draft");
/// ```
#[must_use]
pub fn name(text: &str) -> String {
    text.split(|c: char| {
        matches!(c,
            '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}'
        )
    })
    .flat_map(str::split_whitespace)
    .collect::<Vec<_>>()
    .join(" ")
}

/// Edits the AccessKit node that egui already made for `response`, leaving its
/// text runs, actions and selection intact. Use it for a property this module
/// has no helper for.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.button("Order");
/// tokito_ui::a11y::node(&response, |n| n.set_description("Places the order"));
/// # });
/// ```
pub fn node(response: &Response, edit: impl FnOnce(&mut Node)) {
    node_by_id(&response.ctx, response.id, edit);
}

/// Edits the AccessKit node for `id`, for a virtual control that has no
/// `Response`. Does nothing while AccessKit is off, or when the node's [`Ui`]
/// is hidden.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let id = egui::Id::unique("option-3");
/// tokito_ui::a11y::node_by_id(ctx, id, |n| n.set_description("Third option"));
/// # });
/// ```
pub fn node_by_id(ctx: &Context, id: Id, edit: impl FnOnce(&mut Node)) {
    ctx.accesskit_node_builder(id, edit);
}

/// Label a painted widget while preserving the widget's own enabled state.
pub(crate) fn labelled(role: Role, enabled: bool, text: impl AsRef<str>) -> egui::WidgetInfo {
    egui::WidgetInfo::labeled(role, enabled, name(text.as_ref()))
}

/// Gives a custom-painted widget a `role` and an accessible name.
///
/// The name is `label` passed through [`name`]. The enabled state comes from
/// `response`, so a disabled widget is reported as disabled. The info is
/// reported to AccessKit through `Response::widget_info`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(24.0, 24.0), egui::Sense::click());
/// tokito_ui::a11y::describe(&response, egui::Role::CheckBox, "Subscribe");
/// # });
/// ```
pub fn describe(response: &Response, role: Role, label: &str) {
    response.widget_info(|| labelled(role, response.enabled(), label));
}

/// Makes the node `id` take its name from the node `label`.
///
/// Clears any label the node already had, then adds `label` to its
/// "labelled by" list.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let (field, caption) = (egui::Id::unique("email"), egui::Id::unique("email-caption"));
/// tokito_ui::a11y::set_labelled_by(ctx, field, caption);
/// # });
/// ```
pub fn set_labelled_by(ctx: &Context, id: Id, label: Id) {
    if !ctx.has_accesskit_node(label) {
        return;
    }
    node_by_id(ctx, id, |n| {
        n.clear_label();
        n.push_labelled_by(label.accesskit_id());
    });
}
/// Adds the node `description` to the "described by" list of the node `id`.
/// The list is additive, so a control can have several descriptions.
pub fn set_described_by(ctx: &Context, id: Id, description: Id) {
    if !ctx.has_accesskit_node(description) {
        return;
    }
    node_by_id(ctx, id, |n| n.push_described_by(description.accesskit_id()));
}
/// Marks the node `id` invalid and points it at the node `message` that
/// explains the error.
pub fn set_error_message(ctx: &Context, id: Id, message: Id) {
    let visible = ctx.has_accesskit_node(message);
    node_by_id(ctx, id, |n| {
        n.set_invalid(Invalid::True);
        if visible {
            n.set_error_message(message.accesskit_id());
        }
    });
}
/// Like [`set_labelled_by`], for the node of `r`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let caption = ui.label("Email");
/// let mut text = String::new();
/// let field = ui.text_edit_singleline(&mut text);
/// tokito_ui::a11y::labelled_by(&field, caption.id);
/// # });
/// ```
pub fn labelled_by(r: &Response, label: Id) {
    set_labelled_by(&r.ctx, r.id, label);
}
/// Like [`set_described_by`], for the node of `r`.
pub fn described_by(r: &Response, description: Id) {
    set_described_by(&r.ctx, r.id, description);
}
/// Like [`set_error_message`], for the node of `r`.
pub fn error_message(r: &Response, message: Id) {
    set_error_message(&r.ctx, r.id, message);
}

/// Returns `builder` set so the widgets drawn in the child [`Ui`] become
/// children of the existing node `parent` in the accessibility tree.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let list = egui::Id::unique("results");
/// let builder = tokito_ui::a11y::parent(egui::UiBuilder::new(), list);
/// ui.scope_builder(builder, |ui| {
///     ui.label("Result 1");
/// });
/// # });
/// ```
pub fn parent(builder: UiBuilder, parent: Id) -> UiBuilder {
    builder.accessibility_parent(parent)
}

/// Draws `contents` inside a scope with the given AccessKit `role` and the
/// accessible name `label`, and returns what the closure returns.
///
/// The scope is not focusable, so it adds no tab stop. Pass a landmark role
/// ([`Navigation`], [`Main`], [`Region`], and so on) to mark a page area. `id`
/// salts the scope's id, so keep it stable.
///
/// ```
/// # use tokito_ui::a11y;
/// # egui::__run_test_ui(|ui| {
/// let inner = a11y::group(ui, egui::Id::unique("filters"), a11y::Search, "Filters", |ui| {
///     ui.button("Apply").clicked()
/// });
/// assert!(!inner.inner);
/// # });
/// ```
pub fn group<R>(
    ui: &mut Ui,
    id: Id,
    role: Role,
    label: &str,
    contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.scope_builder(
        UiBuilder::new().id_salt(id).accessibility_role(role),
        |ui| {
            ui.ctx()
                .accesskit_node_builder(ui.unique_id(), |n| n.set_label(name(label)));
            contents(ui)
        },
    )
}

/// Announces `message` through a live region, and returns true when this call
/// starts a new announcement.
///
/// The region is one stable node derived from `id`. It has the role
/// [`Role::Alert`] when `live` is `Live::Assertive` and [`Role::Status`]
/// otherwise, and it is atomic, so a screen reader reads the whole message.
/// The message goes through [`name`]. Call it every frame with the current
/// message: an unchanged message keeps the same node and is not read again,
/// and an empty message clears the region. The return value is true only when
/// the message or `live` differs from the previous call and the message is not
/// empty.
///
/// ```
/// # use egui::accesskit::Live;
/// # egui::__run_test_ctx(|ctx| {
/// let id = egui::Id::unique("save-status");
/// assert!(tokito_ui::a11y::announce(ctx, id, Live::Polite, "Saved"));
/// assert!(!tokito_ui::a11y::announce(ctx, id, Live::Polite, "Saved"));
/// assert!(!tokito_ui::a11y::announce(ctx, id, Live::Polite, ""));
/// # });
/// ```
pub fn announce(ctx: &Context, id: Id, live: Live, message: &str) -> bool {
    let message = name(message);
    let key = id.with("tokito_ui.live");
    let changed = ctx.data_mut(|data| {
        if data
            .get_temp::<(Live, String)>(key)
            .is_some_and(|old| old.0 == live && old.1 == message)
        {
            return false;
        }
        data.insert_temp(key, (live, message.clone()));
        !message.is_empty()
    });
    // Retain the same node on unchanged frames. Removing and re-adding a live
    // node would cause screen readers to announce the same message again.
    ctx.accesskit_node_builder(key, |n| {
        n.set_role(if live == Live::Assertive {
            Role::Alert
        } else {
            Role::Status
        });
        n.set_live(live);
        n.set_live_atomic();
        n.set_label(message);
    });
    changed
}

/// Reports the checked state of `r`: `value` true is AccessKit `Toggled::True`
/// and false is `Toggled::False`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(20.0, 20.0), egui::Sense::click());
/// tokito_ui::a11y::describe(&response, egui::Role::CheckBox, "Remember me");
/// tokito_ui::a11y::checked(&response, true);
/// # });
/// ```
pub fn checked(r: &Response, value: bool) {
    set_checked(&r.ctx, r.id, value);
}
/// Reports whether the item `r` is selected.
pub fn selected(r: &Response, value: bool) {
    set_selected(&r.ctx, r.id, value);
}
/// Reports whether the item `r` is expanded (true) or collapsed (false).
pub fn expanded(r: &Response, value: bool) {
    set_expanded(&r.ctx, r.id, value);
}
/// Marks the node `id` as holding an invalid value.
pub fn set_invalid(ctx: &Context, id: Id) {
    node_by_id(ctx, id, |n| n.set_invalid(Invalid::True));
}
/// Marks `r` as holding an invalid value.
pub fn invalid(r: &Response) {
    set_invalid(&r.ctx, r.id);
}
/// Marks the node `id` as busy, that is, still updating.
pub fn set_busy(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_busy);
}
/// Marks `r` as busy, that is, still updating.
pub fn busy(r: &Response) {
    set_busy(&r.ctx, r.id);
}
/// Marks the node `id` as disabled.
pub fn set_disabled(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_disabled);
}
/// Marks `r` as disabled. [`describe`] already reports the enabled state of
/// its `Response`; use this for a control whose `Response` stays enabled.
pub fn disabled(r: &Response) {
    set_disabled(&r.ctx, r.id);
}
/// Marks the node `id` as a required form field.
pub fn set_required(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_required);
}
/// Marks `r` as a required form field.
pub fn required(r: &Response) {
    set_required(&r.ctx, r.id);
}
/// Marks the node `id` as read-only: its value can be read but not edited.
pub fn set_read_only(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_read_only);
}
/// Marks `r` as read-only: its value can be read but not edited.
pub fn read_only(r: &Response) {
    set_read_only(&r.ctx, r.id);
}
/// AccessKit landmark roles, also accepted by [`group`].
pub use egui::Role::{
    Banner, Complementary, ContentInfo, Main, Navigation, Region, Search, Splitter,
};

/// Describes `r` as a resizable divider.
///
/// Sets the role [`Splitter`], the accessible name `label`, the
/// `orientation`, the minimum and maximum from `range`, and the current
/// `value`. Use [`separator`] for a divider that does not move.
///
/// ```
/// use egui::accesskit::Orientation;
/// # egui::__run_test_ui(|ui| {
/// let handle = ui.allocate_response(egui::vec2(4.0, 200.0), egui::Sense::drag());
/// tokito_ui::a11y::splitter(&handle, "Sidebar width", Orientation::Vertical, 200.0..=480.0, 320.0);
/// # });
/// ```
pub fn splitter(
    r: &Response,
    label: &str,
    orientation: egui::accesskit::Orientation,
    range: std::ops::RangeInclusive<f64>,
    value: f64,
) {
    describe(r, Splitter, label);
    node(r, |n| {
        n.set_orientation(orientation);
        n.set_min_numeric_value(*range.start());
        n.set_max_numeric_value(*range.end());
        n.set_numeric_value(value);
    });
}

/// Sets the AccessKit role of the node `id`.
pub fn set_role(ctx: &Context, id: Id, role: Role) {
    node_by_id(ctx, id, |n| n.set_role(role));
}
/// Sets the accessible name of the node `id` to `label` passed through [`name`].
pub fn set_name(ctx: &Context, id: Id, label: &str) {
    node_by_id(ctx, id, |n| n.set_label(name(label)));
}
/// Reports whether the node `id` is expanded (true) or collapsed (false).
pub fn set_expanded(ctx: &Context, id: Id, expanded: bool) {
    node_by_id(ctx, id, |n| n.set_expanded(expanded));
}
/// Reports that the node `id` opens a popup of the given kind, such as a menu
/// or a listbox.
pub fn set_has_popup(ctx: &Context, id: Id, popup: egui::accesskit::HasPopup) {
    node_by_id(ctx, id, |n| n.set_has_popup(popup));
}
/// Links a trigger to its rendered targets. Call after drawing the targets.
/// An open popup may still be invisible during its first sizing pass. AccessKit
/// consumers resolve each link against this pass's tree, so omit absent nodes.
pub fn set_controls(ctx: &Context, id: Id, controls: &[Id]) {
    if !ctx.has_accesskit_node(id) {
        return;
    }
    let targets = controls
        .iter()
        .copied()
        .filter(|target| ctx.has_accesskit_node(*target))
        .map(|target| target.accesskit_id())
        .collect::<Vec<_>>();
    node_by_id(ctx, id, |n| n.set_controls(targets));
}
/// Points the node `id` at the `active` child that holds the virtual focus,
/// for a widget that keeps real focus on itself while a highlight moves.
pub fn set_active_descendant(ctx: &Context, id: Id, active: Id) {
    if !ctx.has_accesskit_node(active) {
        return;
    }
    node_by_id(ctx, id, |n| n.set_active_descendant(active.accesskit_id()));
}
/// Marks the node `id` as modal when `modal` is true and clears the mark
/// otherwise. A modal node makes the rest of the page inert to assistive
/// technology.
pub fn set_modal(ctx: &Context, id: Id, modal: bool) {
    node_by_id(ctx, id, |n| {
        if modal {
            n.set_modal()
        } else {
            n.clear_modal()
        }
    });
}
/// Reports whether the node `id` is selected.
pub fn set_selected(ctx: &Context, id: Id, selected: bool) {
    node_by_id(ctx, id, |n| n.set_selected(selected));
}
/// Reports the checked state of the node `id`: true is `Toggled::True` and
/// false is `Toggled::False`.
pub fn set_checked(ctx: &Context, id: Id, checked: bool) {
    node_by_id(ctx, id, |n| n.set_toggled(checked.into()));
}

/// Describes `r` as a button named `label`, keeping its real enabled state.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(32.0, 32.0), egui::Sense::click());
/// tokito_ui::a11y::button(&response, "Close");
/// # });
/// ```
pub fn button(r: &Response, label: &str) {
    describe(r, Role::Button, label);
}

/// Describes `r` as a button named `label` that is pressed when `pressed` is
/// true. AccessKit has no separate toggle-button role, so this is a button
/// with a toggled state (see [`checked`]).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(32.0, 32.0), egui::Sense::click());
/// tokito_ui::a11y::toggle(&response, "Bold", true);
/// # });
/// ```
pub fn toggle(r: &Response, label: &str, pressed: bool) {
    button(r, label);
    checked(r, pressed);
}

/// Describes `r` as a radio button named `label` that is selected when
/// `active` is true.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(20.0, 20.0), egui::Sense::click());
/// tokito_ui::a11y::radio(&response, "Monthly", true);
/// # });
/// ```
pub fn radio(r: &Response, label: &str, active: bool) {
    describe(r, Role::RadioButton, label);
    checked(r, active);
}

/// Describes `r` as a link named `label`.
pub fn link(r: &Response, label: &str) {
    describe(r, Role::Link, label);
}

/// Describes `r` as a progress indicator named `label`.
///
/// The range is 0 to 1. A finite `fraction` is clamped to that range and
/// reported as the current value. `None`, or a value that is not finite, is
/// indeterminate progress: no value is reported and the node is marked busy.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let bar = ui.allocate_response(egui::vec2(120.0, 6.0), egui::Sense::hover());
/// tokito_ui::a11y::progress(&bar, "Upload", Some(0.4));
/// # });
/// ```
pub fn progress(r: &Response, label: &str, fraction: Option<f32>) {
    describe(r, Role::ProgressIndicator, label);
    node(r, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(1.0);
        if let Some(value) = fraction.filter(|x| x.is_finite()) {
            n.set_numeric_value(f64::from(value.clamp(0.0, 1.0)));
        } else {
            n.clear_numeric_value();
            n.set_busy();
        }
    });
}

/// Describes `r` as a heading named `label` at `level`, which is clamped to
/// 1 through 6.
pub fn heading(r: &Response, label: &str, level: usize) {
    describe(r, Role::Heading, label);
    node(r, |n| n.set_level(level.clamp(1, 6)));
}

/// Describes `r` as a fixed divider named `label` with the given `orientation`.
///
/// AccessKit uses the [`Splitter`] role for both static separators and
/// resizable splitters. This sets only the orientation, with no value and no
/// actions. Use [`splitter`] for a divider the user can drag.
pub fn separator(r: &Response, label: &str, orientation: egui::accesskit::Orientation) {
    describe(r, Role::Splitter, label);
    node(r, |n| n.set_orientation(orientation));
}

/// The WCAG 2 contrast ratio of two opaque sRGB colours, 1.0 to 21.0.
/// The order of the arguments does not matter.
#[cfg(any(feature = "studio", feature = "testing"))]
pub(crate) fn contrast_ratio(fg: egui::Color32, bg: egui::Color32) -> f64 {
    fn luminance(c: egui::Color32) -> f64 {
        let linear = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
