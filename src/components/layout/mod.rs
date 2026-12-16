use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, Layout, Pos2, Rect, Response, RichText, Sense, Stroke, TextStyle,
    Ui, UiBuilder, Vec2,
};
use std::hash::Hash;

// ---------------------------------------------------------------------------
// card
// ---------------------------------------------------------------------------

/// An animated, clickable card of fixed `size`.
///
/// On hover it eases fill `card` → `card_hover` and border `border` →
/// `border_strong`. `add_contents` runs inside the card with a uniform 16 px
/// inner margin, clipped to the card bounds.
///
/// Returns the card's [`Response`]. If `add_contents` adds its own interactive
/// widgets (a kebab menu, say), egui resolves the click to the top-most
/// widget — but the card response may still report `clicked()`; check the
/// inner widget's response first when both can fire.
pub fn card(ui: &mut Ui, t: &Tokens, size: Vec2, add_contents: impl FnOnce(&mut Ui)) -> Response {
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(&response, egui::Role::Button, "Open card");
    let hv = hover_t(ui, response.id, response.hovered());

    let fill = lerp_color(t.card, t.card_hover, hv);
    let border = lerp_color(t.border, t.border_strong, hv);
    let painter = ui.painter();
    painter.rect_filled(rect, t.rounding_md(), fill);
    painter.rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_md(),
        Stroke::new(t.stroke, border),
        egui::StrokeKind::Outside,
    );

    let mut content = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(t.space_4))
            .layout(Layout::top_down(Align::Min)),
    );
    content.set_clip_rect(rect.intersect(ui.clip_rect()));
    // Card captions are navigation labels, not selectable document text.
    // Selectable egui labels otherwise take the click from this card.
    // Real child buttons/menus retain their own independent click targets.
    content.style_mut().interaction.selectable_labels = false;
    add_contents(&mut content);
    response
}

#[cfg(all(test, feature = "testing"))]
mod card_hit_target_tests {
    use super::*;

    struct State {
        opened: usize,
        child_clicks: usize,
        label: Rect,
        child: Rect,
        body: Pos2,
    }

    impl Default for State {
        fn default() -> Self {
            Self {
                opened: 0,
                child_clicks: 0,
                label: Rect::NOTHING,
                child: Rect::NOTHING,
                body: Pos2::ZERO,
            }
        }
    }

    #[test]
    fn captions_open_card_but_nested_buttons_do_not_47() {
        crate::testing::both(|| {
            let mut h = crate::testing::case_builder()
                .with_size(vec2(400.0, 240.0))
                .build_ui_state(
                    |ui, state: &mut State| {
                        let t = crate::testing::test_tokens();
                        let response = card(ui, &t, vec2(320.0, 180.0), |ui| {
                            state.label = ui.label("Project name").rect;
                            let button = text_button(ui, &t, ButtonKind::Secondary, "Menu", 30.0);
                            state.child = button.rect;
                            if button.clicked() {
                                state.child_clicks += 1;
                            }
                        });
                        state.body = response.rect.right_bottom() - vec2(12.0, 12.0);
                        if response.clicked() {
                            state.opened += 1;
                        }
                    },
                    State::default(),
                );
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "layout/captions_open_card_but_nested_buttons_do_not_47-1-rest",
            );
            for (point, expected) in [(h.state().label.center(), 1), (h.state().body, 2)] {
                h.hover_at(point);
                h.run_steps(1);
                h.drag_at(point);
                h.run_steps(1);
                h.drop_at(point);
                h.run_steps(2);
                assert_eq!(h.state().opened, expected);
            }
            let point = h.state().child.center();
            h.hover_at(point);
            h.run_steps(1);
            crate::testing::capture(
                &mut h,
                "layout/captions_open_card_but_nested_buttons_do_not_47-5-hover",
            );
            h.drag_at(point);
            h.run_steps(1);
            crate::testing::capture(
                &mut h,
                "layout/captions_open_card_but_nested_buttons_do_not_47-6-drag",
            );
            h.drop_at(point);
            h.run_steps(2);
            assert_eq!(h.state().child_clicks, 1);
            assert_eq!(h.state().opened, 2, "child actions must not also navigate");
            crate::testing::capture(
                &mut h,
                "layout/captions_open_card_but_nested_buttons_do_not_47",
            );
        });
    }
}

