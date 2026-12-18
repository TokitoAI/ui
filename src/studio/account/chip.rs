//! The signed-in trigger in a header: an avatar, a name and the active org.
//!
//! Reach for [`account_chip`] when the person is signed in and you want the
//! button that opens [`account_menu`](super::account_menu). [`account_slot`](super::account_slot)
//! wraps both, so most headers call that instead. [`chip_layout`] is the pure
//! rule for what fits, kept public so a header can budget the chip's width.
use super::*;
use crate::components::actions::avatar::*;
use crate::theme::{text_format, weighted_galley};
use crate::Tokens;
use egui::{pos2, vec2, Color32, Rect, Response, Sense, Ui};

/// What an [`account_chip`] shows at a given width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipLayout {
    /// Whether the person's name is drawn beside the avatar.
    pub show_name: bool,
    /// Whether the "· org" text is drawn. Never true while `show_name` is false.
    pub show_org: bool,
    /// Width given to the name, in points (elided with "…" when narrower than
    /// the text). Zero when the name is hidden.
    pub name_w: f32,
    /// Total chip width, in points.
    pub width: f32,
}

/// Pick what fits in `max_w`: the whole chip, then the name shortened, then
/// the name without "· org", then the avatar alone. Pure, so it is testable.
///
/// `max_w` is capped at `studio.chip_max_width`. `avatar` is the avatar's
/// diameter, `name_w` and `org_w` the natural text widths, all in points.
///
/// ```
/// # use tokito_ui::{studio::chip_layout, Tokens};
/// let t = Tokens::dark();
/// let wide = chip_layout(&t, 10_000.0, 22.0, 80.0, 60.0);
/// assert!(wide.show_name && wide.show_org);
///
/// let avatar_only = chip_layout(&t, 0.0, 22.0, 80.0, 60.0);
/// assert!(!avatar_only.show_name && !avatar_only.show_org);
/// ```
pub fn chip_layout(t: &Tokens, max_w: f32, avatar: f32, name_w: f32, org_w: f32) -> ChipLayout {
    let base = t.studio.chip_padding_left + t.studio.chip_padding_right + avatar;
    let max_w = max_w.min(t.studio.chip_max_width);
    let with_name = base + t.studio.chip_gap;
    if with_name + name_w + t.studio.chip_org_gap + org_w <= max_w {
        return ChipLayout {
            show_name: true,
            show_org: true,
            name_w,
            width: with_name + name_w + t.studio.chip_org_gap + org_w,
        };
    }
    let name_with_org = max_w - with_name - t.studio.chip_org_gap - org_w;
    if name_with_org >= t.studio.chip_min_name_width {
        return ChipLayout {
            show_name: true,
            show_org: true,
            name_w: name_with_org,
            width: max_w,
        };
    }
    let name_only = max_w - with_name;
    if name_only >= t.studio.chip_min_name_width {
        let w = name_only.min(name_w);
        return ChipLayout {
            show_name: true,
            show_org: false,
            name_w: w,
            width: with_name + w,
        };
    }
    ChipLayout {
        show_name: false,
        show_org: false,
        name_w: 0.0,
        width: t.studio.chip_padding_left * 2.0 + avatar,
    }
}

/// The org beside the name, with its separator dot on the side that faces the
/// name: before the org in left-to-right text, after it in right-to-left text,
/// where the name sits to its right.
pub(super) fn org_text(rtl: bool, org: &str) -> String {
    if rtl {
        format!("{org} ·")
    } else {
        format!("· {org}")
    }
}

