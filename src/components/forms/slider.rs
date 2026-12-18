//! The tier slider: pick one of a few named stops on a log-scaled track.
//!
//! [`tier_slider`] is the standalone widget, for example a board count that
//! moves a price break. The module also holds the pure helpers it uses to place
//! stops, labels and keyboard steps. Inside a form, reach it through
//! [`tier_field`](crate::components::tier_field), which adds a
//! [`Control`](super::Control).
use crate::components::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, Ui, Vec2};
use std::hash::Hash;

/// One stop on a [`tier_slider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierStop {
    /// The value this stop sets (a board count, a quantity). A slider's stops
    /// are ascending and distinct, and every value is at least 1 (the track
    /// is log-scaled).
    pub value: u64,
    /// Short tick label under the stop, compact digits ("10", "1k"). Labels
    /// that would overlap a neighbour are skipped at narrow widths; the stop
    /// keeps its tick and still previews on hover.
    pub label: String,
    /// The one line shown under the track while this stop is under a drag
    /// or a hovering pointer ("₹15.10 / unit · ₹377.42 line").
    pub detail: String,
}

/// Result of a [`tier_slider`] frame.
#[must_use]
pub struct TierSliderResponse {
    /// The track's response: focusable and named `caption` for
    /// accessibility (and kittest queries). Attach tooltips here.
    pub response: Response,
    /// `Some(i)` on the frame the user commits stop `i`, pointer release
    /// after a drag, a click on the track, or an arrow / Home / End key
    /// while focused. Never on an intermediate drag frame, never after
    /// Escape cancelled the drag, and never for a stop whose value equals
    /// `current` (nothing would change).
    pub committed: Option<usize>,
    /// The stop whose numbers are on show instead of `current`'s: the one
    /// under a press or drag, else the one nearest a hovering pointer.
    /// `None` at rest.
    pub preview: Option<usize>,
}

/// Where `value` sits on a log-scaled track spanning `lo..=hi`, as a
/// `0.0..=1.0` fraction. Values outside the span clamp to its ends; a
/// single-value span (one stop) puts everything mid-track.
pub fn tier_fraction(lo: u64, hi: u64, value: u64) -> f32 {
    let (lo, hi) = (lo.max(1) as f64, hi.max(1) as f64);
    if hi <= lo {
        return 0.5;
    }
    let v = (value.max(1) as f64).clamp(lo, hi);
    ((v.ln() - lo.ln()) / (hi.ln() - lo.ln())) as f32
}

/// The stop whose x is nearest `x` (the lower one on an exact tie).
pub fn nearest_tier(xs: &[f32], x: f32) -> Option<usize> {
    xs.iter()
        .enumerate()
        .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
        .map(|(i, _)| i)
}

/// The stop `steps` stops away from `current` (positive = up). From a
/// value between two stops, one step up lands on the stop above it and one
/// step down on the stop below. `None` when the first step already runs
/// off an end.
pub fn tier_step(values: &[u64], current: u64, steps: i32) -> Option<usize> {
    let mut at = current;
    let mut landed = None;
    for _ in 0..steps.unsigned_abs() {
        let next = if steps > 0 {
            values.iter().position(|&v| v > at)
        } else {
            values.iter().rposition(|&v| v < at)
        };
        match next {
            Some(i) => {
                at = values[i];
                landed = Some(i);
            }
            None => break,
        }
    }
    landed
}

/// Centre x for each tick label, or `None` where it would collide. Labels
/// are placed in `priority` order first, then left to right; each is
/// clamped inside `left..=right` and kept `gap` clear of every label
/// already placed. A zero width means "no label".
pub fn place_tier_labels(
    xs: &[f32],
    widths: &[f32],
    priority: &[usize],
    left: f32,
    right: f32,
    gap: f32,
) -> Vec<Option<f32>> {
    let mut out = vec![None; xs.len()];
    let mut placed: Vec<(f32, f32)> = Vec::new();
    for i in priority.iter().copied().chain(0..xs.len()) {
        if i >= xs.len() || out[i].is_some() || widths[i] <= 0.0 {
            continue;
        }
        let half = widths[i] / 2.0;
        let cx = xs[i].clamp(left + half, (right - half).max(left + half));
        let (a, b) = (cx - half, cx + half);
        if placed
            .iter()
            .all(|&(pa, pb)| b + gap <= pa || a >= pb + gap)
        {
            placed.push((a, b));
            out[i] = Some(cx);
        }
    }
    out
}

