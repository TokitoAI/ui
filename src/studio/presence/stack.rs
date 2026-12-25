//! Overlapping presence avatars, the "+N" disc and the people list behind it.
use super::avatar::{
    editing_word_needed, paint_presence_avatar, presence_accessible_name, PresenceActivity,
    PresenceMember,
};
use crate::components::{
    set_open, Button, ButtonFrame, ContextMenu, MenuItem, Popover, PopoverWidth, Tooltip,
};
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{a11y, focus, icons, motion, theme};
use egui::accesskit::Role;
use egui::{pos2, vec2, Color32, CursorIcon, Rect, Response, Sense, Stroke, Ui, UiBuilder, Vec2};
use std::hash::Hash;

/// What [`presence_stack`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PresenceStack<'a> {
    /// Everyone else in the design, most recently active first, the AI (if
    /// active) first of all. Your own other devices go here too, marked
    /// `own_device`.
    pub members: &'a [PresenceMember<'a>],
    /// Your Shift+C toggle is on: an eye-slash button at the end edge.
    pub cursors_hidden: bool,
}

impl<'a> PresenceStack<'a> {
    /// A stack of `members`, cursors shown.
    pub fn new(members: &'a [PresenceMember<'a>]) -> Self {
        Self {
            members,
            cursors_hidden: false,
        }
    }

    /// Show the "cursors hidden" button.
    pub fn cursors_hidden(mut self, hidden: bool) -> Self {
        self.cursors_hidden = hidden;
        self
    }
}

/// What the person asked for in a [`presence_stack`] this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PresenceAction {
    /// Move the camera to this member once: their tab, sheet and view.
    Jump(u64),
    /// Start following this member.
    Follow(u64),
    /// Stop following this member (the one you follow now).
    StopFollowing(u64),
    /// Show teammates' cursors again (the eye-slash button).
    ShowCursors,
}

/// What [`presence_stack`] did this frame.
#[derive(Debug)]
#[must_use]
pub struct PresenceStackResponse {
    /// The group's response; its rect is the whole stack.
    pub response: Response,
    /// The action chosen this frame, if any.
    pub action: Option<PresenceAction>,
}

/// Overlapping presence avatars, at most `presence.max_visible`, then a "+N"
/// disc that opens the people list. Your own other devices are not avatars;
/// they show in the list only.
///
/// Draw it on `colors.popover` (the header's surface): that is the colour of
/// the cut-out between overlapping avatars. Use [`crate::components::any_open`] to
/// know whether the list or a menu owns Escape.
///
/// Input: a click, Enter or Space on an avatar jumps to that person
/// ([`PresenceAction::Jump`]); a double-click follows them
/// ([`PresenceAction::Follow`], not when their view is private; the first
/// click's Jump was already reported, so a host gets Jump and then Follow); a
/// right-click, a long press, the Menu key or Shift+F10 on the focused avatar
/// opens a menu with Jump and Follow; hovering names where they are. While you follow someone, their menu row and eye read Stop following ([`PresenceAction::StopFollowing`]) and a double-click on them only jumps. The "+N" disc opens the people list: one row per
/// person, the whole row jumps and the eye button at its end follows. Escape
/// or a press outside closes the list and the menu. Tab goes from the first
/// avatar to the last, then the "+N" disc, then the eye-slash button.
///
/// Accessibility: the stack is a group named "People in this design"; each
/// avatar is a button named as [`presence_avatar`](super::presence_avatar)
/// names it, and a leaving member has no node. A person's avatar fades in
/// when they first appear and out when the host sets `leaving`; under
/// reduced motion it snaps.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::studio::{presence_stack, PresenceMember, PresenceStack};
/// let t = tokito_ui::Tokens::dark();
/// let s = t.studio.presence.slots;
/// let members = [
///     PresenceMember::person(1, "Afnan Khan", s[1]).where_text(Some("on sheet 2")),
///     PresenceMember::person(2, "Ada Lovelace", s[0]),
/// ];
/// let out = presence_stack(ui, &t, "people", &PresenceStack::new(&members));
/// if let Some(action) = out.action {
///     // Jump or follow the person it names.
///     let _ = action;
/// }
/// # });
/// ```
pub fn presence_stack(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &PresenceStack<'_>,
) -> PresenceStackResponse {
    let id = ui.make_persistent_id(id_source);
    presence_stack_limited(ui, t, id, view, t.studio.presence.max_visible)
}