/// A dashed "create new …" tile of fixed `size`.
///
/// Centred: a circular `+` mark over `label` (and optional `sublabel`). On
/// hover the dashed border eases toward the accent while the tile body stays
/// transparent.
pub fn new_tile(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    sublabel: Option<&str>,
    size: Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(&response, egui::Role::Button, label);
    let hv = hover_t(ui, response.id, response.hovered());

    let border = lerp_color(t.border_strong, t.accent, hv);
    paint_dashed_rect(
        ui.painter(),
        rect.shrink(t.stroke),
        border,
        1.5,
        t.space_1_5,
        t.space_1,
    );

    let center = rect.center();
    let circle_c = pos2(center.x, center.y - t.space_3_5);
    ui.painter()
        .circle_filled(circle_c, t.space_4_5, t.accent_soft);
    ui.painter().text(
        circle_c,
        egui::Align2::CENTER_CENTER,
        icons::ph::PLUS,
        icons::font(t.icon_lg),
        t.accent,
    );
    ui.painter().text(
        pos2(center.x, center.y + t.space_4),
        egui::Align2::CENTER_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    if let Some(sub) = sublabel {
        ui.painter().text(
            pos2(center.x, center.y + 33.0),
            egui::Align2::CENTER_CENTER,
            sub,
            TextStyle::Small.resolve(ui.style()),
            t.text_3,
        );
    }
    response
}

// ---------------------------------------------------------------------------
// rows & inputs
// ---------------------------------------------------------------------------

/// A full-width, **left-aligned**, hover-highlighted clickable list row.
///
/// `egui`'s `SelectableLabel` / `Button` centre their text and `add_sized`
/// centres the widget — both produce floating, centred labels that read as
/// broken in a menu or list. This paints the row manually: a background fill
/// on hover / selection and the `job` galley pinned to the left edge. Build
/// `job` with [`icons::icon_text`].
pub fn list_row(ui: &mut Ui, t: &Tokens, job: egui::text::LayoutJob, selected: bool) -> Response {
    let height = t.space_6;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), height)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            selected,
            crate::a11y::name(&job.text),
        )
    });
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if selected {
        t.accent_soft
    } else {
        t.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let pos = pos2(
        rect.left() + t.space_2_5,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, t.text);
    response
}

// ---------------------------------------------------------------------------
// headers
// ---------------------------------------------------------------------------

/// A page header: a large title over a muted subtitle.
pub fn page_header(ui: &mut Ui, t: &Tokens, title: &str, subtitle: &str) {
    let heading = ui.label(crate::theme::weight(
        RichText::new(title)
            .text_style(TextStyle::Heading)
            .color(t.text),
        crate::theme::W_SEMIBOLD,
    ));
    crate::a11y::heading(&heading, title, 1);
    ui.add_space(t.space_1_5);
    ui.label(
        RichText::new(subtitle)
            .size(t.typography.body)
            .color(t.text_2),
    );
}

/// A section header: an `h2` title with an optional right-aligned action link.
///
/// Returns `Some(response)` for the action link when `action` is given, so the
/// caller can test `.clicked()` (and anything else a [`Response`] carries).
pub fn section_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    action: Option<&str>,
) -> Option<Response> {
    let mut action_resp = None;
    ui.horizontal(|ui| {
        let heading = ui.label(crate::theme::weight(
            RichText::new(title)
                .text_style(TextStyle::Name("h2".into()))
                .color(t.text),
            crate::theme::W_SEMIBOLD,
        ));
        crate::a11y::heading(&heading, title, 2);
        if let Some(action) = action {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                action_resp = Some(link(ui, t, action));
            });
        }
    });
    action_resp
}

// ---------------------------------------------------------------------------
// vertical navigation
// ---------------------------------------------------------------------------

/// A vertical-navigation row — a full-width clickable item, 30 pt tall.
///
/// For sidebars: a settings dialog's section list, a wizard's steps. Selection
/// is *quiet*: a `row_selected` fill and a `text` label at weight 500, not a
/// saturated accent pill. Hover is `row_hover`. Returns its [`Response`].
/// With a leading icon, use [`nav_item_icon`].
pub fn nav_item(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> Response {
    nav_item_inner(ui, t, None, label, selected, None)
}

/// A [`nav_item`] with a leading 15 pt Phosphor glyph (`glyph`, an
/// [`icons::ph`] constant) in `text_3` (`text_2` when selected).
pub fn nav_item_icon(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
) -> Response {
    nav_item_inner(ui, t, Some(glyph), label, selected, None)
}

/// A [`nav_item_icon`] with a 6 pt status dot at its right edge, in `dot`
/// (`danger` for a failed payment on "Plan & billing"). The dot is the whole
/// signal here; the page it opens says what is wrong.
pub fn nav_item_icon_dot(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    nav_item_inner(ui, t, Some(glyph), label, selected, dot)
}

fn nav_item_inner(
    ui: &mut Ui,
    t: &Tokens,
    glyph: Option<&str>,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.control_sm)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if selected {
        t.row_selected
    } else {
        t.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    let mut x = rect.left() + t.space_2;
    if let Some(glyph) = glyph {
        ui.painter().text(
            pos2(x + 7.5, rect.center().y),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.typography.lead),
            if selected { t.text_2 } else { t.text_3 },
        );
        x += t.typography.lead + (t.space_2 + t.stroke);
    }
    let (w, ink) = if selected {
        (crate::theme::W_MEDIUM, t.text)
    } else {
        (crate::theme::W_REGULAR, lerp_color(t.text_2, t.text, hv))
    };
    let g = crate::theme::weighted_galley(ui, label, t.typography.label, w, ink);
    ui.painter()
        .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    if let Some(dot) = dot {
        ui.painter().circle_filled(
            pos2(
                rect.right() - t.space_2 - (t.space_1 - t.stroke),
                rect.center().y,
            ),
            t.space_1 - t.stroke,
            dot,
        );
    }
    if response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A collapsible section: a clickable header (caret + `label`) that shows or
/// hides `add_body`.
///
/// Open state persists in egui memory under `id_source`, which must be stable
/// and unique. Use it for "Advanced options" disclosure.
pub fn collapsing(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    add_body: impl FnOnce(&mut Ui),
) {
    let id = egui::Id::unique(id_source).with("tokito_ui_collapsing");
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));

    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.control_compact)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    if response.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    crate::a11y::describe(&response, egui::Role::DisclosureTriangle, label);
    crate::a11y::expanded(&response, open);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hv = hover_t(ui, response.id, response.hovered());
    let ink = lerp_color(t.text_2, t.text, hv);
    let caret = if open {
        icons::ph::CARET_DOWN
    } else {
        icons::ph::CARET_RIGHT
    };
    ui.painter().text(
        pos2(rect.left() + t.space_half, rect.center().y),
        egui::Align2::LEFT_CENTER,
        caret,
        icons::font(t.typography.label),
        ink,
    );
    ui.painter().text(
        pos2(rect.left() + t.space_4_5, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Button.resolve(ui.style()),
        ink,
    );
    if open {
        ui.add_space(t.space_2);
        add_body(ui);
    }
}

