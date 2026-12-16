use crate::{
    a11y,
    components::{icon_button, text_button, ButtonKind},
    icons, theme, Tokens,
};
use egui::{accesskit::Live, Id, Response, RichText, Role, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlertVariant {
    Default,
    Destructive,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Announce {
    #[default]
    Off,
    Polite,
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
    pub fn title(mut self, s: &'a str) -> Self {
        self.title = s;
        self
    }
    pub fn icon(mut self, s: &'a str) -> Self {
        self.icon = s;
        self
    }
    pub fn variant(mut self, v: AlertVariant) -> Self {
        self.variant = v;
        self
    }
    pub fn action(mut self, s: &'a str) -> Self {
        self.action = s;
        self
    }
    pub fn dismissible(mut self, b: bool) -> Self {
        self.dismissible = b;
        self
    }
    pub fn announce(mut self, a: Announce) -> Self {
        self.announce = a;
        self
    }
}
#[must_use]
pub struct AlertResponse {
    pub response: Response,
    pub action_clicked: bool,
    pub dismissed: bool,
}
/// An inline callout. Opt into announcements for dynamically inserted messages.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t=tokito_ui::theme::tokens(ui.ctx());
/// let _=alert(ui,&t,"offline",Alert::new("Reconnect to sync.").title("Offline").action("Retry"));
/// # });
/// ```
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
            .stroke((t.sizes.stroke, if danger { ink } else { t.colors.border }))
            .inner_margin(t.spacing.s3)
            .corner_radius(t.radius.rounding_md())
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.with_layout(theme::horizontal(ui.ctx(), egui::Align::Min), |ui| {
                    if !opts.icon.is_empty() {
                        ui.label(icons::icon(opts.icon, t.sizes.icon_md, ink));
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
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.),
                        egui::Layout::top_down(align),
                        |ui| {
                            ui.set_width(width);
                            if !opts.title.is_empty() {
                                ui.add(
                                    egui::Label::new(RichText::new(opts.title).color(ink).strong())
                                        .wrap(),
                                );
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
                                action_clicked = text_button(
                                    ui,
                                    t,
                                    ButtonKind::Secondary,
                                    opts.action,
                                    t.sizes.control_sm,
                                )
                                .clicked();
                            }
                        },
                    );
                    if opts.dismissible {
                        let r = icon_button(ui, t, icons::ph::X, t.sizes.target_size, ink);
                        a11y::button(&r, "Dismiss alert");
                        dismissed = r.on_hover_text("Dismiss alert").clicked();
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
