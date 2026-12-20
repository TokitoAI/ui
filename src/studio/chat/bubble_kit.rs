//! The flexible bubble: seven variants, button and link behaviour, collapsing,
//! reactions and grouping.
//!
//! Reach for [`bubble`] inside a [`message`](super::message) when a
//! conversation row needs more than the fixed
//! [`chat_bubble`](super::chat_bubble): a link, a collapsible long reply, a
//! row of reactions, or neighbours that join up through [`bubble_group`].

use super::MessageAlign;
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    vec2, Align, Color32, CornerRadius, Id, Layout, Rect, Response, Role, Sense, Stroke, Ui,
    UiBuilder,
};
use std::hash::Hash;

/// The look of a [`bubble`], after shadcn's Bubble.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BubbleVariant {
    /// A strong primary bubble.
    #[default]
    Default,
    /// The standard neutral bubble for conversation content.
    Secondary,
    /// A lower-emphasis bubble for quiet supporting content.
    Muted,
    /// A subtle primary-tinted bubble.
    Tinted,
    /// A bordered bubble for secondary or rich content.
    Outline,
    /// Unframed content that can span the full row.
    Ghost,
    /// A bubble for an error or a failed action. It also carries a warning
    /// glyph, so the meaning never rests on colour alone.
    Destructive,
}

/// Where a bubble sits in a [`bubble_group`]; neighbours square their shared
/// corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GroupPosition {
    /// A bubble on its own: all four corners round. This is the default.
    #[default]
    Single,
    /// The first of a run: the corners that touch the next bubble are
    /// squared.
    First,
    /// In the middle of a run: the corners on both sides are squared.
    Middle,
    /// The last of a run: the corners that touch the previous bubble are
    /// squared.
    Last,
}

/// Which edge of a bubble its reactions overlap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReactionSide {
    /// The top edge.
    Top,
    /// The bottom edge. This is the default.
    #[default]
    Bottom,
}

#[derive(Clone, Debug)]
enum Reaction {
    Passive { glyph: String, name: Option<String> },
    Button { glyph: String, name: String },
}

/// A row of reactions anchored to the edge of a [`bubble`].
#[must_use]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct BubbleReactions {
    side: ReactionSide,
    align: Option<MessageAlign>,
    label: Option<String>,
    items: Vec<Reaction>,
}

impl BubbleReactions {
    /// Start an empty row on the bottom edge, anchored to the end.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set which edge of the bubble the row overlaps.
    pub fn side(mut self, side: ReactionSide) -> Self {
        self.side = side;
        self
    }
    /// Which end of the bubble the row is anchored to. The default is `End`.
    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = Some(align);
        self
    }
    /// What assistive technology reads for the whole passive row, for
    /// example "Reactions: thumbs up, fire, and 8 more".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// A reaction that only displays: a glyph, an emoji or a count.
    /// The text is also its accessible name. For an icon glyph use
    /// [`passive_named`](Self::passive_named), because a glyph has no name.
    pub fn passive(mut self, text: impl Into<String>) -> Self {
        self.items.push(Reaction::Passive {
            glyph: text.into(),
            name: None,
        });
        self
    }
    /// A reaction that only displays, with the name assistive technology reads
    /// for it, such as "thumbs up".
    pub fn passive_named(mut self, glyph: impl Into<String>, name: impl Into<String>) -> Self {
        self.items.push(Reaction::Passive {
            glyph: glyph.into(),
            name: Some(name.into()),
        });
        self
    }
    /// A reaction that is a button; `name` is what assistive technology reads.
    pub fn button(mut self, glyph: impl Into<String>, name: impl Into<String>) -> Self {
        self.items.push(Reaction::Button {
            glyph: glyph.into(),
            name: name.into(),
        });
        self
    }
}

#[derive(Clone, Debug)]
enum Interaction {
    None,
    Button(String),
    Link { url: String, name: String },
}

/// Options for [`bubble`].
#[must_use]
#[non_exhaustive]
pub struct BubbleOptions {
    variant: BubbleVariant,
    align: Option<MessageAlign>,
    fraction: Option<f32>,
    interaction: Interaction,
    expandable: Option<usize>,
    tooltip: Option<String>,
    reactions: Option<BubbleReactions>,
    group: GroupPosition,
}