/// A horizontal, log-scaled slider whose only stops are `stops`, pick a
/// tier, not an arbitrary value (a BOM's price breaks over its board
/// count).
///
/// ```text
/// Boards  25
/// ●━━━━●━━━━◉─────────●─────●────●
/// 1    10   25        100   250  500
/// ₹15.10 / unit · ₹377.42 line
/// ```
///
/// A caption with the value on show, the full-width track with a tick and
/// compact label under each stop, then one detail line. At rest the thumb
/// sits at `current`'s log position, between two stops when `current` is
/// not a stop value, and the line reads `current_detail`. Dragging snaps
/// the thumb to the nearest stop and previews that stop's value and
/// [`TierStop::detail`]; hovering previews the nearest stop without moving
/// the thumb. `marked` rings one stop (the tier in use).
///
/// It commits only on release, never per drag frame, or on a click, or
/// on ←/→ (also ↓/↑, Home, End, and accessibility increment / decrement)
/// while focused, which step to the neighbouring stop and commit at once.
/// Escape during a drag cancels it. See [`TierSliderResponse`].
///
/// `stops` must be ascending and distinct; with none, only the caption and
/// `current_detail` are drawn and nothing can be committed. `id_source`
/// must be stable and unique, drag state is keyed off it. The widget is
/// named `caption` with a slider role and its value, so kittest can find it
/// by label.
///
/// # Keyboard
///
/// On the focused track the arrow keys (Right and Up step up, Left and Down
/// step down, swapped for Left and Right in a right-to-left theme) move to the
/// neighbouring stop and commit it at once. Home and End jump to the first and
/// last stop. Space and Enter do nothing. While a drag is held, Escape cancels
/// it instead of taking focus away.
///
/// # Accessibility
///
/// The track has the role `Slider`, named by `caption`, with the first and
/// last stop values as its range. Its text value is the value on show followed
/// by that stop's detail line. When enabled it offers the set-value action
/// (which snaps to the nearest stop), and increment and decrement when a
/// stop exists above or below `current`.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let stops = vec![
///     TierStop { value: 1, label: "1".into(), detail: "One board".into() },
///     TierStop { value: 10, label: "10".into(), detail: "Ten boards".into() },
///     TierStop { value: 100, label: "100".into(), detail: "A hundred boards".into() },
/// ];
/// let tier = tier_slider(ui, &t, "count", "Boards", &stops, 10, "10 boards", None);
/// let selected = tier.committed;
/// # });
/// ```
pub fn tier_slider(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    caption: &str,
    stops: &[TierStop],
    current: u64,
    current_detail: &str,
    marked: Option<usize>,
) -> TierSliderResponse {
    tier_control(
        ui,
        t,
        egui::Id::unique(id_source),
        caption,
        stops,
        current,
        current_detail,
        marked,
        false,
        super::Validation::Unchecked,
    )
}