// ---------------------------------------------------------------------------
// painting helpers
// ---------------------------------------------------------------------------

/// Paint a dashed rectangle outline (sharp corners).
fn paint_dashed_rect(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    thickness: f32,
    dash: f32,
    gap: f32,
) {
    let stroke = Stroke::new(thickness.max(0.1), color);
    let dash = dash.max(0.5);
    // Guard the loop step — a non-positive (dash + gap) would never advance.
    let step = (dash + gap).max(0.5);
    let edge = |a: Pos2, b: Pos2| {
        let total = (b - a).length();
        if total <= 0.0 {
            return;
        }
        let dir = (b - a) / total;
        let mut d = 0.0;
        while d < total {
            let s = a + dir * d;
            let e = a + dir * (d + dash).min(total);
            painter.line_segment([s, e], stroke);
            d += step;
        }
    };
    edge(rect.left_top(), rect.right_top());
    edge(rect.right_top(), rect.right_bottom());
    edge(rect.right_bottom(), rect.left_bottom());
    edge(rect.left_bottom(), rect.left_top());
}

/// Reserve a bottom footer before laying out a neighbouring scrolling body.
/// Call this before [`scrollable_content`]; the footer stays reachable while
/// long inspector content scrolls independently above it.
pub fn docked_footer<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    height: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let height = height.clamp(0.0, ui.available_height().max(0.0));
    egui::Panel::bottom(egui::Id::unique(id_source))
        .exact_size(height)
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(t.bg).inner_margin(egui::Margin {
            top: t.space_2 as i8,
            ..Default::default()
        }))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("footer_scroll")
                .max_height(ui.available_height().max(0.0))
                .auto_shrink([false, false])
                .show(ui, add_contents)
                .inner
        })
        .inner
}

/// A vertically scrollable body bounded by its allocated viewport. Compose
/// after [`docked_footer`] so content cannot push persistent actions off-screen.
pub fn scrollable_content<R>(
    ui: &mut Ui,
    _t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::ScrollArea::vertical()
        .id_salt(id_source)
        .auto_shrink([false, false])
        .max_height(ui.available_height().max(0.0))
        .show(ui, add_contents)
        .inner
}

#[cfg(all(test, feature = "testing"))]
mod docked_footer_tests {
    use super::*;

