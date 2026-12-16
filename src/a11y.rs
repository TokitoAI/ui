//! AccessKit semantics for painted controls and composite widgets.
use egui::{
    accesskit::{Invalid, Live, Node},
    Context, Id, InnerResponse, Response, Role, Ui, UiBuilder,
};

/// Remove icon-font glyphs without losing surrounding human-readable text.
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

/// Decorate the original node. Text runs, actions and selection stay intact.
pub fn node(response: &Response, edit: impl FnOnce(&mut Node)) {
    node_by_id(&response.ctx, response.id, edit);
}

/// Decorate an existing virtual control with no Response.
pub fn node_by_id(ctx: &Context, id: Id, edit: impl FnOnce(&mut Node)) {
    ctx.accesskit_node_builder(id, edit);
}

/// Label a painted widget while preserving the widget's own enabled state.
pub(crate) fn labelled(role: Role, enabled: bool, text: impl AsRef<str>) -> egui::WidgetInfo {
    egui::WidgetInfo::labeled(role, enabled, name(text.as_ref()))
}

/// Set the semantics of a custom-painted widget.
pub fn describe(response: &Response, role: Role, label: &str) {
    response.widget_info(|| labelled(role, response.enabled(), label));
}

/// Relationships are additive so controls can have several descriptions.
pub fn set_labelled_by(ctx: &Context, id: Id, label: Id) {
    node_by_id(ctx, id, |n| {
        n.clear_label();
        n.push_labelled_by(label.accesskit_id());
    });
}
pub fn set_described_by(ctx: &Context, id: Id, description: Id) {
    node_by_id(ctx, id, |n| n.push_described_by(description.accesskit_id()));
}
pub fn set_error_message(ctx: &Context, id: Id, message: Id) {
    node_by_id(ctx, id, |n| {
        n.set_invalid(Invalid::True);
        n.set_error_message(message.accesskit_id());
    });
}
pub fn labelled_by(r: &Response, label: Id) {
    set_labelled_by(&r.ctx, r.id, label);
}
pub fn described_by(r: &Response, description: Id) {
    set_described_by(&r.ctx, r.id, description);
}
pub fn error_message(r: &Response, message: Id) {
    set_error_message(&r.ctx, r.id, message);
}

/// Configure a child UI to parent its widgets under an existing semantic node.
pub fn parent(builder: UiBuilder, parent: Id) -> UiBuilder {
    builder.accessibility_parent(parent)
}

/// A named semantic scope without an extra tab stop.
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

/// Announce a changed message from a stable atomic live region. Call each frame,
/// including with an empty message to clear the region. Returns true on a new message.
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

/// Response helpers forward to the same setters used by virtual controls.
pub fn checked(r: &Response, value: bool) {
    set_checked(&r.ctx, r.id, value);
}
pub fn selected(r: &Response, value: bool) {
    set_selected(&r.ctx, r.id, value);
}
pub fn expanded(r: &Response, value: bool) {
    set_expanded(&r.ctx, r.id, value);
}
pub fn set_invalid(ctx: &Context, id: Id) {
    node_by_id(ctx, id, |n| n.set_invalid(Invalid::True));
}
pub fn invalid(r: &Response) {
    set_invalid(&r.ctx, r.id);
}
pub fn set_busy(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_busy);
}
pub fn busy(r: &Response) {
    set_busy(&r.ctx, r.id);
}
pub fn set_disabled(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_disabled);
}
pub fn disabled(r: &Response) {
    set_disabled(&r.ctx, r.id);
}
pub fn set_required(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_required);
}
pub fn required(r: &Response) {
    set_required(&r.ctx, r.id);
}
pub fn set_read_only(ctx: &Context, id: Id) {
    node_by_id(ctx, id, Node::set_read_only);
}
pub fn read_only(r: &Response) {
    set_read_only(&r.ctx, r.id);
}
/// AccessKit landmark roles, also accepted by [`group`].
pub use egui::Role::{
    Banner, Complementary, ContentInfo, Main, Navigation, Region, Search, Splitter,
};

/// Mark a resizable divider with its orientation and current position.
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

/// Raw-id setters also support virtual options that do not have a Response.
pub fn set_role(ctx: &Context, id: Id, role: Role) {
    node_by_id(ctx, id, |n| n.set_role(role));
}
pub fn set_name(ctx: &Context, id: Id, label: &str) {
    node_by_id(ctx, id, |n| n.set_label(name(label)));
}
pub fn set_expanded(ctx: &Context, id: Id, expanded: bool) {
    node_by_id(ctx, id, |n| n.set_expanded(expanded));
}
pub fn set_has_popup(ctx: &Context, id: Id, popup: egui::accesskit::HasPopup) {
    node_by_id(ctx, id, |n| n.set_has_popup(popup));
}
pub fn set_controls(ctx: &Context, id: Id, controls: &[Id]) {
    node_by_id(ctx, id, |n| {
        n.set_controls(
            controls
                .iter()
                .map(|id| id.accesskit_id())
                .collect::<Vec<_>>(),
        )
    });
}
pub fn set_active_descendant(ctx: &Context, id: Id, active: Id) {
    node_by_id(ctx, id, |n| n.set_active_descendant(active.accesskit_id()));
}
pub fn set_modal(ctx: &Context, id: Id, modal: bool) {
    node_by_id(ctx, id, |n| {
        if modal {
            n.set_modal()
        } else {
            n.clear_modal()
        }
    });
}
pub fn set_selected(ctx: &Context, id: Id, selected: bool) {
    node_by_id(ctx, id, |n| n.set_selected(selected));
}
pub fn set_checked(ctx: &Context, id: Id, checked: bool) {
    node_by_id(ctx, id, |n| n.set_toggled(checked.into()));
}

/// Name a button, preserving its actual enabled state.
pub fn button(r: &Response, label: &str) {
    describe(r, Role::Button, label);
}

/// A toggle button is a button with a pressed state in AccessKit.
pub fn toggle(r: &Response, label: &str, pressed: bool) {
    button(r, label);
    checked(r, pressed);
}

pub fn radio(r: &Response, label: &str, active: bool) {
    describe(r, Role::RadioButton, label);
    checked(r, active);
}

pub fn link(r: &Response, label: &str) {
    describe(r, Role::Link, label);
}

/// A finite fraction sets the current value. Omit it for indeterminate progress.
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

pub fn heading(r: &Response, label: &str, level: usize) {
    describe(r, Role::Heading, label);
    node(r, |n| n.set_level(level.clamp(1, 6)));
}

/// A named static divider. AccessKit represents both static separators and
/// resizable splitters as Splitter. Only the latter expose a value and actions.
pub fn separator(r: &Response, label: &str, orientation: egui::accesskit::Orientation) {
    describe(r, Role::Splitter, label);
    node(r, |n| n.set_orientation(orientation));
}
