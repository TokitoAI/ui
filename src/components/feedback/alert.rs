//! Inline callouts for a message that stays in the page flow.
//!
//! [`alert`] draws one [`Alert`]: an optional icon, a title, a description, an
//! action button and a dismiss button, on a bordered card. Reach for it when
//! the message belongs to the content around it, such as "Offline, reconnect to
//! sync". For a transient message use a toast ([`Toaster`](crate::components::Toaster)),
//! and for a full-width bar use [`banner`](crate::components::banner).
//! [`Announce`] controls whether a screen reader speaks the message when it
//! appears; both alerts and toasts use it.

use crate::{
    a11y,
    components::{icon_button, text_button, ButtonKind},
    icons, theme, Tokens,
};
use egui::{accesskit::Live, Id, Response, RichText, Role, Ui};

/// The look and the accessibility role of an [`Alert`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlertVariant {
    /// A neutral card with a `border` stroke and `foreground` title. Reported to assistive tech as `Role::Status`.
    Default,
    /// A `destructive` stroke and text for an error. Reported as `Role::Alert`.
    Destructive,
}
/// Whether and how a screen reader speaks a message when it appears.
///
/// The default is [`Announce::Off`]: the message is still readable by
/// navigating to it, but nothing is spoken unprompted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Announce {
    /// Nothing is spoken.
    #[default]
    Off,
    /// The message is spoken when the reader is idle (`Live::Polite`).
    Polite,
    /// The message interrupts the reader at once (`Live::Assertive`).
    Assertive,
}
impl Announce {
    pub(super) fn speak(self, ctx: &egui::Context, id: Id, msg: &str) {
        if self != Self::Off {
            a11y::announce(ctx, id, self.live(), msg);
        }
    }