    #[test]
    fn real_input_and_card_text_cannot_escape_body_clip_57() {
        crate::testing::both(|| {
            for size in [vec2(280.0, 360.0), vec2(520.0, 800.0)] {
                let ctx = egui::Context::default();
                let t = crate::testing::test_tokens();
                for _ in 0..3 {
                    let mut body_clip = Rect::NOTHING;
                    let output = crate::testing::measure(
                        &ctx,
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| {
                            docked_footer(ui, &t, "footer", 80.0, |ui| {
                                ui.label("Persistent footer");
                            });
                            scrollable_content(ui, &t, "body", |ui| {
                                body_clip = ui.clip_rect();
                                for index in 0..30 {
                                    let mut value = format!("CLIP_GUARD input {index}");
                                    text_input(ui, &t, index, &mut value, "", 180.0);
                                    card(ui, &t, vec2(200.0, 60.0), |ui| {
                                        ui.label(format!("CLIP_GUARD card {index}"));
                                    });
                                }
                            });
                        },
                    );
                    let mut checked = 0;
                    for clipped in &output.shapes {
                        if let egui::epaint::Shape::Text(text) = &clipped.shape {
                            if text.galley.job.text.contains("CLIP_GUARD")
                                && clipped.clip_rect.is_positive()
                            {
                                assert!(
                                    body_clip.expand(1.0).contains_rect(clipped.clip_rect),
                                    "nested text enlarged parent clip: {:?} outside {:?}",
                                    clipped.clip_rect,
                                    body_clip
                                );
                                checked += 1;
                            }
                        }
                    }
                    assert!(checked > 0, "real primitive text was rendered");
                }
            }
            crate::testing::picture(
                "layout/real_input_and_card_text_cannot_escape_body_clip_57",
                [280.0, 360.0],
                |ui, t| {
                    docked_footer(ui, t, "footer", t.header_height, |ui| {
                        ui.label("Save changes");
                    });
                    scrollable_content(ui, t, "body", |ui| {
                        for i in 0..15 {
                            ui.push_id(i, |ui| {
                                crate::components::text_input(
                                    ui,
                                    t,
                                    i,
                                    &mut format!("Entry {i}"),
                                    "Name",
                                    200.0,
                                );
                            });
                        }
                    });
                },
            );
        });
    }

    #[test]
    fn long_body_cannot_push_footer_outside_short_or_narrow_viewport() {
        crate::testing::both(|| {
            for size in [vec2(280.0, 360.0), vec2(520.0, 800.0)] {
                let ctx = egui::Context::default();
                let t = crate::testing::test_tokens();
                for _ in 0..3 {
                    let mut footer = Rect::NOTHING;
                    let mut body_clip = Rect::NOTHING;
                    let _ = crate::testing::measure(
                        &ctx,
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| {
                            docked_footer(ui, &t, "footer", 80.0, |ui| {
                                footer =
                                    text_button(ui, &t, ButtonKind::Secondary, "All issues", 34.0)
                                        .rect;
                            });
                            scrollable_content(ui, &t, "body", |ui| {
                                body_clip = ui.clip_rect();
                                for _ in 0..60 {
                                    ui.label("Long component property");
                                }
                            });
                        },
                    );
                    assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(footer));
                    assert!(body_clip.bottom() <= footer.top());
                    assert!(body_clip.height() > 0.0);
                }
            }
            crate::testing::picture(
                "layout/long_body_cannot_push_footer_outside_short_or_narrow_viewport",
                [280.0, 360.0],
                |ui, t| {
                    docked_footer(ui, t, "footer", t.header_height, |ui| {
                        ui.label("Save changes");
                    });
                    scrollable_content(ui, t, "body", |ui| {
                        for i in 0..15 {
                            ui.push_id(i, |ui| {
                                crate::components::text_input(
                                    ui,
                                    t,
                                    i,
                                    &mut format!("Entry {i}"),
                                    "Name",
                                    200.0,
                                );
                            });
                        }
                    });
                },
            );
        });
    }
}

/// A rounded square tile with a short centred caption (a package name,
/// "LQFP-48") or, when `text` is empty, a centred Phosphor `glyph` — the
/// visual anchor at the head of a detail view.
pub fn label_tile(ui: &mut Ui, t: &Tokens, text: &str, glyph: &str, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    ui.painter()
        .rect_filled(rect, t.rounding_md(), t.card_hover);
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_md(),
        Stroke::new(t.stroke, t.border),
        egui::StrokeKind::Inside,
    );
    if text.is_empty() {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(side * 0.4),
            t.text_2,
        );
    } else {
        let g = elided(
            ui,
            text,
            egui::FontId::proportional(t.typography.caption),
            t.text_2,
            side - t.space_2,
        );
        ui.painter()
            .galley(rect.center() - g.size() / 2.0, g, t.text_2);
    }
    response
}

/// A bordered, rounded card with **no** inner padding, clipping its
/// children to the rounded rect — for full-bleed content (a caption strip +
/// a nested unframed [`data_table`]). Padded content belongs in
/// [`content_card`].
pub fn flush_card<R>(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.bg_chrome)
        .corner_radius(t.rounding_md())
        .stroke(Stroke::new(t.stroke, t.border_soft))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui)
        })
        .inner
}

/// A studio-tab heading: a 22 px title over one muted meta line
/// ("7 lines · 15 parts per board · India ₹ · INR"), with `add_actions`
/// laid out right-to-left on the same band, bottom-aligned with the meta
/// line — the first action added is the right-most (the primary one).
pub fn tab_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    meta: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = t.space_1;
            ui.label(
                RichText::new(title)
                    .size(t.space_5 - t.space_half)
                    .strong()
                    .color(t.text),
            );
            if !meta.is_empty() {
                ui.label(
                    RichText::new(meta)
                        .size(t.typography.compact)
                        .color(t.text_2),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
            ui.spacing_mut().item_spacing.x = t.space_2;
            add_actions(ui);
        });
    });
}

