use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Rect, Response, Sense, TextStyle, Ui};
use std::hash::Hash;

/// Height of one [`tree_row`].
pub const TREE_ROW_HEIGHT: f32 = crate::tokens::metrics::TREE_ROW_HEIGHT;

/// Indent per nesting level of a [`tree_row`].
pub const TREE_INDENT: f32 = crate::tokens::metrics::TREE_INDENT;

/// Deepest level a [`tree_row`] still indents; deeper rows line up with it,
/// so a deep tree never pushes its labels out of a narrow sidebar.
const MAX_INDENT_LEVELS: usize = 8;

/// What one [`tree_row`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct TreeRowView<'a> {
    /// 0 for a top-level row.
    pub depth: usize,
    pub glyph: &'a str,
    pub label: &'a str,
    /// `Some(open)` draws a disclosure caret; `None` (a leaf) leaves its
    /// space empty so labels stay aligned.
    pub expanded: Option<bool>,
    pub selected: bool,
}

impl<'a> TreeRowView<'a> {
    /// Start with an unselected leaf at the root of the tree.
    pub fn new(glyph: &'a str, label: &'a str) -> Self {
        Self {
            depth: 0,
            glyph,
            label,
            expanded: None,
            selected: false,
        }
    }
}

/// A [`tree_row`]'s clicks: the row itself, and the caret apart from it.
#[must_use]
pub struct TreeRowResponse {
    pub response: Response,
    /// The caret was clicked: open or close the row, don't select it.
    pub toggled: bool,
}

/// One row of a nested tree (a sidebar of folders): indent, caret, glyph and
/// an elided label. Hover eases in `card_hover`; selected uses
/// `accent_soft`, like [`crate::components::list_row`].
pub fn tree_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &TreeRowView<'_>,
) -> TreeRowResponse {
    let id = ui.make_persistent_id(id_source);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    crate::a11y::describe(&response, egui::Role::TreeItem, view.label);
    crate::a11y::selected(&response, view.selected);
    crate::focus::ring(ui, &response);
    let indent = t.spacing.s2 + TREE_INDENT * view.depth.min(MAX_INDENT_LEVELS) as f32;
    let caret_rect = Rect::from_min_size(
        pos2(rect.left() + indent, rect.top()),
        crate::focus::target(t, vec2(t.sizes.icon_md, rect.height())),
    );
    // Registered after the row, so it wins the click where they overlap.
    let caret = view
        .expanded
        .map(|_| ui.interact(caret_rect, id.with("caret"), Sense::click()));
    let hv = crate::motion::hover(ui, id, response.hovered());
    let bg = if view.selected {
        t.colors.primary_soft
    } else {
        t.colors.card_hover.gamma_multiply(hv)
    };
    let painter = ui.painter_at(rect);
    if bg.a() > 0 {
        painter.rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    if let (Some(open), Some(caret)) = (view.expanded, &caret) {
        crate::a11y::expanded(&response, open);
        crate::a11y::describe(caret, egui::Role::DisclosureTriangle, view.label);
        crate::a11y::expanded(caret, open);
        crate::focus::ring(ui, caret);
        let ink = lerp_color(
            t.colors.muted_foreground,
            t.colors.foreground,
            crate::motion::hover(ui, caret.id, caret.hovered()),
        );
        painter.text(
            caret_rect.center(),
            egui::Align2::CENTER_CENTER,
            if open {
                icons::ph::CARET_DOWN
            } else {
                icons::ph::CARET_RIGHT
            },
            icons::font(t.typography.caption),
            ink,
        );
    }
    let ink = if view.selected {
        t.colors.foreground
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };
    let glyph_x = caret_rect.right() + t.spacing.half;
    painter.text(
        pos2(glyph_x + (t.spacing.s2 - t.sizes.stroke), rect.center().y),
        egui::Align2::CENTER_CENTER,
        view.glyph,
        icons::font(t.sizes.icon_base),
        ink,
    );
    let label_x = glyph_x + t.spacing.s3_5 + t.spacing.s2;
    let galley = crate::components::elided(
        ui,
        view.label,
        TextStyle::Body.resolve(ui.style()),
        ink,
        rect.right() - t.spacing.s2 - label_x,
    );
    painter.galley(
        pos2(label_x, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    let toggled = caret.as_ref().is_some_and(Response::clicked)
        || (response.has_focus()
            && view.expanded.is_some_and(|open| {
                let left = open != crate::theme::is_rtl(ui.ctx());
                ui.input_mut(|i| {
                    i.consume_key(
                        egui::Modifiers::NONE,
                        if left {
                            egui::Key::ArrowLeft
                        } else {
                            egui::Key::ArrowRight
                        },
                    )
                })
            }));
    if toggled || response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    TreeRowResponse {
        response: response.on_hover_text(view.label),
        toggled,
    }
}
