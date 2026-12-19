//! A single show and hide section: a header that reveals a body.
//!
//! [`Collapsible`] is the full widget, with open state remembered by egui or
//! held by the caller, a default caret trigger or a custom one, and an animated
//! reveal. [`collapsing`] is the one-call form for the common case. Reach for it
//! for one "Advanced options" style section. For several related sections where
//! one opening can close the others, use an accordion.

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, InnerResponse, Rect, Response, Sense, TextStyle, Ui, UiBuilder};
use std::hash::Hash;

/// Controlled or uncontrolled disclosure container (WAI-ARIA Disclosure pattern).
///
/// Supports default and custom triggers, disabled state, reduced-motion-aware
/// reveal animation, RTL caret mirroring, and AccessKit `expanded`/`controls`
/// semantics.
///
/// # Keyboard
///
/// The default trigger is a Tab stop with a focus ring when enabled, and Enter
/// or Space on it toggles the section. A custom trigger passed to
/// [`show_with_trigger`](Collapsible::show_with_trigger) decides its own keys.
///
/// # Accessibility
///
/// The default trigger is a `Role::DisclosureTriangle` named by the label, and it
/// reports expanded or collapsed and points at the body it controls. The body is
/// a `Role::Region` labelled by the trigger. A disabled trigger is reported
/// disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut open = true;
/// let resp = tokito_ui::components::Collapsible::new(ui, "advanced")
///     .show_controlled(ui, &t, &mut open, "Advanced options", |ui| {
///         ui.label("Thermal margin: 15 %");
///     });
/// let _ = resp.toggled;
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Collapsible {
    id: egui::Id,
    default_open: bool,
    disabled: bool,
}

/// Result returned by [`Collapsible`] show methods.
#[must_use]
pub struct CollapsibleResponse<R> {
    /// Interactive trigger response.
    pub trigger_response: Response,
    /// Inner body response when expanded or animating closed.
    pub body_response: Option<InnerResponse<R>>,
    /// Current open state after handling clicks this frame.
    pub open: bool,
    /// `true` on the frame the open state flipped.
    pub toggled: bool,
}

impl Collapsible {
    /// Creates a collapsible with a stable `id_source`. It starts closed and enabled.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            default_open: false,
            disabled: false,
        }
    }

    /// Initial open state for uncontrolled usage (default `false`).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Disable toggling and dim the default trigger.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws a disclosure whose open state egui remembers under this collapsible's id, with the standard caret and label trigger.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        label: &str,
        add_body: impl FnOnce(&mut Ui) -> R,
    ) -> CollapsibleResponse<R> {
        let state_id = self.id.with("open");
        let mut open = ui.data(|d| d.get_temp::<bool>(state_id).unwrap_or(self.default_open));
        let resp = self.show_controlled(ui, t, &mut open, label, add_body);
        ui.data_mut(|d| d.insert_temp(state_id, open));
        resp
    }

    /// Draws a disclosure whose open state the caller owns in `open`, with the standard caret and label trigger. A click on the trigger flips `*open`.
    pub fn show_controlled<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        open: &mut bool,
        label: &str,
        add_body: impl FnOnce(&mut Ui) -> R,
    ) -> CollapsibleResponse<R> {
        let enabled = ui.is_enabled() && !self.disabled;
        let body_id = self.id.with("body");
        let (trigger_response, toggled) =
            draw_disclosure_trigger(ui, t, self.id.with("trigger"), label, open, enabled);
        // The body lines up under the label, which sits one caret past the start edge.
        let indent = t.spacing.s4_5 as i8;
        let margin = if crate::theme::is_rtl(ui.ctx()) {
            egui::Margin {
                right: indent,
                ..Default::default()
            }
        } else {
            egui::Margin {
                left: indent,
                ..Default::default()
            }
        };
        let body_response =
            draw_animated_body(ui, t, body_id, trigger_response.id, label, *open, |ui| {
                egui::Frame::new()
                    .inner_margin(margin)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.with_layout(crate::theme::vertical(ui.ctx()), add_body)
                            .inner
                    })
                    .inner
            });
        CollapsibleResponse {
            trigger_response,
            body_response,
            open: *open,
            toggled,
        }
    }

    /// Disclosure with a caller-provided trigger widget (shadcn `CollapsibleTrigger`).
    ///
    /// `add_trigger` receives `(ui, open, enabled)` and returns `(trigger_response, T)`.
    pub fn show_with_trigger<T, R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        open: Option<&mut bool>,
        add_trigger: impl FnOnce(&mut Ui, bool, bool) -> (Response, T),
        add_body: impl FnOnce(&mut Ui) -> R,
    ) -> (CollapsibleResponse<R>, T) {
        let state_id = self.id.with("open");
        let mut local_open = match open.as_deref() {
            Some(v) => *v,
            None => ui.data(|d| d.get_temp::<bool>(state_id).unwrap_or(self.default_open)),
        };
        let enabled = ui.is_enabled() && !self.disabled;
        let body_id = self.id.with("body");
        let (trigger_response, trigger_value) = ui
            .scope_builder(UiBuilder::new().id_salt(self.id.with("trigger")), |ui| {
                if !enabled {
                    ui.disable();
                }
                add_trigger(ui, local_open, enabled)
            })
            .inner;
        let mut toggled = false;
        if enabled && trigger_response.clicked() {
            local_open = !local_open;
            toggled = true;
        }
        crate::a11y::expanded(&trigger_response, local_open);
        if !enabled {
            crate::a11y::disabled(&trigger_response);
        }
        if let Some(ext) = open {
            *ext = local_open;
        } else {
            ui.data_mut(|d| d.insert_temp(state_id, local_open));
        }
        let body_response = draw_animated_body(
            ui,
            t,
            body_id,
            trigger_response.id,
            "Collapsible content",
            local_open,
            add_body,
        );
        (
            CollapsibleResponse {
                trigger_response,
                body_response,
                open: local_open,
                toggled,
            },
            trigger_value,
        )
    }
}