    fn live(self) -> Live {
        match self {
            Self::Off => Live::Off,
            Self::Polite => Live::Polite,
            Self::Assertive => Live::Assertive,
        }
    }
}
/// The content and options of one [`alert`], built with chained setters.
///
/// Only the description is required. Pass the finished value to [`alert`].
///
/// ```
/// # use tokito_ui::components::{Alert, AlertVariant};
/// let opts = Alert::new("Your changes were not saved.")
///     .title("Save failed")
///     .variant(AlertVariant::Destructive)
///     .dismissible(true);
/// # let _ = opts;
/// ```
#[must_use]
#[non_exhaustive]
pub struct Alert<'a> {
    description: &'a str,
    title: &'a str,
    variant: AlertVariant,
    icon: &'a str,
    action: &'a str,
    dismissible: bool,
    announce: Announce,
}
impl<'a> Alert<'a> {
    /// Starts an alert with this description. It has no title, icon, action or dismiss button, uses [`AlertVariant::Default`] and does not announce.
    pub fn new(description: &'a str) -> Self {
        Self {
            description,
            title: "",
            variant: AlertVariant::Default,
            icon: "",
            action: "",
            dismissible: false,
            announce: Announce::Off,
        }
    }
    /// Sets a bold heading above the description. Empty means no heading, and the description then names the alert for assistive tech.
    pub fn title(mut self, s: &'a str) -> Self {
        self.title = s;
        self
    }
    /// Sets the Phosphor glyph drawn before the text, for example [`crate::icons::ph::INFO`]. Empty means no icon.
    pub fn icon(mut self, s: &'a str) -> Self {
        self.icon = s;
        self
    }
    /// Chooses the [`AlertVariant`].
    pub fn variant(mut self, v: AlertVariant) -> Self {
        self.variant = v;
        self
    }
    /// Adds a secondary button with this label under the text. Empty means no button. Read the click from [`AlertResponse::action_clicked`].
    pub fn action(mut self, s: &'a str) -> Self {
        self.action = s;
        self
    }
    /// Shows a close button at the end of the row when `true`. Default `false`. Read the click from [`AlertResponse::dismissed`].
    pub fn dismissible(mut self, b: bool) -> Self {
        self.dismissible = b;
        self
    }
    /// Sets whether a screen reader speaks the alert. Default [`Announce::Off`].
    pub fn announce(mut self, a: Announce) -> Self {
        self.announce = a;
        self
    }
}
/// What [`alert`] reports for one frame.
#[must_use]
pub struct AlertResponse {
    /// The response of the whole alert group.
    pub response: Response,
    /// `true` on the frame the action button was clicked.
    pub action_clicked: bool,
    /// `true` on the frame the close button was clicked. The caller stops drawing the alert.
    pub dismissed: bool,
}
/// Draws an inline callout and returns what the user did with it.
///
/// `id` keeps the alert's identity stable; use a different value for each alert
/// in the same parent. The alert fills the available width. Opt into
/// announcements with [`Alert::announce`] for messages that appear after the
/// page has loaded.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let out = alert(
///     ui,
///     &t,
///     "offline",
///     Alert::new("Reconnect to sync.").title("Offline").action("Retry"),
/// );
/// if out.action_clicked {
///     // retry the request
/// }
/// # });
/// ```
///
/// # Accessibility
///
/// The alert is a named group: `Role::Alert` for [`AlertVariant::Destructive`],
/// `Role::Status` otherwise. Its name is the title, or the description when
/// there is no title; with a title the description is set as the node
/// description. [`Announce::Polite`] or [`Announce::Assertive`] marks the group
/// as an atomic live region. The close button is a named button, "Dismiss
/// alert", and the action button is named by its label.
pub fn alert(
    ui: &mut Ui,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    opts: Alert<'_>,
) -> AlertResponse {
    let id = ui.make_persistent_id(id);
    let mut action_clicked = false;
    let mut dismissed = false;
    let danger = opts.variant == AlertVariant::Destructive;
    let ink = if danger {
        t.colors.destructive
    } else {
        t.colors.foreground
    };
    let name = if opts.title.is_empty() {
        opts.description
    } else {
        opts.title
    };
    let role = if danger { Role::Alert } else { Role::Status };
    let response = a11y::group(ui, id, role, name, |ui| {
        // The named surface owns both its controls and its live semantics.
        // A second live node would announce the same update twice.
        a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
            if !opts.title.is_empty() {
                n.set_description(opts.description);
            }
            n.set_live(opts.announce.live());
            if opts.announce != Announce::Off {
                n.set_live_atomic();
            }
        });
        egui::Frame::new()
            .fill(t.colors.card)
            .stroke((
                t.sizes.stroke,
                if danger { ink } else { t.colors.surface_edge() },
            ))
            .inner_margin(t.spacing.s3)
            .corner_radius(t.radius.rounding_md())
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // The first line of text sits in the middle of a row as tall
                // as the close button, and the icon and the button centre on
                // that line's capitals.
                let first = if opts.title.is_empty() {
                    opts.description
                } else {
                    opts.title
                };
                let probe = ui.painter().layout_no_wrap(
                    first.to_owned(),
                    egui::TextStyle::Body.resolve(ui.style()),
                    ink,
                );
                let line_h = probe.size().y;
                let row_h = line_h.max(crate::focus::target(t, egui::Vec2::ZERO).y);
                let lead = (row_h - line_h) / 2.;
                let cap_y = theme::cap_center_y(&probe, egui::pos2(0., lead));
                ui.with_layout(theme::horizontal(ui.ctx(), egui::Align::Min), |ui| {
                    if !opts.icon.is_empty() {
                        let side = t.sizes.icon_md;
                        let (slot, _) =
                            ui.allocate_exact_size(egui::vec2(side, row_h), egui::Sense::hover());
                        ui.painter().text(
                            egui::pos2(slot.center().x, slot.top() + cap_y),
                            egui::Align2::CENTER_CENTER,
                            opts.icon,
                            icons::font(side),
                            ink,
                        );
                    }
                    let space = if opts.dismissible {
                        t.sizes.target_size + ui.spacing().item_spacing.x
                    } else {
                        0.
                    };
                    let width = (ui.available_width() - space).max(t.sizes.target_size);
                    let align = if theme::is_rtl(ui.ctx()) {
                        egui::Align::Max
                    } else {
                        egui::Align::Min
                    };
                    let gap = ui.spacing().item_spacing.y;
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.),
                        egui::Layout::top_down(align),
                        |ui| {
                            ui.set_width(width);
                            ui.spacing_mut().item_spacing.y = 0.;
                            ui.add_space(lead);
                            if !opts.title.is_empty() {
                                ui.add(
                                    egui::Label::new(RichText::new(opts.title).color(ink).strong())
                                        .wrap(),
                                );
                                ui.add_space(gap);
                            }
                            ui.add(
                                egui::Label::new(RichText::new(opts.description).color(
                                    if danger {
                                        ink
                                    } else {
                                        t.colors.muted_foreground
                                    },
                                ))
                                .wrap(),
                            );
                            if !opts.action.is_empty() {
                                ui.add_space(gap);
                                action_clicked = text_button(
                                    ui,
                                    t,
                                    ButtonKind::Secondary,
                                    opts.action,
                                    t.sizes.control_sm,
                                )
                                .clicked();
                            }
                            ui.add_space(lead);
                        },
                    );
                    if opts.dismissible {
                        let side = t.sizes.target_size;
                        ui.allocate_ui_with_layout(
                            egui::vec2(side, row_h),
                            egui::Layout::top_down(egui::Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.y = 0.;
                                ui.add_space((cap_y - side / 2.).max(0.));
                                let r = icon_button(ui, t, icons::ph::X, side, ink);
                                a11y::button(&r, "Dismiss alert");
                                dismissed = r.on_hover_text("Dismiss alert").clicked();
                            },
                        );
                    }
                });
            });
    })
    .response;
    AlertResponse {
        response,
        action_clicked,
        dismissed,
    }
}
