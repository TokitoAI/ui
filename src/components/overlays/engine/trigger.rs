//! The accessibility wiring a trigger widget needs.
use egui::accesskit::HasPopup;
use egui::{Id, Response};

/// Mark `trigger` as opening the overlay `popup` of kind `kind`, report
/// whether it is open now, and point it at the surface it controls.
pub(crate) fn wire_trigger(trigger: &Response, popup: Id, kind: HasPopup, open: bool) {
    let ctx = &trigger.ctx;
    crate::a11y::set_has_popup(ctx, trigger.id, kind);
    crate::a11y::set_expanded(ctx, trigger.id, open);
    if open {
        crate::a11y::set_controls(ctx, trigger.id, &[popup]);
    }
}