/// One full-width toolbar row, `height` tall, every control on one vertical
/// centre line: `add_left` lays out left-to-right from the left edge
/// (filter chips, a filter field), `add_right` right-to-left from the right
/// edge — the first control added is the right-most (the primary action).
/// Both groups space their controls by `t.space_2`.
///
/// The right group is laid out first and keeps its full width; the left
/// group gets what is left (minus a `t.space_4` gap) and is clipped to it,
/// so a field sized from `ui.available_width()` there is what shrinks when
/// the row narrows. Give every control the same `height` (34 matches
/// [`search_field`], [`NumberInputStyle::Field`] and 34 px buttons).
pub fn toolbar(
    ui: &mut Ui,
    t: &Tokens,
    height: f32,
    add_left: impl FnOnce(&mut Ui),
    add_right: impl FnOnce(&mut Ui),
) -> Response {
    let (row, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let clip = row.intersect(ui.clip_rect());
    let mut right = ui.new_child(
        UiBuilder::new()
            .max_rect(row)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right.set_clip_rect(clip);
    right.spacing_mut().item_spacing.x = t.space_2;
    add_right(&mut right);
    let right_left = if right.min_rect().width() > 0.0 {
        right.min_rect().left() - t.space_4
    } else {
        row.right()
    };
    let left_rect = Rect::from_min_max(row.min, pos2(right_left.max(row.left()), row.bottom()));
    let mut left = ui.new_child(
        UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    left.set_clip_rect(left_rect.intersect(clip));
    left.spacing_mut().item_spacing.x = t.space_2;
    add_left(&mut left);
    response
}

// ---------------------------------------------------------------------------
// content_card
// ---------------------------------------------------------------------------

/// A bordered, padded panel for grouping content — the typical "section in a
/// settings page" or "block in a side panel" container.
///
/// Unlike [`card`], `content_card` is **not** click-able and **not** fixed
/// size: it grows to fit `add_contents`. Width is whatever the parent layout
/// gives it. Padding is `space_4` on all sides.
pub fn content_card(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t.card)
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::same((t.space_4) as i8))
        .stroke(Stroke::new(t.stroke, t.border))
        .show(ui, |ui| {
            add_contents(ui);
        });
}

// ---------------------------------------------------------------------------
// inspector_row
// ---------------------------------------------------------------------------

/// A label-on-the-left, value-on-the-right key/value row.
///
/// Used in inspector / property panels and detail cards. The label is muted
/// (`text_2`), the value uses the primary `text` colour. Both are small.
/// Long values wrap within their column instead of overlapping the label.
pub fn inspector_row(ui: &mut Ui, t: &Tokens, label: &str, value: impl Into<String>) {
    let value = value.into();
    ui.columns(2, |columns| {
        columns[0].add(egui::Label::new(RichText::new(label).small().color(t.text_2)).wrap());
        columns[1].with_layout(Layout::top_down(Align::Max), |ui| {
            ui.add(egui::Label::new(RichText::new(value).small().color(t.text)).wrap());
        });
    });
    ui.add_space(t.space_half);
}

#[cfg(all(test, feature = "testing"))]
mod inspector_row_tests {
    use super::*;

    #[test]
    fn long_values_wrap_without_overlapping_labels() {
        crate::testing::both(|| {
            let label = "Catalog part";
            let value = "Device:R 330 [Resistor_SMD:R_0603_1608Metric]";
            for width in [180.0, 300.0, 600.0] {
                for tokens in [Tokens::dark(), Tokens::light()] {
                    let ctx = egui::Context::default();
                    let output = crate::testing::measure(&ctx, Default::default(), |ui| {
                        ui.set_width(width);
                        inspector_row(ui, &tokens, label, value);
                    });
                    let text_rect = |needle: &str| {
                        output
                            .shapes
                            .iter()
                            .find_map(|clipped| match &clipped.shape {
                                egui::epaint::Shape::Text(text)
                                    if text.galley.job.text == needle =>
                                {
                                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                                }
                                _ => None,
                            })
                            .expect("label retains the complete text")
                    };
                    let key = text_rect(label);
                    let val = text_rect(value);
                    assert!(key.right() <= val.left(), "key/value overlap at {width}");
                    assert!(val.right() - key.left() <= width + 1.0);
                    if width <= 300.0 {
                        assert!(val.height() > key.height(), "long value should wrap");
                    }
                }
            }
            crate::testing::picture(
                "layout/long_values_wrap_without_overlapping_labels",
                [360.0, 100.0],
                |ui, t| {
                    inspector_row(
                        ui,
                        t,
                        label,
                        "A long catalog part with a narrow value column",
                    );
                },
            );
        });
    }
}

// ---------------------------------------------------------------------------
// list_section_label
// ---------------------------------------------------------------------------

/// A small "Symbols (24)" style label that groups items in a list / side
/// panel.
///
/// Smaller and lighter than [`section_header`] — meant for use within a
/// dense scrollable list, not as a top-of-page heading. The count appears
/// in parentheses after the label.
pub fn list_section_label(ui: &mut Ui, t: &Tokens, label: &str, count: usize) {
    ui.add_space(t.space_1);
    ui.label(
        RichText::new(format!("{label} ({count})"))
            .small()
            .strong()
            .color(t.text_2),
    );
    ui.add_space(t.space_1);
}

// ---------------------------------------------------------------------------
// empty_state
// ---------------------------------------------------------------------------

/// A muted "nothing to show here" placeholder card.
///
/// Used as the body content of a panel that would otherwise be empty
/// (no search results, no items in the list, no recent files). Centred
/// text, soft card background, no border.
pub fn empty_state(ui: &mut Ui, t: &Tokens, message: &str) {
    egui::Frame::new()
        .fill(t.card)
        .corner_radius(t.rounding_sm())
        .inner_margin(egui::Margin::same((t.space_3_5) as i8))
        .show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new(message)
                        .size(t.typography.small)
                        .color(t.text_2),
                );
            });
        });
}