pub(super) fn tier_control(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    caption: &str,
    stops: &[TierStop],
    current: u64,
    current_detail: &str,
    marked: Option<usize>,
    read_only: bool,
    validation: super::Validation<'_>,
) -> TierSliderResponse {
    let drag_id = id.with("tier_slider_drag");
    let cancel_id = id.with("tier_slider_cancelled");
    let cap_font = egui::FontId::proportional(t.typography.detail);
    let value_font = egui::FontId::proportional(t.typography.label);
    let tick_font = egui::FontId::proportional(t.typography.caption);
    let detail_font = egui::FontId::proportional(t.typography.small);
    let (tick_row, detail_row) =
        ui.fonts_mut(|f| (f.row_height(&tick_font), f.row_height(&detail_font)));

    let header_h = t.sizes.icon_button;
    let band_h = t.sizes.slider_thumb_radius * 2.0 + t.spacing.s1;
    let tick_len = t.spacing.s1;
    let has_track = !stops.is_empty();
    let (track_h, label_h) = if has_track {
        (
            band_h,
            t.sizes.stroke + tick_len + t.spacing.half + tick_row,
        )
    } else {
        (0.0, 0.0)
    };
    let total_h = header_h + t.spacing.s1 + track_h + label_h + t.spacing.s2 + detail_row;
    let width = ui
        .available_width()
        .max(t.sizes.target_size)
        .max(2.0 * (t.sizes.slider_thumb_radius + t.spacing.half) + t.spacing.s3);
    let (rect, _) = ui.allocate_exact_size(vec2(width, total_h), Sense::hover());

    let band_top = rect.top() + header_h + t.spacing.s1;
    let band = Rect::from_min_max(
        pos2(rect.left(), band_top),
        pos2(rect.right(), band_top + track_h + label_h),
    );
    let track_y = band_top + band_h / 2.0;
    let track_l = rect.left() + t.sizes.slider_thumb_radius + t.spacing.half;
    let track_r = rect.right() - t.sizes.slider_thumb_radius - t.spacing.half;
    let (lo, hi) = (
        stops.first().map_or(1, |s| s.value),
        stops.last().map_or(1, |s| s.value),
    );
    let rtl = crate::theme::is_rtl(ui.ctx());
    let (start, end) = if rtl {
        (track_r, track_l)
    } else {
        (track_l, track_r)
    };
    let x_of = |v: u64| egui::lerp(start..=end, tier_fraction(lo, hi, v));
    let xs: Vec<f32> = stops.iter().map(|s| x_of(s.value)).collect();
    let values: Vec<u64> = stops.iter().map(|s| s.value).collect();

    let sense = if has_track {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let mut response = ui.interact(band, id, sense);
    let mut committed = None;
    let mut preview = None;
    let mut dragging = false;

    if has_track && ui.is_enabled() && !read_only {
        // Pointer: preview while pressed / dragged, commit on release.
        let pointer_x = response.interact_pointer_pos().map(|p| p.x);
        let was_cancelled = ui.data(|d| d.get_temp::<bool>(cancel_id)).unwrap_or(false);
        let held = response.is_pointer_button_down_on() || response.dragged();
        let released = response.clicked() || response.drag_stopped();
        // Escape aborts the drag (egui itself ends it this frame, reporting
        // `drag_stopped`), and the cancel holds until the button comes up.
        let escape = (held || released) && ui.input(|i| i.key_pressed(egui::Key::Escape));
        if escape {
            ui.data_mut(|d| {
                d.insert_temp(cancel_id, true);
                d.remove::<usize>(drag_id);
            });
        }
        let cancelled = was_cancelled || escape;
        if held && !cancelled {
            if let Some(i) = pointer_x.and_then(|x| nearest_tier(&xs, x)) {
                ui.data_mut(|d| d.insert_temp(drag_id, i));
                preview = Some(i);
                dragging = true;
            }
        }
        if released {
            // A fake click (Space / Enter / accesskit) carries no pointer
            // position and commits nothing, keys step instead.
            let real_pointer = pointer_x.is_some() || response.drag_stopped();
            if real_pointer {
                let at = pointer_x
                    .and_then(|x| nearest_tier(&xs, x))
                    .or_else(|| ui.data(|d| d.get_temp::<usize>(drag_id)));
                if !cancelled {
                    committed = at.filter(|&i| values[i] != current);
                }
                response.request_focus();
            }
            ui.data_mut(|d| d.remove::<usize>(drag_id));
            if !escape {
                ui.data_mut(|d| d.remove::<bool>(cancel_id));
            }
            preview = None;
            dragging = false;
        } else if !held && was_cancelled {
            ui.data_mut(|d| d.remove::<bool>(cancel_id));
        }

        // Focus from the press on, so a host that hands Escape / arrows to
        // whatever is focused (a side sheet that closes on Escape) leaves
        // them to the slider mid-drag. While held, Escape keeps focus here:
        // it cancels the drag instead of blurring.
        if held && !response.has_focus() {
            response.request_focus();
        }
        let focused = response.has_focus();
        if focused {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: held,
                        ..Default::default()
                    },
                );
            });
        }

        // Keyboard / accessibility stepping: commit at once.
        let (steps, home, end) = ui.input(|i| {
            use egui::accesskit::Action;
            let mut steps = i.num_accesskit_action_requests(id, Action::Increment) as i32
                - i.num_accesskit_action_requests(id, Action::Decrement) as i32;
            let (mut home, mut end) = (false, false);
            if focused {
                let (next, prev) = if rtl {
                    (egui::Key::ArrowLeft, egui::Key::ArrowRight)
                } else {
                    (egui::Key::ArrowRight, egui::Key::ArrowLeft)
                };
                steps += (i.num_presses(next) + i.num_presses(egui::Key::ArrowUp)) as i32;
                steps -= (i.num_presses(prev) + i.num_presses(egui::Key::ArrowDown)) as i32;
                home = i.key_pressed(egui::Key::Home);
                end = i.key_pressed(egui::Key::End);
            }
            (steps, home, end)
        });
        if committed.is_none() && !dragging {
            let requested = ui.input(|i| {
                i.accesskit_action_requests(id, egui::accesskit::Action::SetValue)
                    .find_map(|r| match r.data {
                        Some(egui::accesskit::ActionData::NumericValue(n)) if n.is_finite() => {
                            Some(n as u64)
                        }
                        _ => None,
                    })
            });
            let target = if let Some(value) = requested {
                values
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.abs_diff(value))
                    .map(|(i, _)| i)
            } else if home {
                Some(0)
            } else if end {
                Some(stops.len() - 1)
            } else if steps != 0 {
                tier_step(&values, current, steps)
            } else {
                None
            };
            committed = target.filter(|&i| values[i] != current);
        }

        // Hover preview, no button held on this or any other widget.
        if !dragging && committed.is_none() && response.hovered() {
            if let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
                preview = nearest_tier(&xs, p.x);
            }
        }
        if dragging {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if committed.is_some() {
        response.mark_changed();
    }

    // The value on show: a previewed stop, else what was just committed,
    // else `current`.
    let shown = preview.or(committed);
    let shown_value = shown.map_or(current, |i| values[i]);
    response.widget_info(|| {
        egui::WidgetInfo::slider(
            has_track && ui.is_enabled(),
            shown_value as f64,
            crate::a11y::name(caption),
        )
    });
    if has_track {
        let enabled = ui.is_enabled();
        ui.ctx().accesskit_node_builder(id, |b| {
            use egui::accesskit::Action;
            b.set_min_numeric_value(lo as f64);
            b.set_max_numeric_value(hi as f64);
            b.set_value(format!(
                "{shown_value} {current_detail}",
                current_detail = shown.map_or(current_detail, |i| stops[i].detail.as_str())
            ));
            if read_only {
                b.set_read_only();
            }
            if !enabled || read_only {
                return;
            }
            b.add_action(Action::SetValue);
            if values.iter().any(|&v| v > current) {
                b.add_action(Action::Increment);
            }
            if values.iter().any(|&v| v < current) {
                b.add_action(Action::Decrement);
            }
        });
    }

    // ---- paint ----------------------------------------------------------
    let painter = ui.painter_at(rect.expand(t.spacing.half));
    let previewing = shown.is_some_and(|i| values[i] != current);
    let header_mid = rect.top() + header_h / 2.0;
    let cap = painter.layout_no_wrap(caption.to_owned(), cap_font, t.colors.subtle_foreground);
    let cap_w = cap.size().x;
    painter.galley(
        pos2(rect.left(), header_mid - cap.size().y / 2.0),
        cap,
        t.colors.subtle_foreground,
    );
    let value_ink = if previewing {
        t.colors.primary
    } else {
        t.colors.foreground
    };
    let val = painter.layout_no_wrap(shown_value.to_string(), value_font, value_ink);
    painter.galley(
        pos2(
            rect.left() + cap_w + t.spacing.s2,
            header_mid - val.size().y / 2.0,
        ),
        val,
        value_ink,
    );

    if has_track {
        let hv = crate::motion::hover(ui, id, response.hovered() || dragging);
        let thumb_target = match (dragging, preview) {
            (true, Some(i)) => xs[i],
            _ => x_of(current),
        };
        let thumb_x = crate::motion::value(
            ui.ctx(),
            id.with("tier_slider_thumb"),
            thumb_target,
            t.motion.fast,
        );

        // Track, filled up to the thumb.
        let rail = Rect::from_min_max(
            pos2(track_l, track_y - t.spacing.half),
            pos2(track_r, track_y + t.spacing.half),
        );
        painter.rect_filled(
            rail,
            egui::CornerRadius::same((t.spacing.half) as u8),
            t.colors.slider_track,
        );
        let filled = Rect::from_two_pos(
            pos2(start, rail.min.y),
            pos2(thumb_x.clamp(track_l, track_r), rail.max.y),
        );
        painter.rect_filled(
            filled,
            egui::CornerRadius::same((t.spacing.half) as u8),
            t.colors.slider_fill,
        );

        // Stops: a dot on the track and a tick under it; the marked one
        // gets a ring and an accent tick.
        let tick_top = band_top + band_h + 1.0;
        for (i, &x) in xs.iter().enumerate() {
            let is_marked = Some(i) == marked;
            let on_fill = if rtl {
                x >= thumb_x - 0.5
            } else {
                x <= thumb_x + 0.5
            };
            let dot = if on_fill {
                lerp_color(
                    t.colors.slider_fill,
                    t.colors.slider_thumb,
                    t.opacity.slider_stop,
                )
            } else {
                t.colors.border_strong
            };
            painter.circle_filled(pos2(x, track_y), t.spacing.s1 - t.sizes.stroke, dot);
            let tick_ink = if is_marked {
                t.colors.primary
            } else {
                t.colors.border_strong
            };
            painter.line_segment(
                [pos2(x, tick_top), pos2(x, tick_top + tick_len)],
                Stroke::new(t.sizes.stroke, tick_ink),
            );
            if is_marked {
                painter.circle_stroke(
                    pos2(x, track_y),
                    t.sizes.slider_marker_radius,
                    Stroke::new(t.sizes.stroke_medium, t.colors.primary),
                );
            }
        }
        // Hover preview: a soft ghost thumb on the stop.
        if let (false, Some(i)) = (dragging, preview) {
            painter.circle_filled(
                pos2(xs[i], track_y),
                t.sizes.slider_thumb_radius,
                t.colors.primary_soft,
            );
            painter.circle_stroke(
                pos2(xs[i], track_y),
                t.sizes.slider_thumb_radius,
                Stroke::new(t.sizes.stroke, t.colors.border_strong),
            );
        }

        // Thumb, with a focus ring.
        let thumb = pos2(thumb_x, track_y);
        let r = t.sizes.slider_thumb_radius + hv;
        if crate::focus::is_focus_visible(ui, &response) {
            crate::focus::paint_ring(
                ui,
                Rect::from_center_size(thumb, Vec2::splat(2.0 * r)),
                egui::CornerRadius::same(t.radius.full as u8),
            );
        }
        painter.circle_filled(thumb, r, t.colors.slider_thumb);
        painter.circle_stroke(
            thumb,
            r,
            Stroke::new(
                t.sizes.stroke_heavy,
                validation.border(t, t.colors.slider_fill),
            ),
        );

        // Tick labels: the marked stop, the stop on show and both ends win
        // a collision; the rest fill in wherever they fit.
        let on_stop = values.iter().position(|&v| v == current);
        let emphasised = shown.or(on_stop);
        let galleys: Vec<_> = stops
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let ink = if Some(i) == marked {
                    t.colors.primary
                } else if Some(i) == emphasised {
                    t.colors.foreground
                } else {
                    t.colors.muted_foreground
                };
                let g = painter.layout_no_wrap(s.label.clone(), tick_font.clone(), ink);
                (g, ink)
            })
            .collect();
        let widths: Vec<f32> = galleys
            .iter()
            .zip(stops)
            .map(|((g, _), s)| if s.label.is_empty() { 0.0 } else { g.size().x })
            .collect();
        let mut priority: Vec<usize> = Vec::new();
        priority.extend(marked);
        priority.extend(emphasised);
        priority.extend([0, stops.len() - 1]);
        let centres = place_tier_labels(
            &xs,
            &widths,
            &priority,
            rect.left(),
            rect.right(),
            t.spacing.s1_5,
        );
        let label_top = tick_top + tick_len + t.spacing.half;
        for ((galley, ink), cx) in galleys.into_iter().zip(centres) {
            if let Some(cx) = cx {
                let w = galley.size().x;
                painter.galley(pos2(cx - w / 2.0, label_top), galley, ink);
            }
        }
    }

    // Detail line: the stop on show, else the current value's own numbers.
    let detail = match shown {
        Some(i) if previewing => stops[i].detail.as_str(),
        _ => current_detail,
    };
    if !detail.is_empty() {
        let ink = if previewing {
            t.colors.foreground
        } else {
            t.colors.subtle_foreground
        };
        let line = elided(ui, detail, detail_font, ink, rect.width());
        painter.galley(pos2(rect.left(), rect.bottom() - detail_row), line, ink);
    }

    TierSliderResponse {
        response,
        committed,
        preview,
    }
}