/// One line of `text` no wider than `max_w`, ending in "…" when cut.
pub(crate) fn elided_galley(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// [`elided_galley`] with a text weight.
pub(super) fn elided_weighted(
    ui: &Ui,
    text: &str,
    size: f32,
    w: f32,
    color: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::single_section(text.to_owned(), text_format(size, color, w));
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// The signed-in trigger: avatar, the person's name, and "· " plus the active
/// org name, at most `studio.chip_max_width` wide. As room shrinks it first cuts the
/// name with "…", then drops the org, then the name, down to the avatar alone
/// (see [`chip_layout`]).
///
/// Pair it with [`account_menu`](super::account_menu), which opens under the
/// chip it is given.
///
/// ```
/// # use tokito_ui::{studio::{account_chip, account_menu, AccountInfo, AccountOrg}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let orgs = [AccountOrg::new("personal", "Personal", true)];
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
/// let chip = account_chip(ui, &t, &info);
/// let _choice = account_menu(&chip, &t, "account_menu", &info);
/// # });
/// ```
///
/// # Keyboard
///
/// The chip senses clicks, so it takes Tab focus, draws the shared focus
/// ring, and a focused chip is activated like any egui click target
/// (Enter or Space).
///
/// # Accessibility
///
/// Reported as an [`egui::Role::Button`] named by [`AccountInfo::label`]. It
/// is a plain button on its own; [`account_menu`](super::account_menu) adds
/// the "has menu" and expanded states to it.
pub fn account_chip(ui: &mut Ui, t: &Tokens, info: &AccountInfo<'_>) -> Response {
    account_chip_open(ui, t, info, f32::INFINITY, false)
}

/// [`account_chip`] no wider than `max_w` points, however much room is left.
///
/// ```
/// # use tokito_ui::{studio::{account_chip_limited, AccountInfo}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// account_chip_limited(ui, &t, &info, 120.0);
/// # });
/// ```
pub fn account_chip_limited(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
) -> Response {
    account_chip_open(ui, t, info, max_w, false)
}

/// [`account_chip_limited`] that keeps its hover fill while `open` (its menu
/// is showing). The chip is a ghost button: no border, a `row_hover` fill on
/// hover and while open.
///
/// ```
/// # use tokito_ui::{studio::{account_chip_open, AccountInfo}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// let menu_is_showing = true;
/// account_chip_open(ui, &t, &info, f32::INFINITY, menu_is_showing);
/// # });
/// ```
pub fn account_chip_open(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
    open: bool,
) -> Response {
    account_chip_attention(ui, t, info, max_w, open, false)
}

/// [`account_chip_open`] with a 7 pt `destructive` dot on the avatar's top right,
/// ringed 2 pt in the `popover` colour, while `attention` (a failed payment). The dot
/// only points at the account; the plan row says what is wrong.
///
/// ```
/// # use tokito_ui::{studio::{account_chip_attention, AccountInfo}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// let payment_failed = true;
/// account_chip_attention(ui, &t, &info, f32::INFINITY, false, payment_failed);
/// # });
/// ```
pub fn account_chip_attention(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
    open: bool,
    attention: bool,
) -> Response {
    let label = info.label();
    let org = info
        .active_org()
        .map(|o| org_text(crate::theme::is_rtl(ui.ctx()), o.name));
    let name_g = weighted_galley(
        ui,
        &label,
        t.typography.label,
        t.typography.weight_medium,
        t.colors.foreground,
    );
    let org_g = org.map(|s| {
        weighted_galley(
            ui,
            &s,
            t.typography.compact,
            t.typography.weight_regular,
            t.colors.subtle_foreground,
        )
    });
    let layout = chip_layout(
        t,
        ui.available_width().min(max_w),
        t.studio.chip_avatar_size,
        name_g.size().x,
        org_g.as_ref().map_or(0.0, |g| g.size().x),
    );
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(layout.width, t.studio.chip_height)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, ui.is_enabled(), &label));
    let hv = crate::motion::hover(ui, response.id, response.hovered() || open);
    if hv > 0.001 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_sm(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let rtl = crate::theme::is_rtl(ui.ctx());
    let av_run = crate::theme::Run::new(rtl, rect, t.studio.chip_padding_left);
    let av_rect = Rect::from_center_size(
        pos2(av_run.centre(t.studio.chip_avatar_size), rect.center().y),
        vec2(t.studio.chip_avatar_size, t.studio.chip_avatar_size),
    );
    paint_avatar(
        ui,
        t,
        av_rect,
        info.seed(),
        info.initials_source(),
        info.picture,
    );
    if attention {
        let c = pos2(
            if rtl {
                av_rect.left() + t.studio.chip_dot_inset
            } else {
                av_rect.right() - t.studio.chip_dot_inset
            },
            av_rect.top() + t.studio.chip_dot_inset,
        );
        ui.painter().circle_filled(
            c,
            t.studio.chip_dot_radius + t.spacing.half,
            t.colors.popover,
        );
        ui.painter()
            .circle_filled(c, t.studio.chip_dot_radius, t.colors.destructive);
    }
    // The text runs from the avatar toward the chip's end edge.
    let mut run = crate::theme::Run::at(
        rtl,
        if rtl {
            av_rect.left() - t.studio.chip_gap
        } else {
            av_rect.right() + t.studio.chip_gap
        },
    );
    if layout.show_name {
        let g = elided_weighted(
            ui,
            &label,
            t.typography.label,
            t.typography.weight_medium,
            t.colors.foreground,
            layout.name_w,
        );
        let w = g.size().x;
        ui.painter().galley(
            pos2(run.left(w), rect.center().y - g.size().y / 2.0),
            g,
            t.colors.foreground,
        );
        run.advance(w);
    }
    if layout.show_org {
        if let Some(g) = org_g {
            run.advance(t.studio.chip_org_gap);
            ui.painter().galley(
                pos2(run.left(g.size().x), rect.center().y - g.size().y / 2.0),
                g,
                t.colors.subtle_foreground,
            );
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