impl Default for BubbleOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl BubbleOptions {
    /// Start a plain [`BubbleVariant::Default`] bubble: not a button or link,
    /// not collapsible, no tooltip, no reactions, and a single bubble.
    pub fn new() -> Self {
        Self {
            variant: BubbleVariant::Default,
            align: None,
            fraction: None,
            interaction: Interaction::None,
            expandable: None,
            tooltip: None,
            reactions: None,
            group: GroupPosition::Single,
        }
    }
    /// Set the look of the bubble.
    pub fn variant(mut self, variant: BubbleVariant) -> Self {
        self.variant = variant;
        self
    }
    /// Which edge of the row the bubble hugs. [`message`](super::message)
    /// already aligns its body, so this is for a bubble used on its own.
    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = Some(align);
        self
    }
    /// The share of the row a bubble may take. Default: `studio.kit.bubble_max_fraction`.
    /// A `Ghost` bubble ignores it and spans the row.
    pub fn max_width_fraction(mut self, fraction: f32) -> Self {
        self.fraction = Some(fraction);
        self
    }
    /// Make the bubble a button. `name` is what assistive technology reads.
    pub fn button(mut self, name: impl Into<String>) -> Self {
        self.interaction = Interaction::Button(name.into());
        self
    }
    /// Make the bubble a link that opens `url` in a new tab. `name` is what
    /// assistive technology reads; " (opens in a new tab)" is added to it.
    pub fn link(mut self, url: impl Into<String>, name: impl Into<String>) -> Self {
        self.interaction = Interaction::Link {
            url: url.into(),
            name: name.into(),
        };
        self
    }
    /// Collapse long content to `rows` text rows with a Show more button.
    pub fn expandable(mut self, rows: usize) -> Self {
        self.expandable = Some(rows.max(1));
        self
    }
    /// Show `text` as a hover tooltip on the bubble.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    /// Anchor a row of reactions to the bubble's edge.
    pub fn reactions(mut self, reactions: BubbleReactions) -> Self {
        self.reactions = Some(reactions);
        self
    }
    /// Set where the bubble sits in a run, which squares the corners that
    /// touch a neighbour. A [`bubble_group`] sets this for you.
    pub fn group_position(mut self, position: GroupPosition) -> Self {
        self.group = position;
        self
    }
}

/// What [`bubble`] returns.
#[must_use]
pub struct BubbleResponse<R> {
    /// What the `body` closure returned.
    pub inner: R,
    /// The bubble's surface. A button or link bubble reports its clicks here.
    pub response: Response,
    /// `Some(open)` for an [`expandable`](BubbleOptions::expandable) bubble
    /// whose content is long enough to collapse.
    pub expanded: Option<bool>,
    /// The index of the button reaction clicked this frame.
    pub reaction_clicked: Option<usize>,
}

struct Paint {
    fill: Color32,
    ink: Color32,
    stroke: Stroke,
}

fn paint_for(t: &Tokens, opts: &BubbleOptions) -> Paint {
    let line = Stroke::new(
        t.sizes.stroke,
        if matches!(opts.interaction, Interaction::None) {
            t.colors.surface_edge()
        } else {
            t.colors.border
        },
    );
    let (fill, ink, stroke) = match opts.variant {
        BubbleVariant::Default => (t.colors.primary, t.colors.primary_foreground, Stroke::NONE),
        // On the light page the fill alone is within a few percent of the
        // background, so the bubble keeps a hairline to hold its edge.
        BubbleVariant::Secondary => (
            t.studio.chat.bubble_bg_user,
            t.colors.foreground,
            if t.colors.dark { Stroke::NONE } else { line },
        ),
        BubbleVariant::Muted => (t.colors.muted, t.colors.muted_foreground, Stroke::NONE),
        BubbleVariant::Tinted => (t.colors.primary_soft, t.colors.foreground, Stroke::NONE),
        BubbleVariant::Outline => (t.studio.chat.bubble_bg, t.colors.foreground, line),
        BubbleVariant::Ghost => (Color32::TRANSPARENT, t.colors.foreground, Stroke::NONE),
        BubbleVariant::Destructive => (
            t.colors.destructive,
            t.colors.destructive_foreground,
            Stroke::NONE,
        ),
    };
    Paint { fill, ink, stroke }
}