// ---------------------------------------------------------------------------
// tab_bar
// ---------------------------------------------------------------------------

/// One entry in a [`tab_bar`]: either a tab with an icon + label, or a
/// vertical divider for visual grouping.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum TabItem<'a> {
    Tab {
        icon: &'a str,
        label: &'a str,
    },
    /// A thin vertical separator. Visually groups tabs (e.g.
    /// `Chat · Plan · Artifacts | Schematic · PCB · BOM · …`).
    Divider,
}

/// Flat top-of-page tab strip.
///
/// `items` is the ordered slice of tabs / dividers. `selected` is the **index
/// into `items`** of the active tab (dividers count as positions for
/// counting purposes; they're never selected).
///
/// Returns the clicked tab's index in `items`, or `None` if no tab was
/// clicked this frame.
///
/// Visual: selected tab is a filled accent pill; unselected tabs render an
/// icon + label in muted ink with a subtle hover wash.
/// When the full strip does not fit, retain the labels, omit decorative
/// icons and dividers, and wrap only if the text-only strip still needs room.
pub fn tab_bar(ui: &mut Ui, t: &Tokens, items: &[TabItem<'_>], selected: usize) -> Option<usize> {
    let mut clicked = None;
    let group = ui.next_auto_id();
    let tabs: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| match item {
            TabItem::Tab { label, .. } => Some((i, *label)),
            TabItem::Divider => None,
        })
        .collect();
    if let Some(active) = ui
        .memory(|m| m.focused())
        .and_then(|id| tabs.iter().position(|(index, _)| group.with(*index) == id))
    {
        let labels: Vec<_> = tabs.iter().map(|(_, s)| *s).collect();
        if let Some(next) = crate::keyboard::roving(
            ui.ctx(),
            group,
            &labels,
            active,
            crate::keyboard::Axis::Horizontal,
            true,
        ) {
            clicked = Some(tabs[next].0);
            ui.memory_mut(|m| m.request_focus(group.with(tabs[next].0)));
        }
    }
    crate::a11y::group(ui, group, egui::Role::TabList, "Tabs", |ui| {
        egui::Frame::new()
            .fill(t.bg_chrome)
            .stroke(Stroke::new(t.stroke, t.border_soft))
            .inner_margin(egui::Margin::symmetric(
                (t.space_3) as i8,
                (t.space_1) as i8,
            ))
            .show(ui, |ui| {
                let full_width = items
                    .iter()
                    .map(|item| match item {
                        TabItem::Tab { label, .. } => tab_pill_width(ui, t, label, true),
                        TabItem::Divider => t.space_2 * 2.0 + 1.0,
                    })
                    .sum::<f32>()
                    + items.len().saturating_sub(1) as f32 * t.space_1;
                let compact = full_width > ui.available_width();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space_1;
                    for (i, item) in items.iter().enumerate() {
                        match item {
                            TabItem::Tab { icon, label } => {
                                if tab_pill(
                                    ui,
                                    t,
                                    group.with(i),
                                    (!compact).then_some(*icon),
                                    label,
                                    selected == i,
                                ) {
                                    clicked = Some(i);
                                }
                            }
                            TabItem::Divider if !compact => {
                                ui.add_space(t.space_2);
                                let (rect, _) = ui.allocate_exact_size(
                                    vec2(t.stroke, t.icon_button),
                                    Sense::hover(),
                                );
                                ui.painter().line_segment(
                                    [rect.center_top(), rect.center_bottom()],
                                    Stroke::new(t.stroke, t.border),
                                );
                                ui.add_space(t.space_2);
                            }
                            // Keep the tab IDs (and keyboard focus) unchanged
                            // when crossing the compact breakpoint.
                            TabItem::Divider => ui.skip_ahead_auto_ids(1),
                        }
                    }
                });
            });
    });
    clicked
}