fn draw_disclosure_trigger(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    label: &str,
    open: &mut bool,
    enabled: bool,
) -> (Response, bool) {
    let font = TextStyle::Button.resolve(ui.style());
    let ink_probe =
        ui.painter()
            .layout_no_wrap(label.to_owned(), font.clone(), t.colors.foreground);
    let min_h = (ink_probe.size().y + t.spacing.s2).max(t.sizes.control_compact);
    let size = crate::focus::target(t, vec2(ui.available_width(), min_h));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, sense);
    let mut toggled = false;
    if enabled && response.clicked() {
        *open = !*open;
        toggled = true;
    }
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::DisclosureTriangle, label);
    crate::a11y::expanded(&response, *open);
    if !enabled {
        crate::a11y::disabled(&response);
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    if hv > 0.0 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_xs(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let ink = if !enabled {
        t.colors.disabled_foreground
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };
    let caret = if *open {
        icons::ph::CARET_DOWN
    } else {
        crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT)
    };
    let rtl = crate::theme::is_rtl(ui.ctx());
    if rtl {
        ui.painter().text(
            pos2(rect.right() - t.spacing.half, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            caret,
            icons::font(t.typography.label),
            ink,
        );
        ui.painter().text(
            pos2(rect.right() - t.spacing.s4_5, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            label,
            font,
            ink,
        );
    } else {
        ui.painter().text(
            pos2(rect.left() + t.spacing.half, rect.center().y),
            egui::Align2::LEFT_CENTER,
            caret,
            icons::font(t.typography.label),
            ink,
        );
        ui.painter().text(
            pos2(rect.left() + t.spacing.s4_5, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            ink,
        );
    }
    (response, toggled)
}

pub(super) fn draw_animated_body<R>(
    ui: &mut Ui,
    t: &Tokens,
    body_id: egui::Id,
    trigger_id: egui::Id,
    label: &str,
    open: bool,
    add_body: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let anim = crate::motion::animate(ui.ctx(), body_id.with("anim"), open, t.motion.base);
    if anim <= 0.0 {
        return None;
    }
    let link_region = |ui: &Ui| {
        crate::a11y::set_controls(ui.ctx(), trigger_id, &[ui.unique_id()]);
        crate::a11y::set_labelled_by(ui.ctx(), ui.unique_id(), trigger_id);
    };
    let height_key = body_id.with("measured_h");
    ui.add_space(t.spacing.s2 * anim);
    let resp = if anim >= 1.0 {
        let inner = crate::a11y::group(ui, body_id, egui::Role::Region, label, |ui| {
            link_region(ui);
            add_body(ui)
        });
        ui.data_mut(|d| d.insert_temp(height_key, inner.response.rect.height()));
        inner
    } else {
        let measured = ui.data(|d| d.get_temp::<f32>(height_key).unwrap_or(0.0));
        let clipped_h = (measured * anim).max(0.0);
        let top = ui.cursor().top();
        let avail_w = ui.available_width();
        let clip_rect =
            Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(avail_w, clipped_h));
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(body_id)
                .max_rect(Rect::from_min_size(
                    pos2(ui.cursor().left(), top),
                    vec2(avail_w, measured.max(clipped_h).max(1.0)),
                ))
                .accessibility_role(egui::Role::Region),
        );
        link_region(&child);
        child.set_clip_rect(clip_rect.intersect(ui.clip_rect()));
        let inner = add_body(&mut child);
        let full_h = child.min_rect().height();
        ui.data_mut(|d| d.insert_temp(height_key, full_h));
        let (_, alloc) = ui.allocate_exact_size(vec2(avail_w, full_h * anim), Sense::hover());
        InnerResponse::new(inner, alloc)
    };
    Some(resp)
}

/// A collapsible section: a clickable header (caret + `label`) that shows or
/// hides `add_body`.
///
/// Open state persists in egui memory under `id_source`, which must be stable
/// and unique within the parent `Ui`. Use it for "Advanced options" disclosure.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::collapsing(ui, &t, "details", "Show details", |ui| {
///     ui.label("Hidden details");
/// });
/// # });
/// ```
pub fn collapsing(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    add_body: impl FnOnce(&mut Ui),
) {
    let _ = Collapsible::new(ui, id_source).show(ui, t, label, add_body);
}