fn rounding(t: &Tokens, group: GroupPosition, towards_right: bool) -> CornerRadius {
    let big = t.radius.lg as u8;
    let small = t.radius.xs as u8;
    // `towards_right`: the bubble hugs the right edge, so the neighbour
    // corners that touch the next bubble are the right-hand ones.
    let (top, bottom) = match group {
        GroupPosition::Single => (big, big),
        GroupPosition::First => (big, small),
        GroupPosition::Middle => (small, small),
        GroupPosition::Last => (small, big),
    };
    if towards_right {
        CornerRadius {
            nw: big,
            ne: top,
            sw: big,
            se: bottom,
        }
    } else {
        CornerRadius {
            nw: top,
            ne: big,
            sw: bottom,
            se: big,
        }
    }
}

/// Phosphor glyphs live in the icon family; anything else (an emoji, a count)
/// uses the text family.
fn chip_font(t: &Tokens, text: &str) -> egui::FontId {
    let icon = text
        .chars()
        .next()
        .is_some_and(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
    if icon {
        icons::font(t.typography.label)
    } else {
        egui::FontId::new(t.typography.label, egui::FontFamily::Proportional)
    }
}

fn chip_width(ui: &Ui, t: &Tokens, text: &str) -> f32 {
    let font = chip_font(t, text);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, crate::tokens::TEXTURE_TINT);
    (galley.size().x + t.spacing.s2 * 2.0).max(t.studio.kit.reaction_height)
}

