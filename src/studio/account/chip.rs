use super::*;
use crate::components::actions::avatar::*;
use crate::theme::{text_format, weighted_galley, W_MEDIUM, W_REGULAR};
use crate::Tokens;
use egui::{pos2, vec2, Color32, Rect, Response, Sense, Ui};

const CHIP_H: f32 = crate::studio::tokens::metrics::CHIP_H;

pub(super) const CHIP_AV: f32 = crate::studio::tokens::metrics::CHIP_AV;

/// The widest an [`account_chip`] gets.
pub const CHIP_MAX_W: f32 = crate::studio::tokens::metrics::CHIP_MAX_W;

const CHIP_MIN_NAME_W: f32 = crate::studio::tokens::metrics::CHIP_MIN_NAME_W;

pub(super) const CHIP_PAD_L: f32 = crate::studio::tokens::metrics::CHIP_PAD_L;

const CHIP_PAD_R: f32 = crate::studio::tokens::metrics::CHIP_PAD_R;

const CHIP_GAP: f32 = crate::studio::tokens::metrics::CHIP_GAP;

const CHIP_ORG_GAP: f32 = crate::studio::tokens::metrics::CHIP_ORG_GAP;

/// What an [`account_chip`] shows at a given width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipLayout {
    pub show_name: bool,
    pub show_org: bool,
    /// Width given to the name (elided with "…" when narrower than the text).
    pub name_w: f32,
    /// Total chip width.
    pub width: f32,
}

/// Pick what fits in `max_w`: the whole chip, then the name shortened, then
/// the name without "· org", then the avatar alone. Pure, so it is testable.
pub fn chip_layout(max_w: f32, avatar: f32, name_w: f32, org_w: f32) -> ChipLayout {
    let base = CHIP_PAD_L + CHIP_PAD_R + avatar;
    let max_w = max_w.min(CHIP_MAX_W);
    let with_name = base + CHIP_GAP;
    if with_name + name_w + CHIP_ORG_GAP + org_w <= max_w {
        return ChipLayout {
            show_name: true,
            show_org: true,
            name_w,
            width: with_name + name_w + CHIP_ORG_GAP + org_w,
        };
    }
    let name_with_org = max_w - with_name - CHIP_ORG_GAP - org_w;
    if name_with_org >= CHIP_MIN_NAME_W {
        return ChipLayout {
            show_name: true,
            show_org: true,
            name_w: name_with_org,
            width: max_w,
        };
    }
    let name_only = max_w - with_name;
    if name_only >= CHIP_MIN_NAME_W {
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
        width: CHIP_PAD_L * 2.0 + avatar,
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
/// org name, at most [`CHIP_MAX_W`] wide. As room shrinks it first cuts the
/// name with "…", then drops the org, then the name, down to the avatar alone
/// (see [`chip_layout`]).
pub fn account_chip(ui: &mut Ui, t: &Tokens, info: &AccountInfo<'_>) -> Response {
    account_chip_open(ui, t, info, f32::INFINITY, false)
}

/// [`account_chip`] no wider than `max_w`.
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
pub fn account_chip_open(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
    open: bool,
) -> Response {
    account_chip_attention(ui, t, info, max_w, open, false)
}

/// [`account_chip_open`] with a 7 pt `danger` dot on the avatar's top right,
/// ringed 2 pt in `bg_chrome`, while `attention` (a failed payment). The dot
/// only points at the account; the plan row says what is wrong.
pub fn account_chip_attention(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
    open: bool,
    attention: bool,
) -> Response {
    let label = info.label();
    let org = info.active_org().map(|o| format!("· {}", o.name));
    let name_g = weighted_galley(
        ui,
        &label,
        t.typography.label,
        W_MEDIUM,
        t.colors.foreground,
    );
    let org_g = org.map(|s| {
        weighted_galley(
            ui,
            &s,
            t.typography.compact,
            W_REGULAR,
            t.colors.subtle_foreground,
        )
    });
    let layout = chip_layout(
        ui.available_width().min(max_w),
        CHIP_AV,
        name_g.size().x,
        org_g.as_ref().map_or(0.0, |g| g.size().x),
    );
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(layout.width, CHIP_H)),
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
    let av_rect = Rect::from_center_size(
        pos2(rect.left() + CHIP_PAD_L + CHIP_AV / 2.0, rect.center().y),
        vec2(CHIP_AV, CHIP_AV),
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
        let c = pos2(av_rect.right() - 2.5, av_rect.top() + 2.5);
        ui.painter()
            .circle_filled(c, 3.5 + t.spacing.half, t.colors.popover);
        ui.painter().circle_filled(c, 3.5, t.colors.destructive);
    }
    let mut x = av_rect.right() + CHIP_GAP;
    if layout.show_name {
        let g = elided_weighted(
            ui,
            &label,
            t.typography.label,
            W_MEDIUM,
            t.colors.foreground,
            layout.name_w,
        );
        let w = g.size().x;
        ui.painter().galley(
            pos2(x, rect.center().y - g.size().y / 2.0),
            g,
            t.colors.foreground,
        );
        x += w;
    }
    if layout.show_org {
        if let Some(g) = org_g {
            x += CHIP_ORG_GAP;
            ui.painter().galley(
                pos2(x, rect.center().y - g.size().y / 2.0),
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