fn tab_pill_width(ui: &Ui, t: &Tokens, label: &str, with_icon: bool) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            TextStyle::Body.resolve(ui.style()),
            Color32::WHITE,
        )
        .size()
        .x;
    2.0 * t.space_3
        + text
        + if with_icon {
            t.icon_button + t.space_1_5
        } else {
            0.0
        }
}

fn tab_pill(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    icon: Option<&str>,
    label: &str,
    selected: bool,
) -> bool {
    let h = t.control_sm;
    let w = tab_pill_width(ui, t, label, icon.is_some());

    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, vec2(w, h)), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    if !selected && !response.has_focus() {
        ui.memory_mut(|m| m.ignore_focus(id));
    }
    crate::a11y::selected(&response, selected);
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Tab, ui.is_enabled(), selected, label)
    });
    let hv = hover_t(ui, response.id, response.hovered());

    // Active tab reads as a *defined* tinted pill (soft accent wash + 1px
    // accent border + accent ink), not a solid-mint slab. Keeps mint as a
    // hierarchy signal instead of flooding it across the chrome — the same
    // "soft tint + border" language the active thread row uses.
    let fill = if selected {
        t.accent_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.card_hover, hv)
    };
    let ink = if selected {
        t.accent
    } else {
        lerp_color(t.text_2, t.text, hv)
    };

    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    if selected {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            t.rounding_sm(),
            Stroke::new(t.stroke, t.accent),
            egui::StrokeKind::Outside,
        );
    }

    let mut x = rect.left() + t.space_3;
    let center_y = rect.center().y;
    if let Some(icon) = icon {
        ui.painter().text(
            pos2(x + t.icon_button * 0.5, center_y),
            egui::Align2::CENTER_CENTER,
            icon,
            icons::font(t.typography.lead),
            ink,
        );
        x += t.icon_button + t.space_1_5;
    }
    ui.painter().text(
        pos2(x, center_y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        ink,
    );

    response.clicked()
}

#[cfg(all(test, feature = "testing"))]
mod tab_bar_tests {
    use super::*;
    use crate::icons::ph;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn studio_tabs_keep_labels_and_actions_reachable_when_narrow() {
        crate::testing::both(|| {
            let items = [
                TabItem::Tab {
                    icon: ph::CHAT_CIRCLE,
                    label: "Chat",
                },
                TabItem::Divider,
                TabItem::Tab {
                    icon: ph::TREE_STRUCTURE,
                    label: "Schematic",
                },
                TabItem::Tab {
                    icon: ph::CPU,
                    label: "PCB",
                },
                TabItem::Tab {
                    icon: ph::SHOPPING_CART,
                    label: "BOM",
                },
                TabItem::Tab {
                    icon: ph::DOWNLOAD_SIMPLE,
                    label: "Export",
                },
            ];
            for width in [240.0, 430.0, 800.0] {
                let t = crate::testing::test_tokens();
                let mut initialized_fonts = false;
                let mut harness = crate::testing::case_builder()
                    .with_size(vec2(width, 160.0))
                    .build_ui_state(
                        |ui, clicked| {
                            if !initialized_fonts {
                                ui.ctx().set_fonts(crate::testing::fonts());
                                initialized_fonts = true;
                                ui.ctx().request_repaint();
                                return;
                            }
                            if let Some(index) = tab_bar(ui, &t, &items, 3) {
                                *clicked = Some(index);
                            }
                        },
                        None,
                    );
                harness.run();
                for label in ["Chat", "Schematic", "PCB", "BOM", "Export"] {
                    let rect = harness.get_by_label(label).rect();
                    assert!(
                        rect.left() >= 0.0 && rect.right() <= width,
                        "{label} at {width}: {rect:?}"
                    );
                }
                let chat = harness.get_by_label("Chat").rect();
                let export = harness.get_by_label("Export").rect();
                assert_eq!(export.top() > chat.top(), width == 240.0);
                crate::testing::capture(&mut harness, &format!("layout/tabs-{width}-rest"));
                harness.get_by_label("Export").click();
                harness.run();
                assert_eq!(*harness.state(), Some(5));
                crate::testing::capture(&mut harness, &format!("layout/tabs-{width}-clicked"));
            }
        });
    }
}