fn draw_reactions(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    reactions: &BubbleReactions,
    bubble: Rect,
) -> Option<usize> {
    let h = t.studio.kit.reaction_height;
    let overlap = t.studio.kit.reaction_overlap;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let end = reactions.align.unwrap_or(MessageAlign::End) == MessageAlign::End;
    let right = end != rtl;
    let gap = t.spacing.s1;
    let widths: Vec<f32> = reactions
        .items
        .iter()
        .map(|r| match r {
            Reaction::Passive { glyph, .. } => chip_width(ui, t, glyph),
            Reaction::Button { glyph, .. } => chip_width(ui, t, glyph),
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    let top = match reactions.side {
        ReactionSide::Bottom => bubble.bottom() - overlap,
        ReactionSide::Top => bubble.top() - h + overlap,
    };
    let inset = t.spacing.s3;
    let mut x = if right {
        bubble.right() - inset - total
    } else {
        bubble.left() + inset
    };
    let all_passive = reactions
        .items
        .iter()
        .all(|r| matches!(r, Reaction::Passive { .. }));
    let group_rect = Rect::from_min_size(egui::pos2(x, top), vec2(total, h));
    if all_passive && !reactions.items.is_empty() {
        let labels = StudioLabels::get(ui.ctx());
        let group = ui.interact(group_rect, id.with("reactions"), Sense::hover());
        let label = reactions.label.clone().unwrap_or_else(|| {
            reactions
                .items
                .iter()
                .filter_map(|r| match r {
                    Reaction::Passive { glyph, name } => {
                        Some(name.as_deref().unwrap_or(glyph.as_str()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" ")
        });
        crate::a11y::describe(
            &group,
            Role::List,
            &fill(&labels.reactions, &[("list", &label)]),
        );
    }
    let mut clicked = None;
    for (i, (item, w)) in reactions.items.iter().zip(&widths).enumerate() {
        let rect = Rect::from_min_size(egui::pos2(x, top), vec2(*w, h));
        x += w + gap;
        let (text, name, passive_name) = match item {
            Reaction::Passive { glyph, name } => {
                (glyph.as_str(), None, name.as_deref().unwrap_or(glyph))
            }
            Reaction::Button { glyph, name } => (glyph.as_str(), Some(name.as_str()), ""),
        };
        let response = name.map(|_| ui.interact(rect, id.with(("reaction", i)), Sense::click()));
        if name.is_none() {
            // A passive chip is still read: a list item with its own name.
            let chip = ui.interact(rect, id.with(("reaction", i)), Sense::hover());
            crate::a11y::describe(&chip, Role::ListItem, passive_name);
        }
        let hv = response
            .as_ref()
            .map_or(0.0, |r| crate::motion::hover(ui, r.id, r.hovered()));
        let fill = lerp_color(t.colors.card, t.colors.card_hover, hv);
        ui.painter().rect_filled(rect, t.radius.full, fill);
        ui.painter().rect_stroke(
            rect,
            t.radius.full,
            Stroke::new(
                t.sizes.stroke,
                if response.is_some() {
                    t.colors.border
                } else {
                    t.colors.surface_edge()
                },
            ),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            chip_font(t, text),
            t.colors.foreground,
        );
        if let (Some(r), Some(name)) = (response, name) {
            crate::a11y::button(&r, name);
            if crate::focus::is_focus_visible(ui, &r) {
                crate::focus::paint_ring(ui, rect, CornerRadius::same(t.radius.full as u8));
            }
            if r.clicked() {
                clicked = Some(i);
            }
        }
    }
    clicked
}

/// Draw a conversation surface in one of seven variants: aligned to either
/// edge, optionally a button or a link, optionally collapsible, optionally
/// carrying reactions. Put it inside [`message`](super::message) for the row
/// layout (avatar, header, footer). Under right-to-left direction the
/// alignment mirrors.
///
/// # Keyboard
///
/// A button or link bubble is one Tab stop that Enter and Space activate
/// (WAI-ARIA Button and Link patterns), and shows a focus ring. A link opens
/// its URL in a new tab. A collapsed bubble's own controls are skipped by Tab
/// until it is expanded with the "Show more" link. Button reactions are
/// buttons too.
///
/// # Accessibility
///
/// A plain bubble adds no accessibility node of its own: its text is the
/// content. A button bubble is a `Role::Button` named by the `name` you pass;
/// a link bubble is a `Role::Link` named "`name` (opens in a new tab)". The
/// "Show more" and "Show less" link is named by its text and reports
/// `expanded`. Passive reactions read as a named `Role::List` of
/// `Role::ListItem`s, and button reactions as buttons.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let out = bubble(
///     ui,
///     &t,
///     "greeting",
///     BubbleOptions::new().variant(BubbleVariant::Secondary).expandable(3),
///     |ui| ui.label("Hello"),
/// );
/// assert!(!out.response.clicked());
/// # });
/// ```
pub fn bubble<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: BubbleOptions,
    body: impl FnOnce(&mut Ui) -> R,
) -> BubbleResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    let rtl = crate::theme::is_rtl(ui.ctx());
    // Inside a `message` the bubble takes the message's edge, unless it was
    // told its own.
    let align = opts
        .align
        .unwrap_or_else(|| super::message::inherited_align(ui));
    let towards_right = (align == MessageAlign::End) != rtl;
    let paint = paint_for(t, &opts);
    let ghost = opts.variant == BubbleVariant::Ghost;
    let fraction = opts.fraction.unwrap_or(t.studio.kit.bubble_max_fraction);
    let max_w = if ghost && opts.fraction.is_none() {
        ui.available_width()
    } else {
        ui.available_width() * fraction
    };
    let margin = if ghost {
        egui::Margin::ZERO
    } else {
        egui::Margin::symmetric(t.spacing.s4 as i8, t.spacing.s3 as i8)
    };
    let side_layout = Layout::top_down(if towards_right {
        Align::Max
    } else {
        Align::Min
    });
    let reactions = opts.reactions.clone();
    let top_reserve = reactions
        .as_ref()
        .filter(|r| r.side == ReactionSide::Top)
        .map_or(0.0, |_| {
            t.studio.kit.reaction_height - t.studio.kit.reaction_overlap
        });
    let bottom_reserve = reactions
        .as_ref()
        .filter(|r| r.side == ReactionSide::Bottom)
        .map_or(0.0, |_| {
            t.studio.kit.reaction_height - t.studio.kit.reaction_overlap
        });
    let hug_id = id.with("hugged_width");
    let hugged: Option<f32> = ui.ctx().data(|d| d.get_temp(hug_id));
    let mut inner = None;
    let mut expanded_state = None;
    let mut surface = None;
    let interactive = !matches!(opts.interaction, Interaction::None);
    let mut reaction_clicked = None;
    ui.with_layout(side_layout, |ui| {
        ui.add_space(top_reserve);
        let frame = egui::Frame::new()
            .fill(paint.fill)
            .stroke(paint.stroke)
            .corner_radius(rounding(t, opts.group, towards_right))
            .inner_margin(margin);
        // A right-to-left row shrinks the frame to its content, anchored at
        // the right edge; a top-down layout would stretch it.
        let row = if towards_right {
            Layout::right_to_left(Align::Min)
        } else {
            Layout::left_to_right(Align::Min)
        };
        let out = ui
            .with_layout(row, |ui| {
                ui.scope(|ui| {
                    ui.set_max_width(max_w);
                    frame.show(ui, |ui| {
                        ui.visuals_mut().override_text_color = Some(paint.ink);
                        // A scope hugs its content; `with_layout` would claim
                        // the whole `max_w` and leave an empty tail. A column
                        // grows from its start edge, so under an end-aligned
                        // frame it has to begin one body-width before the end:
                        // the width it hugged last frame says how far.
                        let vertical = crate::theme::vertical(ui.ctx());
                        let avail = ui.available_rect_before_wrap();
                        let area = match hugged {
                            Some(w) if align == MessageAlign::End => {
                                let shift = (avail.width() - w).max(0.0);
                                avail.translate(vec2(if rtl { -shift } else { shift }, 0.0))
                            }
                            _ => avail,
                        };
                        let body_scope = ui.scope_builder(
                            egui::UiBuilder::new().layout(vertical).max_rect(area),
                            |ui| {
                                if opts.variant == BubbleVariant::Destructive {
                                    let row = crate::theme::horizontal(ui.ctx(), Align::Min);
                                    ui.scope_builder(UiBuilder::new().layout(row), |ui| {
                                        ui.label(icons::icon(
                                            icons::ph::WARNING_CIRCLE,
                                            t.typography.body,
                                            paint.ink,
                                        ));
                                        let column = crate::theme::vertical(ui.ctx());
                                        ui.scope_builder(UiBuilder::new().layout(column), |ui| {
                                            inner = Some(expandable_body(
                                                ui,
                                                t,
                                                id,
                                                opts.expandable,
                                                &mut expanded_state,
                                                body,
                                            ));
                                        });
                                    });
                                } else {
                                    inner = Some(expandable_body(
                                        ui,
                                        t,
                                        id,
                                        opts.expandable,
                                        &mut expanded_state,
                                        body,
                                    ));
                                }
                            },
                        );
                        let width = body_scope.response.rect.width();
                        if hugged.is_none_or(|w| (w - width).abs() > 0.5) {
                            ui.ctx().data_mut(|d| d.insert_temp(hug_id, width));
                            ui.ctx().request_repaint();
                        }
                    })
                })
            })
            .inner;
        let rect = out.inner.response.rect;
        let sense = if interactive {
            Sense::click()
        } else {
            Sense::hover()
        };
        // Registered after the content, so a click lands on the bubble.
        let mut response = ui.interact(rect, id.with("surface"), sense);
        if interactive {
            let hv = crate::motion::hover(ui, response.id, response.hovered());
            if hv > 0.0 {
                ui.painter().rect_filled(
                    rect,
                    rounding(t, opts.group, towards_right),
                    t.colors.row_hover.gamma_multiply(hv),
                );
            }
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if crate::focus::is_focus_visible(ui, &response) {
                crate::focus::paint_ring(ui, rect, rounding(t, opts.group, towards_right));
            }
        }
        match &opts.interaction {
            Interaction::None => {}
            Interaction::Button(name) => crate::a11y::button(&response, name),
            Interaction::Link { url, name } => {
                let labels = StudioLabels::get(ui.ctx());
                crate::a11y::link(
                    &response,
                    &fill(&labels.opens_in_new_tab, &[("name", name)]),
                );
                if response.clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            }
        }
        if let Some(tip) = &opts.tooltip {
            response = response.on_hover_text(tip);
        }
        if let Some(reactions) = &reactions {
            reaction_clicked = draw_reactions(ui, t, id, reactions, rect);
        }
        ui.add_space(bottom_reserve);
        surface = Some(response);
    });
    BubbleResponse {
        inner: inner.expect("the bubble body always runs"),
        response: surface.expect("the bubble surface always exists"),
        expanded: expanded_state,
        reaction_clicked,
    }
}

fn expandable_body<R>(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    rows: Option<usize>,
    state: &mut Option<bool>,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let Some(rows) = rows else {
        return body(ui);
    };
    let open_id = id.with("expanded");
    let open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(open_id))
        .unwrap_or(false);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let row_h = ui.fonts_mut(|f| f.row_height(&font));
    let limit = row_h * rows as f32 + ui.spacing().item_spacing.y * rows.saturating_sub(1) as f32;
    let top = ui.cursor().min;
    let width = ui.available_width();
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(top, vec2(width, f32::INFINITY)))
            .layout(crate::theme::vertical(ui.ctx())),
    );
    if !open {
        child.set_clip_rect(Rect::from_min_size(top, vec2(width, limit)).intersect(ui.clip_rect()));
    }
    // A collapsed body is reachable only through the toggle: its controls
    // are off the Tab order (egui offers focus to a widget the moment it is
    // created, so it has to be decided before the body runs) and what lies
    // wholly under the clip leaves the accessibility tree below. The last
    // frame says whether the body overflows.
    let truncates_key = open_id.with("truncates");
    let was_truncated = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(truncates_key))
        .unwrap_or(false);
    if !open && was_truncated {
        child.disable();
        // Off the Tab order, not greyed out: the text still reads as text.
        child.set_opacity(1.0);
    }
    let layer = child.layer_id();
    let before = ui
        .ctx()
        .viewport(|v| v.this_pass.widgets.get_layer(layer).count());
    let out = body(&mut child);
    let full = child.min_rect().height();
    let truncates = full > limit + 0.5;
    let shown = if open || !truncates { full } else { limit };
    ui.ctx()
        .data_mut(|d| d.insert_temp(truncates_key, truncates));
    ui.allocate_rect(Rect::from_min_size(top, vec2(width, shown)), Sense::hover());
    if truncates {
        let labels = StudioLabels::get(ui.ctx());
        let label = if open {
            &labels.show_less
        } else {
            &labels.show_more
        };
        if !open {
            let cut = top.y + limit;
            let hidden: Vec<Id> = ui.ctx().viewport(|v| {
                v.this_pass
                    .widgets
                    .get_layer(layer)
                    .skip(before)
                    .filter(|w| w.rect.min.y >= cut)
                    .map(|w| w.id)
                    .collect()
            });
            for id in &hidden {
                crate::a11y::node_by_id(ui.ctx(), *id, |n| n.set_hidden());
            }
        }
        ui.add_space(t.spacing.s1);
        let r = crate::components::link(ui, t, label);
        crate::a11y::button(&r, label);
        crate::a11y::expanded(&r, open);
        if r.clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(open_id, !open));
        }
        *state = Some(open);
    }
    out
}

