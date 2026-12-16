//! The surface every menu draws in: a floating menu frame placed against an
//! anchor, with the menu role, width rules and the menu's keyboard state.
use super::engine::floating::{Floating, FloatingOutput};
use super::engine::{surface_frame, DismissReason, MatchWidth, Open, Placed, Placement, Surface};
use super::menu::{begin, menu_end, MenuOptions};
use super::popup::menu_inner_width;
use crate::Tokens;
use egui::{Context, Frame, Id, Ui};

/// How wide a menu is.
///
/// ```
/// use tokito_ui::components::MenuWidth;
/// assert_eq!(MenuWidth::default(), MenuWidth::Auto);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum MenuWidth {
    /// At least `sizes.menu_width`, wider when a row needs it, up to
    /// `sizes.menu_max_width`.
    #[default]
    Auto,
    /// This width in all, frame included.
    Px(f32),
    /// As wide as the trigger.
    MatchAnchor,
}

/// What a menu did in one pass.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::DropdownMenu;
/// let t = tokito_ui::Tokens::dark();
/// let trigger = ui.button("Menu");
/// let out = DropdownMenu::new("menu").show(&trigger, &t, |m| m.label("Hello"));
/// assert!(!out.open);
/// # });
/// ```
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct MenuResponse<R> {
    /// What the content returned, while the menu is showing.
    pub inner: Option<R>,
    /// Whether the menu is open after this pass.
    pub open: bool,
    /// Opened during this pass.
    pub opened: bool,
    /// Why it closed during this pass.
    pub closed: Option<DismissReason>,
}

/// The size, placement and behaviour of one menu surface.
pub(super) struct Style {
    pub width: MenuWidth,
    /// The least outer width of an [`MenuWidth::Auto`] menu.
    pub min_width: f32,
    /// A click on a row closes the menu.
    pub close_on_click: bool,
    pub modal: bool,
    pub name: Option<String>,
    /// The pointer focuses rows it moves over (the new menus; the legacy
    /// `popup_menu` keeps its plain hover).
    pub hover_focus: bool,
    pub trigger: Option<Id>,
    /// After a row is chosen, put focus back on the trigger. The surface
    /// engine does it in the closing pass, but a modal menu's layer still
    /// blocks the trigger then, so it is done again on the next pass.
    pub refocus: bool,
}

/// The frame of every menu surface.
pub(super) fn frame(t: &Tokens) -> Frame {
    surface_frame(t, Surface::Menu)
}

/// Draw `floating` as a menu. `content` runs inside the menu frame with
/// the menu's rows registered for keyboard navigation.
pub(super) fn show<R>(
    floating: Floating,
    ctx: &Context,
    t: &Tokens,
    id: Id,
    style: &Style,
    open: &mut Open<'_>,
    content: impl FnOnce(&mut Ui, &Placed) -> R,
) -> FloatingOutput<R> {
    let refocus_key = id.with("tokito_ui.menu_refocus");
    if style.refocus
        && ctx
            .data_mut(|d| d.remove_temp::<bool>(refocus_key))
            .is_some()
    {
        if let Some(trigger) = style.trigger {
            ctx.memory_mut(|m| m.request_focus(trigger));
        }
    }
    let (min_width, width) = match style.width {
        MenuWidth::Auto => (Some(style.min_width), None),
        MenuWidth::Px(w) => (None, Some(w)),
        MenuWidth::MatchAnchor => (None, None),
    };
    let grow = style.width == MenuWidth::Auto;
    let options = MenuOptions {
        grow,
        close_on_click: style.close_on_click,
        hover_focus: style.hover_focus,
        trigger: style.trigger,
    };
    let inner_w = menu_inner_width(min_width.or(width).unwrap_or(t.sizes.menu_width), t);
    let out = floating
        .role(egui::Role::Menu)
        .name(style.name.clone())
        .modal(style.modal)
        .close_reason(DismissReason::ItemSelected)
        .min_width(min_width)
        .width(width)
        .show(ctx, t, open, |ui, placed| {
            let inner_w = if style.width == MenuWidth::MatchAnchor {
                ui.available_width()
            } else {
                inner_w
            };
            begin(ui, t, id, inner_w, options);
            ui.spacing_mut().item_spacing.y = 0.0;
            let r = content(ui, placed);
            menu_end(ui, t, id, inner_w);
            r
        });
    if style.refocus && out.closed == Some(DismissReason::ItemSelected) {
        ctx.data_mut(|d| d.insert_temp(refocus_key, true));
        ctx.request_repaint();
    }
    out
}

/// The placement a menu opens with unless the caller sets one: below its
/// trigger, aligned to the start edge.
pub(super) fn default_placement(t: &Tokens, width: MenuWidth) -> Placement {
    let p = Placement::below(t).align(super::engine::Align::Start);
    match width {
        MenuWidth::MatchAnchor => p.match_anchor_width(MatchWidth::Exactly),
        _ => p,
    }
}
