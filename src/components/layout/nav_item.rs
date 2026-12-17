//! Rows for vertical navigation.
//!
//! [`NavItem`] is the configurable row, with an icon, badge, status dot, size and
//! selection style. [`nav_item`], [`nav_item_icon`] and [`nav_item_icon_dot`] are
//! short forms. Reach for them for the list of destinations in a settings dialog,
//! a wizard or a side panel. For a full sidebar with groups and a collapsing rail
//! use a [`Sidebar`](crate::components::Sidebar).

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Response, Sense, Stroke, TextStyle, Ui};

/// Selection highlight style for a [`NavItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavItemVariant {
    /// Quiet neutral selection (`colors.row_selected`, default for settings sidebars).
    #[default]
    Quiet,
    /// Soft brand-tinted pill (`colors.primary_soft` + `colors.primary` ink).
    Accent,
}

/// Row height preset for a [`NavItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavItemSize {
    /// Compact (`sizes.control_sm`).
    Sm,
    /// Standard (`sizes.control_md`).
    #[default]
    Default,
    /// Spacious (`sizes.control_lg`).
    Lg,
}

impl NavItemSize {
    fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Sm => t.sizes.control_sm,
            Self::Default => t.sizes.control_md,
            Self::Lg => t.sizes.control_lg,
        }
    }
}

/// Configurable vertical navigation item with icon, badge, attention dot,
/// disabled state, `AriaCurrent::Page` semantics, and RTL mirroring.
///
/// # Keyboard
///
/// An enabled row is a Tab stop with a focus ring, and Enter or Space counts as a
/// click on the returned response.
///
/// # Accessibility
///
/// The row is a `Role::Link` named by its label, reporting whether it is selected.
/// The selected row also carries `aria-current="page"`. The badge text and the
/// dot's accessible hint, when given, are joined with a comma into the node's
/// description. A disabled row is reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::NavItem::new("Billing")
///     .icon(tokito_ui::icons::ph::CREDIT_CARD)
///     .badge("Pro")
///     .selected(true)
///     .show(ui, &t);
/// let _ = resp.clicked();
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct NavItem<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    selected: bool,
    disabled: bool,
    variant: NavItemVariant,
    size: NavItemSize,
    badge: Option<&'a str>,
    dot: Option<Color32>,
    dot_label: Option<&'a str>,
}

impl<'a> NavItem<'a> {
    /// Creates a navigation row with `label`. It has no icon, badge or dot, is not selected or disabled, and uses [`NavItemVariant::Quiet`] and [`NavItemSize::Default`].
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            selected: false,
            disabled: false,
            variant: NavItemVariant::default(),
            size: NavItemSize::default(),
            badge: None,
            dot: None,
            dot_label: None,
        }
    }

    /// Add a leading Phosphor glyph.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Mark this item as the current/active destination (`AriaCurrent::Page`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Disable interaction and dim the item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Choose `Quiet` or `Accent` active styling.
    pub fn variant(mut self, variant: NavItemVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose `Sm`, `Default`, or `Lg` row density.
    pub fn size(mut self, size: NavItemSize) -> Self {
        self.size = size;
        self
    }

    /// Add a trailing badge pill (for example `"12"` or `"Beta"`).
    pub fn badge(mut self, text: &'a str) -> Self {
        self.badge = Some(text);
        self
    }

    /// Adds a trailing status dot in `color`. `accessible_hint`, for example `"Payment issue"`, is added to the row's accessible description so the dot is not colour-only.
    pub fn dot(mut self, color: Color32, accessible_hint: Option<&'a str>) -> Self {
        self.dot = Some(color);
        self.dot_label = accessible_hint;
        self
    }

    /// Draws the row, which fills the available width, and returns its response. Check `clicked()` on it.
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        nav_item_render(
            ui,
            t,
            self.icon,
            self.label,
            self.selected,
            !self.disabled && ui.is_enabled(),
            self.variant,
            self.size.height(t),
            self.badge,
            self.dot,
            self.dot_label,
        )
    }
}

