use super::{common, DataDensity, DataSelection, DataStatus};
use crate::tokens::Tokens;
use crate::{a11y, keyboard, theme};
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Rect, Response, Sense, TextStyle, Ui};
use egui::{Id, Key, Role};
use std::collections::HashSet;
use std::hash::Hash;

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
/// `primary_soft`, like [`crate::components::list_row`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let _=tree_row(ui,&t,"src",&TreeRowView::new(ph::FOLDER_SIMPLE,"Source"));
/// # });
/// ```
pub fn tree_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &TreeRowView<'_>,
) -> TreeRowResponse {
    row(
        ui,
        t,
        ui.make_persistent_id(id_source),
        view,
        t.sizes.tree_row_height,
        true,
    )
}
fn row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    view: &TreeRowView<'_>,
    height: f32,
    tab_stop: bool,
) -> TreeRowResponse {
    let rtl = theme::is_rtl(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), height.max(t.sizes.target_size)),
        Sense::hover(),
    );
    let response = ui.interact(
        rect,
        id,
        if tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        },
    );
    a11y::node(&response, |n| n.set_level(view.depth));
    crate::a11y::describe(&response, egui::Role::TreeItem, view.label);
    crate::a11y::selected(&response, view.selected);
    crate::focus::ring(ui, &response);
    let indent = (t.spacing.s2 + t.sizes.tree_indent * view.depth.min(MAX_INDENT_LEVELS) as f32)
        .min((rect.width() - t.sizes.target_size * 3.).max(0.));
    let caret_rect = Rect::from_min_size(
        pos2(
            if rtl {
                rect.right() - indent - t.sizes.target_size
            } else {
                rect.left() + indent
            },
            rect.top(),
        ),
        crate::focus::target(t, vec2(t.sizes.icon_md, rect.height())),
    );
    // Registered after the row, so it wins the click where they overlap.
    let caret = view
        .expanded
        .map(|_| ui.interact(caret_rect, id.with("caret"), Sense::CLICK));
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
        crate::a11y::describe(
            caret,
            egui::Role::DisclosureTriangle,
            &format!("Toggle {}", view.label),
        );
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
                theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT)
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
    let glyph_x = rect.left() + indent + caret_rect.width() + t.spacing.half;
    let mirror = |x| {
        if rtl {
            rect.left() + rect.right() - x
        } else {
            x
        }
    };
    painter.text(
        pos2(
            mirror(glyph_x + (t.spacing.s2 - t.sizes.stroke)),
            rect.center().y,
        ),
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
        pos2(
            if rtl {
                mirror(label_x) - galley.size().x
            } else {
                label_x
            },
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        ink,
    );
    let toggled = caret.as_ref().is_some_and(Response::clicked)
        || (tab_stop
            && response.has_focus()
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

#[must_use]
#[non_exhaustive]
pub struct TreeNode<'a> {
    id: Id,
    label: &'a str,
    glyph: &'a str,
    children: &'a [TreeNode<'a>],
    disabled: bool,
}
impl<'a> TreeNode<'a> {
    pub fn new(id: Id, label: &'a str) -> Self {
        Self {
            id,
            label,
            glyph: "",
            children: &[],
            disabled: false,
        }
    }
    setters!(glyph: &'a str, children: &'a [TreeNode<'a>], disabled: bool);
}
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct TreeState {
    pub expanded: HashSet<Id>,
    pub selected: HashSet<Id>,
    pub active: Option<Id>,
    anchor: Option<Id>,
}
#[must_use]
#[non_exhaustive]
pub struct TreeOptions<'a> {
    name: &'a str,
    selection: DataSelection,
    density: DataDensity,
    status: DataStatus<'a>,
    max_height: f32,
}
impl<'a> TreeOptions<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            selection: DataSelection::Single,
            density: DataDensity::Default,
            status: DataStatus::Ready,
            max_height: f32::INFINITY,
        }
    }
    setters!(
        selection: DataSelection,
        density: DataDensity,
        status: DataStatus<'a>,
        max_height: f32,
    );
}
#[must_use]
pub struct TreeResponse {
    pub response: Response,
    pub activated: Option<Id>,
    pub toggled: Option<Id>,
    pub selection_changed: bool,
    pub rows: Vec<(Id, Response)>,
}
struct Entry<'a> {
    node: &'a TreeNode<'a>,
    parent: Option<Id>,
    depth: usize,
    pos: usize,
}
fn flatten<'a>(roots: &'a [TreeNode<'a>], expanded: &HashSet<Id>) -> Vec<Entry<'a>> {
    let mut out = Vec::new();
    let mut pending = vec![(roots, None, 0, 0)];
    while let Some((siblings, parent, depth, pos)) = pending.pop() {
        if let Some(node) = siblings.get(pos) {
            pending.push((siblings, parent, depth, pos + 1));
            out.push(Entry {
                node,
                parent,
                depth,
                pos,
            });
            if expanded.contains(&node.id) {
                pending.push((node.children, Some(node.id), depth + 1, 0));
            }
        }
    }
    out
}
// A visible window can begin below an off-screen branch. Recreate its
// accessibility path without measuring, painting or allocating the hidden rows.
fn child_group(ui: &mut Ui, owner: Id, entry: &Entry<'_>) {
    let parent = owner.with(entry.node.id);
    let group = ui.new_child(a11y::parent(
        egui::UiBuilder::new()
            .scope_id(parent.with("children"))
            .accessibility_role(Role::Group),
        parent,
    ));
    a11y::node_by_id(ui.ctx(), group.unique_id(), |n| {
        n.set_size_of_set(entry.node.children.len())
    });
}
fn parent_id(owner: Id, entry: &Entry<'_>) -> Id {
    entry
        .parent
        .map_or(owner, |key| owner.with(key).with("children"))
}
fn restore_path(ui: &mut Ui, owner: Id, visible: &[Entry<'_>], start: usize) {
    let mut parent = visible.get(start).and_then(|e| e.parent);
    let mut path = Vec::new();
    for entry in visible[..start].iter().rev() {
        if parent.is_none() {
            break;
        }
        if parent == Some(entry.node.id) {
            path.push(entry);
            parent = entry.parent;
        }
    }
    for entry in path.into_iter().rev() {
        let branch = ui.new_child(a11y::parent(
            egui::UiBuilder::new()
                .scope_id(owner.with(entry.node.id))
                .accessibility_role(Role::TreeItem),
            parent_id(owner, entry),
        ));
        a11y::node_by_id(ui.ctx(), branch.unique_id(), |n| {
            n.set_label(entry.node.label);
            n.set_level(entry.depth);
            n.set_position_in_set(entry.pos);
            n.set_expanded(true);
        });
        child_group(ui, owner, entry);
    }
}

// Only needed when the host hides the active row between frames. Carry the
// nearest enabled, visible parent down the hidden subtree without recursion.
fn visible_ancestor(roots: &[TreeNode<'_>], expanded: &HashSet<Id>, active: Id) -> Option<Id> {
    let mut pending = vec![(roots, true, None)];
    while let Some((nodes, visible, ancestor)) = pending.pop() {
        for node in nodes {
            if node.id == active {
                return ancestor;
            }
            if !node.children.is_empty() {
                let parent = if visible && !node.disabled {
                    Some(node.id)
                } else {
                    ancestor
                };
                pending.push((
                    node.children,
                    visible && expanded.contains(&node.id),
                    parent,
                ));
            }
        }
    }
    None
}

/// A virtualized hierarchy with independent disclosure, focus and selection.
/// Arrows traverse enabled items, typing searches and `*` opens siblings.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t=tokito_ui::theme::tokens(ui.ctx());
/// let roots=[TreeNode::new(egui::Id::unique("src"),"Source")];
/// let _=tree_view(ui,&t,"files",&roots,&mut TreeState::default(),TreeOptions::new("Files"));
/// # });
/// ```
pub fn tree_view(
    ui: &mut Ui,
    t: &Tokens,
    id: impl Hash + std::fmt::Debug,
    roots: &[TreeNode<'_>],
    state: &mut TreeState,
    opts: TreeOptions<'_>,
) -> TreeResponse {
    let id = ui.make_persistent_id(id);
    let ctx = ui.ctx().clone();
    let visible = flatten(roots, &state.expanded);
    let enabled: Vec<_> = visible.iter().filter(|e| !e.node.disabled).collect();
    let keys: Vec<_> = enabled.iter().map(|e| e.node.id).collect();
    let labels: Vec<_> = enabled.iter().map(|e| e.node.label).collect();
    let prev = state.selected.clone();
    let mut rows = Vec::new();
    let mut toggled = None;
    let mut activated = None;
    let mut moved = false;
    let mut selection = None;
    let height = opts.density.height(t);
    let viewport = opts.max_height.min(ui.available_height()).max(height);
    let mut index = state
        .active
        .and_then(|active| {
            keys.iter().position(|k| *k == active).or_else(|| {
                moved = true;
                let ancestor = visible_ancestor(roots, &state.expanded, active)?;
                keys.iter().position(|k| *k == ancestor)
            })
        })
        .unwrap_or(0);
    state.active = keys.get(index).copied();
    let shift = ctx.input(|i| i.modifiers.shift);
    let ready = opts.status == DataStatus::Ready;
    if let Some(item) = enabled.get(index).filter(|_| {
        ready && ui.is_enabled() && ctx.memory(|m| m.has_focus(id)) && !keyboard::composing(&ctx)
    }) {
        let rtl = theme::is_rtl(&ctx);
        let node = item.node;
        let expanded = state.expanded.contains(&node.id);
        if let Some(i) = keyboard::Roving::new(keyboard::Axis::Vertical)
            .wrap(false)
            .page_size((viewport / height) as usize)
            .navigate_labels(&ctx, id, &labels, index)
        {
            index = i;
            moved = true;
        } else {
            ctx.input_mut(|input| {
                let mods = input.modifiers;
                let mut take = |k| input.consume_key(mods, k);
                if take(if rtl { Key::ArrowLeft } else { Key::ArrowRight }) {
                    if !expanded && !node.children.is_empty() {
                        toggled = Some(node.id)
                    } else if let Some(i) = enabled.iter().position(|e| e.parent == Some(node.id)) {
                        index = i;
                        moved = true;
                    }
                } else if take(if rtl { Key::ArrowRight } else { Key::ArrowLeft }) {
                    if expanded && !node.children.is_empty() {
                        toggled = Some(node.id)
                    } else if let Some(i) = keys.iter().position(|k| Some(*k) == item.parent) {
                        index = i;
                        moved = true;
                    }
                } else if take(Key::Enter) {
                    activated = Some(node.id);
                } else if take(Key::Space) {
                    selection = Some(node.id);
                } else if mods.command && take(Key::A) && opts.selection == DataSelection::Multiple
                {
                    state.selected.extend(&keys);
                } else if input
                    .events
                    .iter()
                    .any(|e| matches!(e,egui::Event::Text(s) if s=="*"))
                {
                    state.expanded.extend(
                        enabled
                            .iter()
                            .filter(|e| e.parent == item.parent && !e.node.children.is_empty())
                            .map(|e| e.node.id),
                    );
                }
            });
        }
        if moved || toggled.is_some() {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        if shift && moved {
            state.anchor.get_or_insert(node.id);
            selection = Some(keys[index]);
        }
        state.active = Some(keys[index]);
    }
    let response = ui
        .scope_builder(
            egui::UiBuilder::new()
                .scope_id(id)
                .sense(if ready && !keys.is_empty() {
                    Sense::focusable_noninteractive()
                } else {
                    Sense::hover()
                })
                .accessibility_role(Role::Tree),
            |ui| {
                a11y::set_name(&ctx, id, opts.name);
                a11y::node_by_id(&ctx, id, |n| {
                    n.set_size_of_set(roots.len());
                    if opts.selection == DataSelection::Multiple {
                        n.set_multiselectable();
                    }
                });
                if opts.status.show(ui, t, visible.is_empty()) {
                    return;
                }
                let mut area = egui::ScrollArea::vertical()
                    .max_height(viewport)
                    .auto_shrink([false, true])
                    .id_salt(id.with("rows"));
                if moved {
                    if let Some(i) = visible.iter().position(|e| Some(e.node.id) == state.active) {
                        area = area.vertical_scroll_offset(
                            ((i as f32 + 0.5) * height - viewport * 0.5)
                                .clamp(0., (visible.len() as f32 * height - viewport).max(0.)),
                        );
                    }
                }
                ui.spacing_mut().item_spacing.y = 0.;
                area.show_rows(ui, height, visible.len(), |ui, range| {
                    restore_path(ui, id, &visible, range.start);
                    for entry in &visible[range] {
                        let node = entry.node;
                        let key = node.id;
                        let mut view = TreeRowView::new(node.glyph, node.label);
                        view.depth = entry.depth;
                        view.selected = state.selected.contains(&key);
                        view.expanded =
                            (!node.children.is_empty()).then(|| state.expanded.contains(&key));
                        let TreeRowResponse {
                            response: r,
                            toggled: caret,
                        } = ui
                            .scope_builder(
                                a11y::parent(
                                    egui::UiBuilder::new().id_salt(key),
                                    parent_id(id, entry),
                                ),
                                |ui| {
                                    if node.disabled {
                                        ui.disable();
                                    }
                                    row(ui, t, id.with(key), &view, height, false)
                                },
                            )
                            .inner;
                        a11y::node(&r, |n| {
                            n.set_position_in_set(entry.pos);
                        });
                        if view.expanded == Some(true) {
                            child_group(ui, id, entry);
                        }
                        if node.disabled {
                            a11y::disabled(&r);
                        }
                        if r.clicked() || caret {
                            state.active = Some(key);
                            ctx.memory_mut(|m| m.request_focus(id));
                            if caret {
                                toggled = Some(key)
                            } else {
                                selection = Some(key);
                                if r.double_clicked() {
                                    activated = Some(key);
                                }
                            }
                        }
                        if state.active == Some(key) {
                            a11y::set_active_descendant(&ctx, id, r.id);
                            if ctx.memory(|m| m.has_focus(id)) {
                                crate::focus::paint_ring(
                                    ui,
                                    r.rect.shrink(t.sizes.ring_width + t.sizes.ring_offset),
                                    t.radius.rounding_sm(),
                                );
                            }
                        }
                        rows.push((key, r));
                    }
                });
            },
        )
        .response;
    if let Some(key) = toggled {
        if !state.expanded.insert(key) {
            state.expanded.remove(&key);
            state.active = Some(key);
        }
    }
    if let Some(key) = selection {
        common::select(
            &keys,
            &mut state.selected,
            &mut state.anchor,
            opts.selection,
            key,
            shift,
        );
    }
    opts.status.describe(&response);
    TreeResponse {
        response,
        activated,
        toggled,
        selection_changed: prev != state.selected,
        rows,
    }
}