/// A run of bubbles from one sender. Create it with [`bubble_group`].
pub struct BubbleGroup<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: Id,
    count: usize,
    index: usize,
}

impl BubbleGroup<'_> {
    /// Add the next bubble. Its corners follow its place in the run.
    pub fn bubble<R>(
        &mut self,
        opts: BubbleOptions,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> BubbleResponse<R> {
        let position = match (self.index, self.count) {
            (_, 0 | 1) => GroupPosition::Single,
            (0, _) => GroupPosition::First,
            (i, n) if i + 1 == n => GroupPosition::Last,
            _ => GroupPosition::Middle,
        };
        let out = bubble(
            self.ui,
            self.t,
            self.id.with(self.index),
            opts.group_position(position),
            body,
        );
        self.index += 1;
        out
    }
}

/// Stack `count` consecutive bubbles from one sender with a tight gap and
/// squared inner corners. Add exactly `count` bubbles through the closure's
/// [`BubbleGroup`]; it numbers them to pick each bubble's corners.
///
/// ```
/// # use tokito_ui::{studio::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// bubble_group(ui, &t, "run", 2, |group| {
///     group.bubble(BubbleOptions::new().variant(BubbleVariant::Secondary), |ui| {
///         ui.label("Checked the rail.");
///     });
///     group.bubble(BubbleOptions::new().variant(BubbleVariant::Secondary), |ui| {
///         ui.label("It holds 2 A.");
///     });
/// });
/// # });
/// ```
pub fn bubble_group<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    count: usize,
    add: impl FnOnce(&mut BubbleGroup<'_>) -> R,
) -> R {
    let id = ui.make_persistent_id(id_salt);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = t.spacing.half;
        let mut group = BubbleGroup {
            ui,
            t,
            id,
            count,
            index: 0,
        };
        add(&mut group)
    })
    .inner
}