/// A vertical-navigation row — a full-width clickable item.
///
/// For sidebars: a settings dialog's section list, a wizard's steps. Selection
/// is *quiet*: a `row_selected` fill and a `foreground` label at medium weight.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::nav_item(ui, &t, "General", true);
/// let _ = resp.clicked();
/// # });
/// ```
pub fn nav_item(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> Response {
    nav_item_render(
        ui,
        t,
        None,
        label,
        selected,
        ui.is_enabled(),
        NavItemVariant::Quiet,
        t.sizes.control_sm,
        None,
        None,
        None,
    )
}

/// A [`nav_item`] with a leading Phosphor glyph (`glyph`, an [`icons::ph`] constant).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::nav_item_icon(
///     ui,
///     &t,
///     tokito_ui::icons::ph::GEAR_SIX,
///     "Settings",
///     false,
/// );
/// let _ = resp.clicked();
/// # });
/// ```
pub fn nav_item_icon(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
) -> Response {
    nav_item_render(
        ui,
        t,
        Some(glyph),
        label,
        selected,
        ui.is_enabled(),
        NavItemVariant::Quiet,
        t.sizes.control_sm,
        None,
        None,
        None,
    )
}

/// A [`nav_item_icon`] with a status dot at its trailing edge in `dot`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::nav_item_icon_dot(
///     ui,
///     &t,
///     tokito_ui::icons::ph::CREDIT_CARD,
///     "Plan & billing",
///     false,
///     Some(t.colors.destructive),
/// );
/// let _ = resp.clicked();
/// # });
/// ```
pub fn nav_item_icon_dot(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    nav_item_render(
        ui,
        t,
        Some(glyph),
        label,
        selected,
        ui.is_enabled(),
        NavItemVariant::Quiet,
        t.sizes.control_sm,
        None,
        dot,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn nav_item_render(
    ui: &mut Ui,
    t: &Tokens,
    glyph: Option<&str>,
    label: &str,
    selected: bool,
    enabled: bool,
    variant: NavItemVariant,
    min_height: f32,
    badge: Option<&str>,
    dot: Option<Color32>,
    dot_label: Option<&str>,
) -> Response {
    let body_size = TextStyle::Body.resolve(ui.style()).size;
    let text_size = t
        .typography
        .label
        .max(body_size * (t.typography.label / t.typography.body));
    let w_probe = crate::theme::weighted_galley(
        ui,
        label,
        text_size,
        if selected {
            t.typography.weight_medium
        } else {
            t.typography.weight_regular
        },
        t.colors.foreground,
    );
    let row_h = (w_probe.size().y + t.spacing.s2).max(min_height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), row_h)),
        sense,
    );
    crate::focus::ring(ui, &response);

    let clean_name = crate::a11y::name(label);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Link, enabled, selected, clean_name.clone())
    });
    if selected {
        crate::a11y::node(&response, |n| {
            n.set_aria_current(egui::accesskit::AriaCurrent::Page);
        });
    }
    let mut desc_parts = Vec::new();
    if let Some(b) = badge {
        desc_parts.push(b);
    }
    if let Some(dl) = dot_label {
        desc_parts.push(dl);
    }
    if !desc_parts.is_empty() {
        let joined = desc_parts.join(", ");
        crate::a11y::node(&response, |n| n.set_description(joined));
    }
    if !enabled {
        crate::a11y::disabled(&response);
    }

    let pressed = enabled && response.is_pointer_button_down_on();
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    let bg = if !enabled {
        if selected {
            t.colors.row_selected.gamma_multiply(t.opacity.disabled)
        } else {
            Color32::TRANSPARENT
        }
    } else if selected {
        match variant {
            NavItemVariant::Quiet => t.colors.row_selected,
            NavItemVariant::Accent => t.colors.primary_soft,
        }
    } else if pressed {
        t.colors.row_selected
    } else {
        t.colors.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    if selected && enabled && variant == NavItemVariant::Accent {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.primary),
            egui::StrokeKind::Outside,
        );
    }

    let (weight, ink) = if !enabled {
        (t.typography.weight_regular, t.colors.disabled_foreground)
    } else if selected {
        let active_ink = match variant {
            NavItemVariant::Quiet => t.colors.foreground,
            NavItemVariant::Accent => t.colors.primary,
        };
        (t.typography.weight_medium, active_ink)
    } else {
        (
            t.typography.weight_regular,
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv),
        )
    };
    let icon_ink = if !enabled {
        t.colors.disabled_foreground
    } else if selected {
        match variant {
            NavItemVariant::Quiet => t.colors.subtle_foreground,
            NavItemVariant::Accent => t.colors.primary,
        }
    } else {
        t.colors.muted_foreground
    };

    let badge_galley = badge.map(|b| {
        ui.painter().layout_no_wrap(
            b.to_owned(),
            TextStyle::Small.resolve(ui.style()),
            if enabled {
                t.colors.subtle_foreground
            } else {
                t.colors.disabled_foreground
            },
        )
    });
    let dot_r = t.spacing.s1 - t.sizes.stroke;
    let trailing_w = badge_galley
        .as_ref()
        .map_or(0.0, |g| g.size().x + t.spacing.s3)
        + if dot.is_some() {
            dot_r * 2.0 + t.spacing.s2
        } else {
            0.0
        };
    let icon_space = if glyph.is_some() {
        t.typography.lead + t.spacing.s2 + t.sizes.stroke
    } else {
        0.0
    };
    let max_label_w =
        (rect.width() - t.spacing.s2 * 2.0 - icon_space - trailing_w).max(t.spacing.s5);
    let g = crate::theme::elided_weighted_galley(ui, label, text_size, weight, ink, max_label_w);

    let rtl = crate::theme::is_rtl(ui.ctx());
    let cy = rect.center().y;
    if rtl {
        let mut x = rect.right() - t.spacing.s2;
        if let Some(glyph) = glyph {
            ui.painter().text(
                pos2(x - t.typography.lead * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(t.typography.lead),
                icon_ink,
            );
            x -= icon_space;
        }
        ui.painter()
            .galley(pos2(x - g.size().x, cy - g.size().y * 0.5), g, ink);
        let mut end_x = rect.left() + t.spacing.s2;
        if let Some(dot_color) = dot {
            ui.painter()
                .circle_filled(pos2(end_x + dot_r, cy), dot_r, dot_color);
            end_x += dot_r * 2.0 + t.spacing.s2;
        }
        if let Some(bg_g) = badge_galley {
            let badge_rect = egui::Rect::from_min_size(
                pos2(end_x, cy - bg_g.size().y * 0.5 - t.spacing.half),
                vec2(bg_g.size().x + t.spacing.s2, bg_g.size().y + t.spacing.s1),
            );
            ui.painter()
                .rect_filled(badge_rect, t.radius.rounding_xs(), t.colors.muted);
            ui.painter().galley(
                pos2(end_x + t.spacing.s1, cy - bg_g.size().y * 0.5),
                bg_g,
                if enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
    } else {
        let mut x = rect.left() + t.spacing.s2;
        if let Some(glyph) = glyph {
            ui.painter().text(
                pos2(x + t.typography.lead * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(t.typography.lead),
                icon_ink,
            );
            x += icon_space;
        }
        ui.painter().galley(pos2(x, cy - g.size().y * 0.5), g, ink);
        let mut end_x = rect.right() - t.spacing.s2;
        if let Some(dot_color) = dot {
            ui.painter()
                .circle_filled(pos2(end_x - dot_r, cy), dot_r, dot_color);
            end_x -= dot_r * 2.0 + t.spacing.s2;
        }
        if let Some(bg_g) = badge_galley {
            let badge_w = bg_g.size().x + t.spacing.s2;
            let badge_rect = egui::Rect::from_min_size(
                pos2(end_x - badge_w, cy - bg_g.size().y * 0.5 - t.spacing.half),
                vec2(badge_w, bg_g.size().y + t.spacing.s1),
            );
            ui.painter()
                .rect_filled(badge_rect, t.radius.rounding_xs(), t.colors.muted);
            ui.painter().galley(
                pos2(end_x - badge_w + t.spacing.s1, cy - bg_g.size().y * 0.5),
                bg_g,
                if enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
    }

    if enabled && response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