/// How many people there are, how many show as avatars, and how many are
/// behind "+N".
fn stack_counts(view: &PresenceStack<'_>, max_visible: usize) -> (usize, usize, usize) {
    let n = view.members.iter().filter(|m| !m.own_device).count();
    let visible = n.min(max_visible.max(1));
    (n, visible, n - visible)
}

/// The width of the stack: 0 with nobody else here.
pub(crate) fn presence_stack_width(
    t: &Tokens,
    view: &PresenceStack<'_>,
    max_visible: usize,
) -> f32 {
    let (n, visible, hidden) = stack_counts(view, max_visible);
    if n == 0 {
        return 0.0;
    }
    let p = &t.studio.presence;
    let count = visible + usize::from(hidden > 0);
    let mut w = p.avatar + (p.avatar - p.overlap) * (count - 1) as f32;
    if view.cursors_hidden {
        w += t.spacing.s1 + t.sizes.target_size;
    }
    w
}

/// The tooltip of an avatar: the name and where they are, then a second line
/// when they are following you.
pub(crate) fn presence_tooltip(labels: &StudioLabels, m: &PresenceMember<'_>) -> String {
    let mut s = match m.where_text {
        Some(w) => fill(&labels.presence_tooltip, &[("name", m.name), ("where", w)]),
        None => m.name.to_owned(),
    };
    if m.follows_you {
        s.push('\n');
        s.push_str(&fill(&labels.presence_follows_you, &[("name", m.name)]));
    }
    s
}