/// A designed empty state that fills `ui`'s available rect: a round icon
/// badge, a display-weight `heading`, one muted `body` line, and a centred
/// row of caller-supplied actions (`add_actions` — typically one primary
/// and one secondary [`text_button`] / [`icon_text_button`]).
///
/// Unlike [`gate_overlay`] this has no scrim — it is the content of an empty
/// page, not a lock over live content. `id_source` keys the one-frame
/// width measurement used to centre the action row.
pub fn empty_panel(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    glyph: &str,
    heading: &str,
    body: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    let avail = ui.available_size();
    let width_id = egui::Id::unique(id_source).with("empty_panel_actions_w");
    ui.allocate_ui_with_layout(avail, Layout::top_down(Align::Center), |ui| {
        ui.add_space((avail.y * 0.22).max(t.space_5));
        icon_avatar(ui, t, glyph, 64.0);
        ui.add_space(t.space_4);
        ui.label(
            RichText::new(heading)
                .text_style(TextStyle::Heading)
                .strong()
                .color(t.text),
        );
        ui.add_space(t.space_2);
        ui.add(
            egui::Label::new(RichText::new(body).size(t.typography.body).color(t.text_2))
                .wrap_mode(egui::TextWrapMode::Wrap),
        );
        ui.add_space(t.space_5);
        // Centre an unknown-width row: measure it one frame, offset the
        // next. Settles on the second frame; repaint once if it moved.
        let prev_w: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or(0.0);
        let row = ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - prev_w) * 0.5).max(0.0));
            let start = ui.cursor().left();
            ui.spacing_mut().item_spacing.x = t.space_2;
            add_actions(ui);
            ui.min_rect().right() - start
        });
        let w = row.inner;
        if (w - prev_w).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(width_id, w));
            ui.ctx().request_repaint();
        }
    });
}

/// A trail like "Projects › Hardware › Power". Every segment but the last is
/// a link back up; the last is where you are. Returns one [`Response`] per
/// segment, in order, so each can also take a drop.
pub fn breadcrumb(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    segments: &[&str],
) -> Vec<Response> {
    let id = ui.make_persistent_id(id_source);
    let font = TextStyle::Body.resolve(ui.style());
    let mut responses = Vec::with_capacity(segments.len());
    crate::a11y::group(ui, id, egui::Role::Navigation, "Breadcrumb", |ui| {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), t.target_size),
            crate::theme::horizontal(ui.ctx(), Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = t.space_1;
                for (index, segment) in segments.iter().enumerate() {
                    let last = index + 1 == segments.len();
                    if index > 0 {
                        let glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(t.icon_sm), Sense::hover());
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            glyph,
                            icons::font(t.icon_sm),
                            t.text_3,
                        );
                    }
                    // A long name never pushes the trail off: each segment gets at
                    // most a share of the row.
                    let room =
                        (ui.available_width() / (segments.len() - index) as f32).max(t.space_7);
                    let galley = crate::components::elided(ui, segment, font.clone(), t.text, room);
                    let pad = vec2(t.space_1, t.space_half);
                    let (rect, _) = ui.allocate_exact_size(
                        crate::focus::target(t, galley.size() + pad * 2.0),
                        Sense::hover(),
                    );
                    let response = ui.interact(rect, id.with(index), Sense::click());
                    crate::a11y::describe(&response, egui::Role::Link, segment);
                    if last {
                        crate::a11y::node(&response, |n| {
                            n.set_aria_current(egui::accesskit::AriaCurrent::Page)
                        });
                    }
                    crate::focus::ring(ui, t, &response);
                    let hv = if last {
                        0.0
                    } else {
                        hover_t(ui, response.id, response.hovered())
                    };
                    if hv > 0.0 {
                        ui.painter().rect_filled(
                            rect,
                            t.rounding_xs(),
                            t.card_hover.gamma_multiply(hv),
                        );
                    }
                    let ink = if last {
                        t.text
                    } else {
                        lerp_color(t.text_2, t.text, hv)
                    };
                    ui.painter().galley(rect.min + pad, galley, ink);
                    if !last && response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    responses.push(response.on_hover_text(*segment));
                }
            },
        );
    });
    responses
}

/// Separate sections in a sidebar.
pub fn sidebar_divider(ui: &mut Ui, t: &Tokens) {
    ui.add_space(t.space_2);
    ui.separator();
    ui.add_space(t.space_1);
}

/// Product-neutral header. Draw leading content, the centre contents and
/// finally the trailing slot against the opposite edge. Each slot receives
/// the remaining space so applications can budget for their own controls.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// tokito_ui::components::app_header(ui, &t, "header",
///     |ui| { ui.label("Files"); },
///     |ui| { ui.heading("Projects"); },
///     |ui| { let _ = ui.button("Share"); });
/// # });
/// ```
pub fn app_header(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    leading: impl FnOnce(&mut Ui),
    centre: impl FnOnce(&mut Ui),
    trailing: impl FnOnce(&mut Ui),
) -> Response {
    let id = ui.make_persistent_id(id_source);
    crate::a11y::group(ui, id, egui::Role::Banner, "Application header", |ui| {
        egui::Frame::new()
            .fill(t.bg_chrome)
            .inner_margin(egui::Margin::symmetric(t.space_3 as i8, 0))
            .show(ui, |ui| {
                ui.set_height(t.header_height);
                ui.with_layout(crate::theme::horizontal(ui.ctx(), Align::Center), |ui| {
                    leading(ui);
                    centre(ui);
                    let trailing_layout = if crate::theme::is_rtl(ui.ctx()) {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(trailing_layout, trailing);
                });
            });
    })
    .response
}