/// Gives the accessibility node `id` the screen rect `rect`. A hover-only
/// container reports none of its own, so a screen reader and a test could not
/// locate it without this.
pub(crate) fn set_bounds(ctx: &egui::Context, id: egui::Id, rect: Rect) {
    a11y::node_by_id(ctx, id, |n| {
        n.set_bounds(egui::accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

pub(crate) fn presence_stack_limited(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    view: &PresenceStack<'_>,
    max_visible: usize,
) -> PresenceStackResponse {
    let (n, visible, hidden) = stack_counts(view, max_visible);
    if n == 0 {
        let (_, response) = ui.allocate_exact_size(Vec2::ZERO, Sense::hover());
        return PresenceStackResponse {
            response,
            action: None,
        };
    }
    let ctx = ui.ctx().clone();
    let labels = StudioLabels::get(&ctx);
    let rtl = theme::is_rtl(&ctx);
    let p = &t.studio.presence;
    let others: Vec<&PresenceMember<'_>> = view.members.iter().filter(|m| !m.own_device).collect();
    let count = visible + usize::from(hidden > 0);
    let d = p.avatar;
    let step = d - p.overlap;
    let width = presence_stack_width(t, view, max_visible);
    let mut action: Option<PresenceAction> = None;

    let (rect, group) = ui.allocate_exact_size(vec2(width, d), Sense::hover());
    a11y::describe(&group, Role::Group, &labels.presence_group);
    set_bounds(&ctx, group.id, rect);
    let mut child = ui.new_child(a11y::parent(UiBuilder::new().max_rect(rect), group.id));

    // Fade: a member who was not in last frame's member set fades in. The set
    // holds every member, not only the drawn ones, so a switch between full
    // and compact, or a frame without the stack, doesn't replay the fade.
    let seen_id = id.with("seen");
    let seen: Vec<u64> = ctx.data(|d| d.get_temp(seen_id)).unwrap_or_default();
    let fades: Vec<f32> = others
        .iter()
        .take(visible)
        .map(|m| {
            let fid = id.with(("fade", m.key));
            if !seen.contains(&m.key) {
                let _ = motion::animate(&ctx, fid, false, t.motion.base);
            }
            motion::animate(&ctx, fid, !m.leaving, t.motion.base)
        })
        .collect();
    let all: Vec<u64> = others.iter().map(|m| m.key).collect();
    ctx.data_mut(|d| d.insert_temp(seen_id, all));

    let disc_rect = |i: usize| {
        let x = if rtl {
            rect.right() - d - step * i as f32
        } else {
            rect.left() + step * i as f32
        };
        Rect::from_min_size(pos2(x, rect.top()), vec2(d, d))
    };
    let list_id = egui::Id::unique(id.with("list"));

    // Pass 1: interaction, first to last, so Tab goes the same way. A hit
    // rect never overlaps another: the first disc has its whole square, each
    // later one only the strip the disc before it leaves uncovered.
    let mut focusable: Vec<(Response, Rect)> = Vec::new();
    let mut more: Option<Response> = None;
    // `i` is the disc's position, not only an index into `others`.
    #[allow(clippy::needless_range_loop)]
    for i in 0..count {
        let disc = disc_rect(i);
        let hit = match (i, rtl) {
            (0, _) => disc,
            (_, false) => Rect::from_min_max(pos2(disc.left() + p.overlap, disc.top()), disc.max),
            (_, true) => {
                Rect::from_min_max(disc.min, pos2(disc.right() - p.overlap, disc.bottom()))
            }
        };
        if i >= visible {
            let r = child
                .interact(hit, id.with("more"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            a11y::describe(
                &r,
                Role::Button,
                &fill(&labels.presence_more, &[("n", &hidden.to_string())]),
            );
            focusable.push((r.clone(), disc));
            more = Some(r);
            continue;
        }
        let m = others[i];
        if m.leaving {
            let _ = child.interact(hit, id.with(("presence", m.key)), Sense::hover());
            continue;
        }
        let r = child
            .interact(hit, id.with(("presence", m.key)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        a11y::describe(&r, Role::Button, &presence_accessible_name(&labels, m));
        focusable.push((r.clone(), disc));
        if r.clicked() {
            action = Some(PresenceAction::Jump(m.key));
        }
        if r.double_clicked() && !m.view_private && !m.followed {
            action = Some(PresenceAction::Follow(m.key));
        }
        let _ = Tooltip::new(presence_tooltip(&labels, m)).show(&r, t);
        let jump_to = fill(&labels.presence_jump_to, &[("name", m.name)]);
        let follow_name = if m.followed {
            fill(&labels.presence_stop_following_name, &[("name", m.name)])
        } else {
            fill(&labels.presence_follow_name, &[("name", m.name)])
        };
        let private = fill(&labels.presence_view_private, &[("name", m.name)]);
        let _ = ContextMenu::new(id.with(("menu", m.key))).show(&r, t, |menu| {
            if menu.item(MenuItem::new(&jump_to)).clicked() {
                action = Some(PresenceAction::Jump(m.key));
            }
            if menu
                .item(MenuItem::new(&follow_name).disabled(m.view_private && !m.followed))
                .clicked()
            {
                action = Some(if m.followed {
                    PresenceAction::StopFollowing(m.key)
                } else {
                    PresenceAction::Follow(m.key)
                });
            }
            if m.view_private && !m.followed {
                menu.note(&private);
            }
        });
    }

    // Pass 2: paint, last to first, so the first avatar ends on top.
    for i in (0..count).rev() {
        let disc = disc_rect(i);
        let c = disc.center();
        // The cut-out that separates a disc from the one under it.
        let fade = fades.get(i).copied().unwrap_or(1.0);
        child.painter().circle_filled(
            c,
            d / 2.0 + t.sizes.stroke,
            t.colors.popover.gamma_multiply(fade),
        );
        if i >= visible {
            let painter = child.painter().clone();
            painter.circle_filled(c, d / 2.0, t.colors.card);
            painter.circle_stroke(
                c,
                d / 2.0 - t.sizes.stroke / 2.0,
                Stroke::new(t.sizes.stroke, t.colors.border),
            );
            let g = theme::weighted_galley(
                &child,
                &format!("+{hidden}"),
                t.typography.small,
                t.typography.weight_semibold,
                t.colors.foreground,
            );
            painter.galley(c - g.size() / 2.0, g, t.colors.foreground);
        } else {
            paint_presence_avatar(&child, t, disc, others[i], fades[i]);
        }
    }
    for (r, disc) in &focusable {
        focus::ring_circle(&child, r, disc.center(), d / 2.0);
    }

    // The people list behind "+N".
    if let Some(more) = more {
        let _ = Popover::new(id.with("list"))
            .width(PopoverWidth::Px(p.list_width))
            .accessible_name(labels.presence_list.clone())
            .show(&more, t, |ui| {
                people_list(ui, t, &labels, view.members, list_id, &mut action);
            });
    }

    // The eye-slash button at the end edge.
    if view.cursors_hidden {
        let side = t.sizes.target_size;
        let x = if rtl {
            rect.left()
        } else {
            rect.right() - side
        };
        let eye_rect = Rect::from_min_size(pos2(x, rect.center().y - side / 2.0), vec2(side, side));
        let r = child
            .scope_builder(UiBuilder::new().max_rect(eye_rect), |ui| {
                Button::icon(icons::ph::EYE_SLASH)
                    .frame(ButtonFrame::OnHover)
                    .height(side)
                    .ink(t.colors.muted_foreground)
                    .glyph_size((side * 0.5).max(t.sizes.icon_sm))
                    .name(&labels.presence_show_cursors)
                    .show(ui, t)
            })
            .inner;
        let _ = Tooltip::new(labels.presence_cursors_hidden.as_str()).show(&r, t);
        if r.clicked() {
            action = Some(PresenceAction::ShowCursors);
        }
    }

    PresenceStackResponse {
        response: group,
        action,
    }
}

/// The accessible name of a people-list row: "Jump to {name}", then where
/// they are, then idle, away or editing.
fn list_row_name(labels: &StudioLabels, m: &PresenceMember<'_>) -> String {
    let mut s = fill(&labels.presence_jump_to, &[("name", m.name)]);
    if let Some(w) = m.where_text {
        s.push_str(", ");
        s.push_str(w);
    }
    let words = [
        (m.activity == PresenceActivity::Idle, &labels.presence_idle),
        (m.activity == PresenceActivity::Away, &labels.presence_away),
        (editing_word_needed(labels, m), &labels.presence_editing),
    ];
    for (on, word) in words {
        if on {
            s.push_str(", ");
            s.push_str(word);
        }
    }
    s
}

/// The body of the people list: a heading, one row per other person in a
/// scroll area at most `presence.list_max_height` tall, then your own devices.
fn people_list(
    ui: &mut Ui,
    t: &Tokens,
    labels: &StudioLabels,
    members: &[PresenceMember<'_>],
    list_id: egui::Id,
    action: &mut Option<PresenceAction>,
) {
    crate::components::menu_label(ui, t, &labels.presence_list);
    // The same scroll look as a menu's.
    ui.scope(|ui| {
        ui.spacing_mut().scroll = egui::style::ScrollStyle {
            bar_width: t.sizes.scrollbar_width,
            dormant_handle_opacity: t.opacity.scroll_handle,
            dormant_background_opacity: 0.0,
            ..egui::style::ScrollStyle::thin()
        };
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_fill = t.colors.border_strong;
        w.hovered.bg_fill = t.colors.muted_foreground;
        w.active.bg_fill = t.colors.muted_foreground;
        egui::ScrollArea::vertical()
            .id_salt("presence_list_scroll")
            .max_height(t.studio.presence.list_max_height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for m in members.iter().filter(|m| !m.own_device) {
                    person_row(ui, t, labels, m, list_id, action);
                }
            });
    });
    for m in members.iter().filter(|m| m.own_device) {
        own_device_row(ui, t, labels, m);
    }
}

/// The row for one of your own other devices: text only.
fn own_device_row(ui: &mut Ui, t: &Tokens, labels: &StudioLabels, m: &PresenceMember<'_>) {
    let rtl = theme::is_rtl(ui.ctx());
    let pad = t.spacing.s2;
    let (row, node) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.sizes.control_lg),
        Sense::hover(),
    );
    let text_off = pad + t.studio.presence.list_avatar + t.spacing.s2;
    let line = match m.where_text {
        Some(w) => fill(&labels.presence_own_device, &[("where", w)]),
        None => labels.you.clone(),
    };
    node.widget_info(|| a11y::labelled(Role::Label, true, &line));
    let g = theme::elided_weighted_galley(
        ui,
        &line,
        t.typography.label,
        t.typography.weight_regular,
        t.colors.muted_foreground,
        (row.width() - text_off - pad).max(1.0),
    );
    let x = if rtl {
        row.right() - text_off - g.size().x
    } else {
        row.left() + text_off
    };
    ui.painter().galley(
        pos2(x, row.center().y - g.size().y / 2.0),
        g,
        t.colors.muted_foreground,
    );
}

/// The row for another person: Jump on the whole row, Follow on the eye at
/// its end (Stop following while you follow them). A person who is leaving has neither.
fn person_row(
    ui: &mut Ui,
    t: &Tokens,
    labels: &StudioLabels,
    m: &PresenceMember<'_>,
    list_id: egui::Id,
    action: &mut Option<PresenceAction>,
) {
    let p = &t.studio.presence;
    let rtl = theme::is_rtl(ui.ctx());
    let pad = t.spacing.s2;
    let (_, row) = ui.allocate_space(vec2(ui.available_width(), t.sizes.control_lg));
    let row_id = list_id.with(("row", m.key));
    // From the start edge, and from the end edge, mirrored under RTL.
    let from_start = |offset: f32, w: f32| {
        if rtl {
            row.right() - offset - w
        } else {
            row.left() + offset
        }
    };
    let from_end = |offset: f32, w: f32| {
        if rtl {
            row.left() + offset
        } else {
            row.right() - offset - w
        }
    };
    let enabled = !m.view_private || m.followed;

    // The whole row is one target: Jump. It is added first, so the eye added
    // after it sits on top and takes its own clicks.
    let sense = if m.leaving {
        Sense::hover()
    } else {
        Sense::click()
    };
    let row_r = ui.interact(row, row_id, sense);
    let name = list_row_name(labels, m);
    row_r.widget_info(|| a11y::labelled(Role::Button, !m.leaving, &name));
    let hv = motion::hover(
        ui,
        row_r.id.with("hover"),
        !m.leaving && (row_r.hovered() || row_r.has_focus()),
    );
    let wash = if !m.leaving && row_r.is_pointer_button_down_on() {
        t.colors.row_selected
    } else {
        t.colors.row_hover.gamma_multiply(hv)
    };
    if wash.a() > 0 {
        ui.painter().rect_filled(row, t.radius.rounding_sm(), wash);
    }
    focus::ring_inset(ui, &row_r, row);
    if !m.leaving && row_r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if row_r.clicked() {
        *action = Some(PresenceAction::Jump(m.key));
        set_open(ui.ctx(), list_id, false);
    }

    let av_side = p.list_avatar;
    let av = Rect::from_min_size(
        pos2(from_start(pad, av_side), row.center().y - av_side / 2.0),
        Vec2::splat(av_side),
    );
    paint_presence_avatar(ui, t, av, m, 1.0);

    let eye_w = p.list_eye;
    let text_off = pad + av_side + t.spacing.s2;
    let room = (row.width() - text_off - t.spacing.s1_5 - eye_w - t.spacing.s2).max(1.0);
    let name_g = theme::elided_weighted_galley(
        ui,
        m.name,
        t.typography.label,
        t.typography.weight_medium,
        t.colors.foreground,
        room,
    );
    let where_g = m.where_text.map(|w| {
        theme::elided_weighted_galley(
            ui,
            w,
            t.typography.caption,
            t.typography.weight_regular,
            t.colors.muted_foreground,
            room,
        )
    });
    let total = name_g.size().y + where_g.as_ref().map_or(0.0, |g| g.size().y);
    let mut y = row.center().y - total / 2.0;
    for (g, ink) in std::iter::once((name_g, t.colors.foreground))
        .chain(where_g.into_iter().map(|g| (g, t.colors.muted_foreground)))
    {
        let h = g.size().y;
        ui.painter()
            .galley(pos2(from_start(text_off, g.size().x), y), g, ink);
        y += h;
    }
    if m.leaving {
        return;
    }

    let eye_rect = Rect::from_min_size(
        pos2(
            from_end(t.spacing.s1_5, eye_w),
            row.center().y - eye_w / 2.0,
        ),
        Vec2::splat(eye_w),
    );
    let follow_name = if m.followed {
        fill(&labels.presence_stop_following_name, &[("name", m.name)])
    } else {
        fill(&labels.presence_follow_name, &[("name", m.name)])
    };
    let ink: Color32 = if m.followed {
        t.colors.foreground
    } else if enabled {
        t.colors.muted_foreground
    } else {
        t.colors.disabled_foreground
    };
    let eye = ui
        .scope_builder(
            UiBuilder::new().id_salt(("eye", m.key)).max_rect(eye_rect),
            |ui| {
                ui.push_id(("eye", m.key), |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        Button::icon(icons::ph::EYE)
                            .frame(ButtonFrame::GhostHover)
                            .height(eye_w)
                            .ink(ink)
                            .glyph_size(t.sizes.icon_md)
                            .name(&follow_name)
                            .show(ui, t)
                    })
                    .inner
                })
                .inner
            },
        )
        .inner;
    // A greyed eye still takes its click, so the click never falls through
    // to the row's Jump. It sits after the button, so it is on top and also
    // carries the hover. It is `Sense::CLICK`, not `Sense::click()`, so it is
    // not a Tab stop.
    let swallow =
        (!enabled).then(|| ui.interact(eye_rect, list_id.with(("eye", m.key)), Sense::CLICK));
    let tip = if enabled {
        follow_name.clone()
    } else {
        fill(&labels.presence_view_private, &[("name", m.name)])
    };
    // A greyed button reports no hover of its own; the swallow does.
    let _ = Tooltip::new(tip).show(swallow.as_ref().unwrap_or(&eye), t);
    if eye.clicked() {
        *action = Some(if m.followed {
            PresenceAction::StopFollowing(m.key)
        } else {
            PresenceAction::Follow(m.key)
        });
        set_open(ui.ctx(), list_id, false);
    }
}
