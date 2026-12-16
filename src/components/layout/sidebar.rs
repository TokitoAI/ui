use crate::components::layout::collapsing::draw_animated_body;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Align2, Area, Color32, InnerResponse, Key, Layout, Modal, Modifiers, Rect,
    Response, Sense, Stroke, TextStyle, Ui, UiBuilder,
};
use std::hash::Hash;

/// Edge the [`Sidebar`] attaches to (mirrored under RTL).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SidebarSide {
    /// Inline-start edge (left in LTR, right in RTL).
    #[default]
    Left,
    /// Inline-end edge (right in LTR, left in RTL).
    Right,
}

/// Visual framing variant for a [`Sidebar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SidebarVariant {
    /// Docked panel flush against the viewport edge, separated by a border.
    #[default]
    Sidebar,
    /// Floating rounded card with elevation shadow and outer margin.
    Floating,
    /// Sidebar blends with the window background while the main content sits in a rounded card.
    Inset,
}

/// Collapse behaviour of a [`Sidebar`] on desktop widths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SidebarCollapsible {
    /// Collapses completely off-canvas (`0` width).
    #[default]
    Offcanvas,
    /// Collapses into an icon-only rail (`sizes.sidebar_icon_width`) with tooltips.
    Icon,
    /// Always expanded on desktop widths (still uses a modal sheet below the mobile breakpoint).
    None,
}

/// Height density for [`SidebarMenuItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SidebarMenuButtonSize {
    /// Compact (`sizes.control_compact`).
    Sm,
    /// Standard (`sizes.control_sm`..`control_md`).
    #[default]
    Default,
    /// Tall (`sizes.control_tall`).
    Lg,
}

impl SidebarMenuButtonSize {
    fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Sm => t.sizes.control_compact,
            Self::Default => t.sizes.control_md,
            Self::Lg => t.sizes.control_tall,
        }
    }
}

/// Caller-owned open/collapse state for a [`Sidebar`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SidebarState {
    /// Whether the desktop sidebar is expanded.
    pub open: bool,
    /// Whether the narrow-viewport modal sheet is open.
    pub open_mobile: bool,
    /// Updated each frame: `true` when the container width is below the mobile breakpoint.
    pub is_mobile: bool,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self::new(true)
    }
}

impl SidebarState {
    /// Create sidebar state with `default_open` for desktop viewports.
    #[must_use]
    pub fn new(default_open: bool) -> Self {
        Self {
            open: default_open,
            open_mobile: false,
            is_mobile: false,
        }
    }

    /// Toggle the active surface (mobile sheet when narrow, desktop sidebar otherwise).
    pub fn toggle(&mut self) {
        if self.is_mobile {
            self.open_mobile = !self.open_mobile;
        } else {
            self.open = !self.open;
        }
    }

    /// Returns `true` when currently rendered as a desktop icon-only rail.
    #[must_use]
    pub fn is_icon_collapsed(&self, collapsible: SidebarCollapsible) -> bool {
        !self.is_mobile && !self.open && collapsible == SidebarCollapsible::Icon
    }
}

/// Full application sidebar layout with icon-rail collapse, groups, collapsible
/// groups, menus, sub-menus, badges, actions, hover rail, `Ctrl/Cmd+B` shortcut,
/// `Sidebar`/`Floating`/`Inset` variants, RTL mirroring, and narrow-viewport
/// modal sheet.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut state = tokito_ui::components::SidebarState::new(true);
/// let _ = tokito_ui::components::Sidebar::new(ui, "app_sidebar")
///     .collapsible(tokito_ui::components::SidebarCollapsible::Icon)
///     .show(
///         ui,
///         &t,
///         &mut state,
///         |sb| {
///             sb.content(|c| {
///                 c.group(Some("Workspace"), |g| {
///                     g.menu(|m| {
///                         let _ = m.item(
///                             tokito_ui::components::SidebarMenuItem::new("Projects")
///                                 .icon(tokito_ui::icons::ph::FOLDER)
///                                 .active(true),
///                         );
///                     });
///                 });
///             });
///         },
///         |ui, state| {
///             let _ = tokito_ui::components::sidebar_trigger(ui, &t, state);
///             ui.label("Main content");
///         },
///     );
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Sidebar<'a> {
    id: egui::Id,
    side: SidebarSide,
    variant: SidebarVariant,
    collapsible: SidebarCollapsible,
    width: Option<f32>,
    icon_width: Option<f32>,
    mobile_breakpoint: Option<f32>,
    resizable: bool,
    shortcut_enabled: bool,
    accessible_label: &'a str,
}

/// Result returned by [`Sidebar::show`].
#[must_use]
pub struct SidebarResponse<R> {
    /// Sidebar panel or modal response when visible.
    pub sidebar_response: Option<Response>,
    /// Main content area response.
    pub main_response: InnerResponse<R>,
    /// `true` if the sidebar toggled via shortcut or rail this frame.
    pub toggled: bool,
    /// `true` if rendered in narrow-viewport mobile sheet mode this frame.
    pub is_mobile: bool,
}

impl<'a> Sidebar<'a> {
    /// Create a sidebar layout scoped to `ui` with a stable `id_source`.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            side: SidebarSide::default(),
            variant: SidebarVariant::default(),
            collapsible: SidebarCollapsible::default(),
            width: None,
            icon_width: None,
            mobile_breakpoint: None,
            resizable: false,
            shortcut_enabled: true,
            accessible_label: "Sidebar navigation",
        }
    }

    /// Attach to the inline-start (`Left`) or inline-end (`Right`) edge.
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// Select `Sidebar`, `Floating`, or `Inset` visual framing.
    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose `Offcanvas`, `Icon`, or `None` desktop collapse behaviour.
    pub fn collapsible(mut self, mode: SidebarCollapsible) -> Self {
        self.collapsible = mode;
        self
    }

    /// Override expanded width (defaults to `tokens.sizes.sidebar_width`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Override icon-rail width (defaults to `tokens.sizes.sidebar_icon_width`).
    pub fn icon_width(mut self, width: f32) -> Self {
        self.icon_width = Some(width);
        self
    }

    /// Override the viewport width below which the sidebar switches to a modal sheet
    /// (defaults to `tokens.sizes.sidebar_mobile_breakpoint`).
    pub fn mobile_breakpoint(mut self, breakpoint: f32) -> Self {
        self.mobile_breakpoint = Some(breakpoint);
        self
    }

    /// Allow dragging the desktop sidebar border to resize when expanded.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Enable or disable the `Ctrl+B` / `Cmd+B` toggle shortcut (default `true`).
    pub fn shortcut(mut self, enabled: bool) -> Self {
        self.shortcut_enabled = enabled;
        self
    }

    /// Accessible name for the sidebar navigation landmark or mobile dialog.
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = label;
        self
    }

    /// Render the sidebar and main content together.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        state: &mut SidebarState,
        add_sidebar: impl FnOnce(&mut SidebarUi<'_>),
        add_main: impl FnOnce(&mut Ui, &mut SidebarState) -> R,
    ) -> SidebarResponse<R> {
        let avail_w = ui.available_width();
        let mobile_bp = self
            .mobile_breakpoint
            .unwrap_or(t.sizes.sidebar_mobile_breakpoint);
        state.is_mobile = avail_w < mobile_bp;

        let mut toggled = false;
        if self.shortcut_enabled
            && ui.is_enabled()
            && !ui.ctx().text_edit_focused()
            && !crate::keyboard::composing(ui.ctx())
            && (self.collapsible != SidebarCollapsible::None || state.is_mobile)
            && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::B))
        {
            state.toggle();
            toggled = true;
        }

        let rtl = crate::theme::is_rtl(ui.ctx());
        let physical_left = match (self.side, rtl) {
            (SidebarSide::Left, false) | (SidebarSide::Right, true) => true,
            (SidebarSide::Right, false) | (SidebarSide::Left, true) => false,
        };

        let expanded_w = self.width.unwrap_or(t.sizes.sidebar_width);
        let icon_w = self.icon_width.unwrap_or(t.sizes.sidebar_icon_width);
        let mut sidebar_response = None;
        let mut rail_toggled = false;

        let main_response = if state.is_mobile {
            // Mobile-width mode: main occupies full width; sidebar opens as a modal sheet.
            let main_resp = ui
                .scope_builder(UiBuilder::new().id_salt(self.id.with("main")), |ui| {
                    add_main(ui, state)
                });

            type StoredTrap = std::sync::Arc<std::sync::Mutex<Option<crate::focus::FocusTrap>>>;
            let sheet_id = self.id.with("mobile_sheet");
            let trap_key = sheet_id.with("trap");
            let order_key = sheet_id.with("focus_order");
            let was_open_key = sheet_id.with("was_open");
            let was_open = ui.data(|d| d.get_temp::<bool>(was_open_key).unwrap_or(false));

            if state.open_mobile {
                if !was_open {
                    let close_btn_id = sheet_id.with("close");
                    let trap = crate::focus::FocusTrap::open(ui.ctx(), close_btn_id);
                    ui.data_mut(|d| {
                        d.insert_temp::<StoredTrap>(
                            trap_key,
                            std::sync::Arc::new(std::sync::Mutex::new(Some(trap))),
                        );
                    });
                }
                crate::keyboard::claim_escape(ui.ctx(), sheet_id);

                // Handle Escape BEFORE Modal::show so the closing frame does not
                // re-arm top_modal_layer and clobber FocusTrap::close focus return.
                if was_open && crate::keyboard::take_escape(ui.ctx(), sheet_id) {
                    state.open_mobile = false;
                    toggled = true;
                    if let Some(cell) = ui.data(|d| d.get_temp::<StoredTrap>(trap_key)) {
                        if let Ok(mut guard) = cell.lock() {
                            if let Some(trap) = guard.take() {
                                trap.close(ui.ctx());
                            }
                        }
                    }
                    ui.data_mut(|d| {
                        d.remove::<StoredTrap>(trap_key);
                        d.remove::<Vec<egui::Id>>(order_key);
                        d.insert_temp(was_open_key, false);
                    });
                    return SidebarResponse {
                        sidebar_response: None,
                        main_response: main_resp,
                        toggled,
                        is_mobile: state.is_mobile,
                    };
                }

                // Contain Tab BEFORE drawing the sheet so egui cannot also advance Tab.
                let prev_order: Vec<egui::Id> =
                    ui.data(|d| d.get_temp(order_key).unwrap_or_default());
                let mut contained_before_draw = false;
                if !prev_order.is_empty() {
                    if let Some(cell) = ui.data(|d| d.get_temp::<StoredTrap>(trap_key)) {
                        if let Ok(mut guard) = cell.lock() {
                            if let Some(trap) = guard.as_mut() {
                                trap.contain(ui.ctx(), &prev_order);
                                contained_before_draw = true;
                            }
                        }
                    }
                }

                let sheet_w = expanded_w.min((avail_w - t.spacing.s5).max(t.sizes.menu_min_width));
                let viewport_h = ui.ctx().content_rect().height();
                let anchor = if physical_left {
                    Align2::LEFT_TOP
                } else {
                    Align2::RIGHT_TOP
                };
                let area = Area::new(sheet_id)
                    .anchor(anchor, vec2(0.0, 0.0))
                    .order(crate::tokens::Layers::MODAL);

                let mut focus_order = Vec::new();
                let mut close_clicked = false;
                let modal_resp = Modal::new(sheet_id)
                    .area(area)
                    .backdrop_color(t.colors.backdrop)
                    .frame(
                        egui::Frame::new()
                            .fill(t.colors.popover)
                            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                            .shadow(t.elevation.lg)
                            .inner_margin(egui::Margin::same(t.spacing.s2 as i8)),
                    )
                    .show(ui.ctx(), |ui| {
                        ui.set_width(sheet_w);
                        ui.set_min_height(
                            (viewport_h - t.spacing.s4).max(t.sizes.menu_scroll_height),
                        );
                        crate::a11y::node_by_id(ui.ctx(), sheet_id, |n| {
                            n.set_role(egui::Role::Dialog);
                            n.set_modal();
                            n.set_label(crate::a11y::name(self.accessible_label));
                        });
                        // Close button at top inline-end for keyboard accessibility.
                        let close_id = sheet_id.with("close");
                        ui.allocate_ui_with_layout(
                            vec2(ui.available_width(), t.sizes.control_sm),
                            if rtl {
                                Layout::left_to_right(Align::Center)
                            } else {
                                Layout::right_to_left(Align::Center)
                            },
                            |ui| {
                                let (crect, _) = ui.allocate_exact_size(
                                    crate::focus::target(
                                        t,
                                        vec2(t.sizes.control_sm, t.sizes.control_sm),
                                    ),
                                    Sense::hover(),
                                );
                                let cresp = ui.interact(crect, close_id, Sense::click());
                                crate::a11y::button(&cresp, "Close sidebar");
                                let hv = crate::motion::hover(ui, cresp.id, cresp.hovered());
                                if hv > 0.0 {
                                    ui.painter().rect_filled(
                                        crect,
                                        t.radius.rounding_xs(),
                                        t.colors.row_hover.gamma_multiply(hv),
                                    );
                                }
                                ui.painter().text(
                                    crect.center(),
                                    Align2::CENTER_CENTER,
                                    icons::ph::X,
                                    icons::font(t.sizes.icon_base),
                                    lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv),
                                );
                                crate::focus::ring(ui, &cresp);
                                focus_order.push(cresp.id);
                                if cresp.clicked() {
                                    close_clicked = true;
                                }
                            },
                        );

                        let mut sb = SidebarUi {
                            ui,
                            t,
                            id: self.id.with("inner"),
                            icon_collapsed: false,
                            physical_left,
                            rail_toggled: &mut rail_toggled,
                            focus_ids: Some(&mut focus_order),
                        };
                        add_sidebar(&mut sb);
                    });

                let stored_trap = ui.data(|d| d.get_temp::<StoredTrap>(trap_key));
                let should_close = close_clicked
                    || modal_resp.backdrop_response.clicked()
                    || crate::keyboard::take_escape(ui.ctx(), sheet_id);
                if should_close {
                    state.open_mobile = false;
                    toggled = true;
                    if let Some(cell) = stored_trap {
                        if let Ok(mut guard) = cell.lock() {
                            if let Some(trap) = guard.take() {
                                trap.close(ui.ctx());
                            }
                        }
                    }
                    ui.data_mut(|d| {
                        d.remove::<StoredTrap>(trap_key);
                        d.remove::<Vec<egui::Id>>(order_key);
                    });
                } else {
                    if !contained_before_draw {
                        if let Some(cell) = stored_trap {
                            if let Ok(mut guard) = cell.lock() {
                                if let Some(trap) = guard.as_mut() {
                                    trap.contain(ui.ctx(), &focus_order);
                                }
                            }
                        }
                    }
                    ui.data_mut(|d| d.insert_temp(order_key, focus_order));
                }
                sidebar_response = Some(modal_resp.response);
            } else if was_open {
                if let Some(cell) = ui.data(|d| d.get_temp::<StoredTrap>(trap_key)) {
                    if let Ok(mut guard) = cell.lock() {
                        if let Some(trap) = guard.take() {
                            trap.close(ui.ctx());
                        }
                    }
                }
                ui.data_mut(|d| d.remove::<StoredTrap>(trap_key));
            }
            ui.data_mut(|d| d.insert_temp(was_open_key, state.open_mobile));
            main_resp
        } else {
            // Desktop mode: side panel + main panel inside a bounded region.
            let target_w = match (state.open, self.collapsible) {
                (true, _) | (_, SidebarCollapsible::None) => expanded_w,
                (false, SidebarCollapsible::Icon) => icon_w,
                (false, SidebarCollapsible::Offcanvas) => 0.0,
            };
            let current_w = crate::motion::value(
                ui.ctx(),
                self.id.with("width_anim"),
                target_w,
                t.motion.base,
            );
            let icon_collapsed = state.is_icon_collapsed(self.collapsible);
            let show_panel = current_w > 1.0;

            let sidebar_frame = match self.variant {
                SidebarVariant::Sidebar => egui::Frame::new()
                    .fill(t.colors.popover)
                    .inner_margin(egui::Margin::same(t.spacing.s2 as i8)),
                SidebarVariant::Floating => egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(egui::Margin::same(t.spacing.s2 as i8)),
                SidebarVariant::Inset => egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(egui::Margin::same(t.spacing.s2 as i8)),
            };

            if show_panel {
                let panel_id = self.id.with("panel");
                let mut panel = if physical_left {
                    egui::Panel::left(panel_id)
                } else {
                    egui::Panel::right(panel_id)
                };
                panel = panel
                    .frame(sidebar_frame)
                    .show_separator_line(self.variant == SidebarVariant::Sidebar);
                if self.resizable && state.open && self.collapsible != SidebarCollapsible::None {
                    let max_w = t.sizes.panel_width.max(expanded_w + t.sizes.menu_min_width);
                    panel = panel
                        .resizable(true)
                        .default_size(expanded_w)
                        .min_size(t.sizes.menu_min_width + t.spacing.s5)
                        .max_size(max_w);
                } else {
                    panel = panel.resizable(false).exact_size(current_w);
                }

                let pr = panel.show(ui, |ui| {
                    let draw_contents = |ui: &mut Ui| {
                        crate::a11y::group(
                            ui,
                            self.id.with("nav"),
                            egui::Role::Navigation,
                            self.accessible_label,
                            |ui| {
                                let mut sb = SidebarUi {
                                    ui,
                                    t,
                                    id: self.id.with("inner"),
                                    icon_collapsed,
                                    physical_left,
                                    rail_toggled: &mut rail_toggled,
                                    focus_ids: None,
                                };
                                add_sidebar(&mut sb);
                            },
                        );
                    };
                    if self.variant == SidebarVariant::Floating {
                        egui::Frame::new()
                            .fill(t.colors.popover)
                            .corner_radius(t.radius.rounding_md())
                            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                            .shadow(t.elevation.md)
                            .inner_margin(egui::Margin::same(t.spacing.s2 as i8))
                            .show(ui, |ui| {
                                ui.set_min_height((ui.available_height() - t.spacing.s4).max(0.0));
                                draw_contents(ui);
                            });
                    } else {
                        draw_contents(ui);
                    }
                });
                sidebar_response = Some(pr.response);
            }

            if rail_toggled && self.collapsible != SidebarCollapsible::None {
                state.toggle();
                toggled = true;
            }

            let main_frame = match self.variant {
                SidebarVariant::Inset => egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(egui::Margin::same(t.spacing.s2 as i8)),
                SidebarVariant::Sidebar | SidebarVariant::Floating => egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(egui::Margin::same(t.spacing.s3 as i8)),
            };

            egui::CentralPanel::default()
                .frame(main_frame)
                .show(ui, |ui| {
                    if self.variant == SidebarVariant::Inset {
                        egui::Frame::new()
                            .fill(t.colors.card)
                            .corner_radius(t.radius.rounding_md())
                            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                            .inner_margin(egui::Margin::same(t.spacing.s3 as i8))
                            .show(ui, |ui| {
                                ui.set_min_height((ui.available_height() - t.spacing.s6).max(0.0));
                                ui.set_width(ui.available_width());
                                add_main(ui, state)
                            })
                            .inner
                    } else {
                        add_main(ui, state)
                    }
                })
        };

        SidebarResponse {
            sidebar_response,
            main_response,
            toggled,
            is_mobile: state.is_mobile,
        }
    }
}

/// Scoped builder passed to the sidebar closure of [`Sidebar::show`].
pub struct SidebarUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
    id: egui::Id,
    icon_collapsed: bool,
    physical_left: bool,
    rail_toggled: &'a mut bool,
    focus_ids: Option<&'a mut Vec<egui::Id>>,
}

impl<'a> SidebarUi<'a> {
    /// Returns `true` when the sidebar is collapsed to its icon-only rail.
    #[must_use]
    pub fn is_icon_collapsed(&self) -> bool {
        self.icon_collapsed
    }

    /// Top header region of the sidebar.
    pub fn header(&mut self, add_header: impl FnOnce(&mut Ui)) {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(0, self.t.spacing.s1 as i8))
            .show(self.ui, |ui| {
                ui.set_width(ui.available_width());
                add_header(ui);
            });
    }

    /// Scrollable middle body holding [`SidebarContentUi`] groups and menus.
    pub fn content(&mut self, add_content: impl FnOnce(&mut SidebarContentUi<'_>)) {
        let t = self.t;
        let id = self.id.with("content_scroll");
        let icon_collapsed = self.icon_collapsed;
        egui::ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink([false, true])
            .animated(!crate::motion::reduced(self.ui.ctx()))
            .show(self.ui, |ui| {
                ui.spacing_mut().item_spacing.y = t.spacing.s2;
                let mut content_ui = SidebarContentUi {
                    ui,
                    t,
                    id,
                    icon_collapsed,
                    focus_ids: self.focus_ids.as_deref_mut(),
                };
                add_content(&mut content_ui);
            });
    }

    /// Bottom footer region of the sidebar.
    pub fn footer(&mut self, add_footer: impl FnOnce(&mut Ui)) {
        self.separator();
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(0, self.t.spacing.s1 as i8))
            .show(self.ui, |ui| {
                ui.set_width(ui.available_width());
                add_footer(ui);
            });
    }

    /// Thin horizontal divider separating sidebar sections.
    pub fn separator(&mut self) {
        crate::components::layout::sidebar_divider::sidebar_divider(self.ui, self.t);
    }

    /// Interactive vertical edge rail that highlights on hover and toggles collapse on click.
    pub fn rail(&mut self, state: &mut SidebarState) -> Response {
        let panel_rect = self.ui.max_rect();
        let hit_w = self.t.sizes.resize_handle_hit;
        let rail_x = if self.physical_left {
            panel_rect.right() - hit_w
        } else {
            panel_rect.left()
        };
        let rail_rect = Rect::from_min_size(
            pos2(rail_x, panel_rect.top()),
            vec2(hit_w, panel_rect.height().max(self.t.sizes.target_size)),
        );
        let resp = self
            .ui
            .interact(rail_rect, self.id.with("rail"), Sense::click());
        crate::a11y::button(&resp, "Toggle sidebar");
        crate::a11y::expanded(&resp, state.open);
        let hv = crate::motion::hover(self.ui, resp.id, resp.hovered());
        if hv > 0.0 || resp.has_focus() {
            let line_x = rail_rect.center().x;
            let color = if resp.has_focus() {
                self.t.colors.ring
            } else {
                self.t.colors.border_strong.gamma_multiply(hv)
            };
            self.ui.painter().line_segment(
                [
                    pos2(line_x, rail_rect.top()),
                    pos2(line_x, rail_rect.bottom()),
                ],
                Stroke::new(self.t.sizes.stroke_heavy, color),
            );
        }
        if resp.hovered() {
            self.ui
                .ctx()
                .set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if resp.clicked() {
            *self.rail_toggled = true;
        }
        if let Some(ids) = self.focus_ids.as_deref_mut() {
            ids.push(resp.id);
        }
        resp
    }
}

/// Content region inside [`SidebarUi::content`] hosting groups and dividers.
pub struct SidebarContentUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
    id: egui::Id,
    icon_collapsed: bool,
    focus_ids: Option<&'a mut Vec<egui::Id>>,
}

impl<'a> SidebarContentUi<'a> {
    /// Static labelled (or unlabelled) sidebar group.
    pub fn group(&mut self, label: Option<&str>, add_group: impl FnOnce(&mut SidebarGroupUi<'_>)) {
        if let Some(title) = label {
            if !self.icon_collapsed {
                let mut group_ui = SidebarGroupUi {
                    ui: self.ui,
                    t: self.t,
                    id: self.id.with(("group", title)),
                    icon_collapsed: false,
                    pending_header_title: Some(title),
                    header_drawn: false,
                    focus_ids: self.focus_ids.as_deref_mut(),
                };
                add_group(&mut group_ui);
                return;
            }
        }
        let mut group_ui = SidebarGroupUi {
            ui: self.ui,
            t: self.t,
            id: self.id.with(("group", label.unwrap_or("anon"))),
            icon_collapsed: self.icon_collapsed,
            pending_header_title: None,
            header_drawn: true,
            focus_ids: self.focus_ids.as_deref_mut(),
        };
        add_group(&mut group_ui);
    }

    /// Collapsible sidebar group whose open bit persists in egui memory.
    pub fn collapsible_group(
        &mut self,
        id_source: impl Hash + std::fmt::Debug,
        label: &str,
        default_open: bool,
        add_group: impl FnOnce(&mut SidebarGroupUi<'_>),
    ) {
        let gid = self.id.with(("cgroup", id_source));
        if self.icon_collapsed {
            let mut group_ui = SidebarGroupUi {
                ui: self.ui,
                t: self.t,
                id: gid,
                icon_collapsed: true,
                pending_header_title: None,
                header_drawn: true,
                focus_ids: self.focus_ids.as_deref_mut(),
            };
            add_group(&mut group_ui);
            return;
        }
        let open_key = gid.with("open");
        let mut open = load_persisted_bool(self.ui, open_key, default_open);
        let (rect, _) = self.ui.allocate_exact_size(
            crate::focus::target(
                self.t,
                vec2(self.ui.available_width(), self.t.sizes.control_xs),
            ),
            Sense::hover(),
        );
        let resp = self.ui.interact(rect, gid.with("trigger"), Sense::click());
        if resp.clicked() {
            open = !open;
            save_persisted_bool(self.ui, open_key, open);
        }
        crate::a11y::describe(&resp, egui::Role::DisclosureTriangle, label);
        crate::a11y::expanded(&resp, open);
        let hv = crate::motion::hover(self.ui, resp.id, resp.hovered());
        let ink = lerp_color(self.t.colors.muted_foreground, self.t.colors.foreground, hv);
        let caret = if open {
            icons::ph::CARET_DOWN
        } else {
            crate::theme::directional_icon(self.ui.ctx(), icons::ph::CARET_RIGHT)
        };
        let g = crate::theme::weighted_galley(
            self.ui,
            label,
            self.t.typography.caption,
            self.t.typography.weight_semibold,
            ink,
        );
        let rtl = crate::theme::is_rtl(self.ui.ctx());
        if rtl {
            self.ui.painter().galley(
                pos2(
                    rect.right() - self.t.spacing.s2 - g.size().x,
                    rect.center().y - g.size().y * 0.5,
                ),
                g,
                ink,
            );
            self.ui.painter().text(
                pos2(
                    rect.left() + self.t.spacing.s2 + self.t.sizes.icon_xs * 0.5,
                    rect.center().y,
                ),
                Align2::CENTER_CENTER,
                caret,
                icons::font(self.t.sizes.icon_xs),
                ink,
            );
        } else {
            self.ui.painter().galley(
                pos2(
                    rect.left() + self.t.spacing.s2,
                    rect.center().y - g.size().y * 0.5,
                ),
                g,
                ink,
            );
            self.ui.painter().text(
                pos2(
                    rect.right() - self.t.spacing.s2 - self.t.sizes.icon_xs * 0.5,
                    rect.center().y,
                ),
                Align2::CENTER_CENTER,
                caret,
                icons::font(self.t.sizes.icon_xs),
                ink,
            );
        }
        crate::focus::ring(self.ui, &resp);
        if resp.hovered() {
            self.ui
                .ctx()
                .set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if let Some(ids) = self.focus_ids.as_deref_mut() {
            ids.push(resp.id);
        }
        let body_id = gid.with("body");
        let focus_ids = &mut self.focus_ids;
        let t = self.t;
        let _ = draw_animated_body(self.ui, t, body_id, resp.id, label, open, |ui| {
            let mut group_ui = SidebarGroupUi {
                ui,
                t,
                id: gid,
                icon_collapsed: false,
                pending_header_title: None,
                header_drawn: true,
                focus_ids: focus_ids.as_deref_mut(),
            };
            add_group(&mut group_ui);
        });
    }

    /// Divider between groups.
    pub fn separator(&mut self) {
        crate::components::layout::sidebar_divider::sidebar_divider(self.ui, self.t);
    }
}

/// Group builder passed to [`SidebarContentUi::group`] and [`SidebarContentUi::collapsible_group`].
pub struct SidebarGroupUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
    id: egui::Id,
    icon_collapsed: bool,
    pending_header_title: Option<&'a str>,
    header_drawn: bool,
    focus_ids: Option<&'a mut Vec<egui::Id>>,
}

impl<'a> SidebarGroupUi<'a> {
    fn ensure_header(&mut self, action: Option<(&str, &str)>) -> Option<Response> {
        if self.header_drawn {
            return None;
        }
        self.header_drawn = true;
        let title = self.pending_header_title.take()?;
        let mut action_resp = None;
        let t = self.t;
        let gid = self.id;
        let rtl = crate::theme::is_rtl(self.ui.ctx());
        let row_w = self.ui.available_width();
        self.ui.allocate_ui_with_layout(
            vec2(row_w, t.sizes.target_size),
            crate::theme::horizontal(self.ui.ctx(), Align::Center),
            |ui| {
                let lbl = ui.label(crate::theme::weight(
                    egui::RichText::new(title)
                        .size(t.typography.caption)
                        .color(t.colors.muted_foreground),
                    t.typography.weight_semibold,
                ));
                crate::a11y::heading(&lbl, title, 3);
                if let Some((glyph, a11y_name)) = action {
                    let opposite = if rtl {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(opposite, |ui| {
                        let (rect, _) = ui.allocate_exact_size(
                            crate::focus::target(t, vec2(t.sizes.control_xs, t.sizes.control_xs)),
                            Sense::hover(),
                        );
                        let r = ui.interact(rect, gid.with("group_action"), Sense::click());
                        crate::a11y::button(&r, a11y_name);
                        let hv = crate::motion::hover(ui, r.id, r.hovered());
                        if hv > 0.0 {
                            ui.painter().rect_filled(
                                rect,
                                t.radius.rounding_xs(),
                                t.colors.row_hover.gamma_multiply(hv),
                            );
                        }
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            glyph,
                            icons::font(t.sizes.icon_sm),
                            lerp_color(t.colors.muted_foreground, t.colors.foreground, hv),
                        );
                        crate::focus::ring(ui, &r);
                        if r.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        action_resp = Some(r);
                    });
                }
            },
        );
        if let (Some(r), Some(ids)) = (&action_resp, self.focus_ids.as_deref_mut()) {
            ids.push(r.id);
        }
        action_resp
    }

    /// Add an optional icon action button on the group label row (call before [`Self::menu`]).
    pub fn group_action(&mut self, glyph: &str, accessible_name: &str) -> Option<Response> {
        if self.icon_collapsed {
            return None;
        }
        self.ensure_header(Some((glyph, accessible_name)))
    }

    /// Render the group's menu list (`Role::List`).
    pub fn menu(&mut self, add_items: impl FnOnce(&mut SidebarMenuUi<'_>)) {
        self.ensure_header(None);
        let t = self.t;
        let id = self.id.with("menu");
        let icon_collapsed = self.icon_collapsed;
        let focus_ids = &mut self.focus_ids;
        self.ui.scope_builder(
            UiBuilder::new()
                .id_salt(id)
                .accessibility_role(egui::Role::List),
            |ui| {
                ui.spacing_mut().item_spacing.y = t.spacing.half;
                let mut menu_ui = SidebarMenuUi {
                    ui,
                    t,
                    id,
                    icon_collapsed,
                    next_index: 0,
                    focus_ids: focus_ids.as_deref_mut(),
                };
                add_items(&mut menu_ui);
            },
        );
    }
}

/// Configuration for one item inside [`SidebarMenuUi`].
#[must_use]
#[derive(Clone, Debug)]
pub struct SidebarMenuItem<'a> {
    icon: Option<&'a str>,
    label: &'a str,
    active: bool,
    disabled: bool,
    size: SidebarMenuButtonSize,
    badge: Option<&'a str>,
    tooltip: Option<&'a str>,
    action: Option<(&'a str, &'a str)>,
    show_action_on_hover: bool,
}

impl<'a> SidebarMenuItem<'a> {
    /// Create a sidebar menu item with `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            icon: None,
            label,
            active: false,
            disabled: false,
            size: SidebarMenuButtonSize::default(),
            badge: None,
            tooltip: None,
            action: None,
            show_action_on_hover: false,
        }
    }

    /// Leading Phosphor glyph (required for icon-rail collapsed mode).
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Mark as the current active route (`AriaCurrent::Page`).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Disable this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Choose `Sm`, `Default`, or `Lg` row height.
    pub fn size(mut self, size: SidebarMenuButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Trailing badge counter or status tag.
    pub fn badge(mut self, text: &'a str) -> Self {
        self.badge = Some(text);
        self
    }

    /// Tooltip shown in icon-rail collapsed mode (defaults to `label`).
    pub fn tooltip(mut self, text: &'a str) -> Self {
        self.tooltip = Some(text);
        self
    }

    /// Trailing secondary icon action button with an explicit accessible name.
    pub fn action(mut self, glyph: &'a str, accessible_name: &'a str) -> Self {
        self.action = Some((glyph, accessible_name));
        self
    }

    /// Reveal the trailing action only on row hover/focus.
    pub fn show_action_on_hover(mut self, on_hover: bool) -> Self {
        self.show_action_on_hover = on_hover;
        self
    }
}

/// Result returned by [`SidebarMenuUi::item`] and [`SidebarMenuUi::sub_menu`].
#[must_use]
pub struct SidebarMenuItemResponse {
    /// Primary navigation button response.
    pub response: Response,
    /// Optional trailing action button response.
    pub action_response: Option<Response>,
}

/// Menu list builder inside [`SidebarGroupUi::menu`].
pub struct SidebarMenuUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
    id: egui::Id,
    icon_collapsed: bool,
    next_index: usize,
    focus_ids: Option<&'a mut Vec<egui::Id>>,
}

impl<'a> SidebarMenuUi<'a> {
    /// Render one menu item.
    pub fn item(&mut self, item: SidebarMenuItem<'_>) -> SidebarMenuItemResponse {
        let idx = self.next_index;
        self.next_index += 1;
        let resp = self.draw_item_row(self.id.with(("item", idx)), &item, None);
        if let Some(ids) = self.focus_ids.as_deref_mut() {
            if resp.response.enabled() {
                ids.push(resp.response.id);
            }
            if let Some(ar) = &resp.action_response {
                if ar.enabled() {
                    ids.push(ar.id);
                }
            }
        }
        resp
    }

    /// Render a collapsible parent item with indented nested [`SidebarSubMenuUi`] entries.
    pub fn sub_menu(
        &mut self,
        id_source: impl Hash + std::fmt::Debug,
        parent: SidebarMenuItem<'_>,
        default_open: bool,
        add_sub: impl FnOnce(&mut SidebarSubMenuUi<'_>),
    ) -> SidebarMenuItemResponse {
        let sid = self.id.with(("submenu", id_source));
        let open_key = sid.with("open");
        let mut open = load_persisted_bool(self.ui, open_key, default_open);
        let resp = self.draw_item_row(sid.with("parent"), &parent, Some(open));
        if resp.response.enabled() && resp.response.clicked() && !self.icon_collapsed {
            open = !open;
            save_persisted_bool(self.ui, open_key, open);
        }
        crate::a11y::expanded(&resp.response, open);
        if let Some(ids) = self.focus_ids.as_deref_mut() {
            if resp.response.enabled() {
                ids.push(resp.response.id);
            }
        }
        if !self.icon_collapsed {
            let body_id = sid.with("body");
            let t = self.t;
            let focus_ids = &mut self.focus_ids;
            let _ = draw_animated_body(
                self.ui,
                t,
                body_id,
                resp.response.id,
                parent.label,
                open,
                |ui| {
                    let rtl = crate::theme::is_rtl(ui.ctx());
                    let indent = t.spacing.s4;
                    let margin = if rtl {
                        egui::Margin {
                            right: indent as i8,
                            ..Default::default()
                        }
                    } else {
                        egui::Margin {
                            left: indent as i8,
                            ..Default::default()
                        }
                    };
                    let inner = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = t.spacing.half;
                        let mut sub_ui = SidebarSubMenuUi {
                            ui,
                            t,
                            id: sid,
                            next_index: 0,
                            focus_ids: focus_ids.as_deref_mut(),
                        };
                        add_sub(&mut sub_ui);
                    });
                    // Vertical guide rail beside the sub-menu items.
                    let guide_x = if rtl {
                        inner.response.rect.right() - t.spacing.s2
                    } else {
                        inner.response.rect.left() + t.spacing.s2
                    };
                    ui.painter().line_segment(
                        [
                            pos2(guide_x, inner.response.rect.top()),
                            pos2(guide_x, inner.response.rect.bottom()),
                        ],
                        Stroke::new(t.sizes.stroke, t.colors.border),
                    );
                },
            );
        }
        resp
    }

    fn draw_item_row(
        &mut self,
        item_id: egui::Id,
        item: &SidebarMenuItem<'_>,
        sub_open: Option<bool>,
    ) -> SidebarMenuItemResponse {
        let t = self.t;
        let enabled = self.ui.is_enabled() && !item.disabled;
        let h = item.size.height(t);

        if self.icon_collapsed {
            let side = h.max(t.sizes.target_size);
            let avail_w = self.ui.available_width();
            let (outer, _) = self
                .ui
                .allocate_exact_size(vec2(avail_w, side), Sense::hover());
            let btn_rect = Rect::from_center_size(outer.center(), vec2(side.min(avail_w), side));
            let resp = self.ui.interact(
                btn_rect,
                item_id,
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            crate::a11y::describe(&resp, egui::Role::Button, item.label);
            if item.active {
                crate::a11y::node(&resp, |n| {
                    n.set_aria_current(egui::accesskit::AriaCurrent::Page);
                });
            }
            if !enabled {
                crate::a11y::disabled(&resp);
            }
            let hv = if enabled {
                crate::motion::hover(self.ui, resp.id, resp.hovered())
            } else {
                0.0
            };
            let bg = if !enabled {
                Color32::TRANSPARENT
            } else if item.active {
                t.colors.row_selected
            } else {
                t.colors.row_hover.gamma_multiply(hv)
            };
            if bg.a() > 0 {
                self.ui
                    .painter()
                    .rect_filled(btn_rect, t.radius.rounding_sm(), bg);
            }
            let ink = if !enabled {
                t.colors.disabled_foreground
            } else if item.active {
                t.colors.foreground
            } else {
                lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
            };
            if let Some(glyph) = item.icon {
                self.ui.painter().text(
                    btn_rect.center(),
                    Align2::CENTER_CENTER,
                    glyph,
                    icons::font(t.sizes.icon_md),
                    ink,
                );
            } else {
                let first_ch: String = item.label.chars().take(1).collect();
                self.ui.painter().text(
                    btn_rect.center(),
                    Align2::CENTER_CENTER,
                    first_ch,
                    TextStyle::Button.resolve(self.ui.style()),
                    ink,
                );
            }
            crate::focus::ring(self.ui, &resp);
            if enabled && resp.hovered() {
                self.ui
                    .ctx()
                    .set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let tip = item.tooltip.unwrap_or(item.label);
            let resp = resp.on_hover_text(tip);
            return SidebarMenuItemResponse {
                response: resp,
                action_response: None,
            };
        }

        // Expanded row: primary button + optional trailing action/badge/chevron.
        let avail_w = self.ui.available_width();
        let (row_rect, _) = self
            .ui
            .allocate_exact_size(crate::focus::target(t, vec2(avail_w, h)), Sense::hover());
        let rtl = crate::theme::is_rtl(self.ui.ctx());
        let action_side = t.sizes.target_size;
        let has_action = item.action.is_some();
        let action_rect = if has_action {
            let ax = if rtl {
                row_rect.left() + t.spacing.s1
            } else {
                row_rect.right() - t.spacing.s1 - action_side
            };
            Some(Rect::from_min_size(
                pos2(ax, row_rect.center().y - action_side * 0.5),
                vec2(action_side, action_side),
            ))
        } else {
            None
        };

        let primary_rect = match action_rect {
            Some(arect) if rtl => Rect::from_min_max(
                pos2(arect.right() + t.spacing.s1, row_rect.top()),
                row_rect.max,
            ),
            Some(arect) => Rect::from_min_max(
                row_rect.min,
                pos2(arect.left() - t.spacing.s1, row_rect.bottom()),
            ),
            None => row_rect,
        };

        let resp = self.ui.interact(
            primary_rect,
            item_id,
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let action_response = if let (Some((_, aname)), Some(arect)) = (item.action, action_rect) {
            let aresp = self.ui.interact(
                arect,
                item_id.with("action"),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            crate::a11y::button(&aresp, aname);
            if !enabled {
                crate::a11y::disabled(&aresp);
            }
            Some(aresp)
        } else {
            None
        };

        crate::a11y::describe(&resp, egui::Role::Button, item.label);
        if item.active {
            crate::a11y::node(&resp, |n| {
                n.set_aria_current(egui::accesskit::AriaCurrent::Page);
            });
        }
        if let Some(badge) = item.badge {
            crate::a11y::node(&resp, |n| n.set_description(badge.to_owned()));
        }
        if !enabled {
            crate::a11y::disabled(&resp);
        }

        let row_hovered = resp.hovered() || action_response.as_ref().is_some_and(Response::hovered);
        let hv = if enabled {
            crate::motion::hover(self.ui, resp.id, row_hovered)
        } else {
            0.0
        };
        let bg = if !enabled {
            Color32::TRANSPARENT
        } else if item.active {
            t.colors.row_selected
        } else {
            t.colors.row_hover.gamma_multiply(hv)
        };
        if bg.a() > 0 {
            self.ui
                .painter()
                .rect_filled(row_rect, t.radius.rounding_sm(), bg);
        }

        let show_action = !item.show_action_on_hover || row_hovered || resp.has_focus();
        if let (Some((aglyph, _)), Some(arect), Some(aresp)) =
            (item.action, action_rect, action_response.as_ref())
        {
            if show_action || aresp.hovered() || aresp.has_focus() {
                let ahv = if enabled {
                    crate::motion::hover(self.ui, aresp.id, aresp.hovered())
                } else {
                    0.0
                };
                if ahv > 0.0 {
                    self.ui.painter().rect_filled(
                        arect,
                        t.radius.rounding_xs(),
                        t.colors.card_hover.gamma_multiply(ahv),
                    );
                }
                self.ui.painter().text(
                    arect.center(),
                    Align2::CENTER_CENTER,
                    aglyph,
                    icons::font(t.sizes.icon_sm),
                    if enabled {
                        lerp_color(t.colors.muted_foreground, t.colors.foreground, ahv)
                    } else {
                        t.colors.disabled_foreground
                    },
                );
                crate::focus::ring(self.ui, aresp);
                if enabled && aresp.hovered() {
                    self.ui
                        .ctx()
                        .set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        }

        let ink = if !enabled {
            t.colors.disabled_foreground
        } else if item.active {
            t.colors.foreground
        } else {
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
        };
        let icon_ink = if !enabled {
            t.colors.disabled_foreground
        } else if item.active {
            t.colors.foreground
        } else {
            t.colors.muted_foreground
        };

        let badge_g = item.badge.map(|b| {
            self.ui.painter().layout_no_wrap(
                b.to_owned(),
                TextStyle::Small.resolve(self.ui.style()),
                if enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            )
        });
        let trailing_reserve = if has_action {
            action_side + t.spacing.s2
        } else {
            0.0
        } + if sub_open.is_some() {
            t.sizes.icon_sm + t.spacing.s2
        } else {
            0.0
        } + badge_g.as_ref().map_or(0.0, |g| g.size().x + t.spacing.s3);

        let icon_space = if item.icon.is_some() {
            t.sizes.icon_md + t.spacing.s2
        } else {
            0.0
        };
        let max_label_w = (row_rect.width() - t.spacing.s2 * 2.0 - icon_space - trailing_reserve)
            .max(t.spacing.s5);
        let weight = if item.active {
            t.typography.weight_medium
        } else {
            t.typography.weight_regular
        };
        let label_g = crate::theme::elided_weighted_galley(
            self.ui,
            item.label,
            t.typography.label,
            weight,
            ink,
            max_label_w,
        );
        let cy = row_rect.center().y;
        if rtl {
            let mut x = row_rect.right() - t.spacing.s2;
            if let Some(glyph) = item.icon {
                self.ui.painter().text(
                    pos2(x - t.sizes.icon_md * 0.5, cy),
                    Align2::CENTER_CENTER,
                    glyph,
                    icons::font(t.sizes.icon_base),
                    icon_ink,
                );
                x -= icon_space;
            }
            self.ui.painter().galley(
                pos2(x - label_g.size().x, cy - label_g.size().y * 0.5),
                label_g,
                ink,
            );
            let mut end_x = row_rect.left()
                + t.spacing.s2
                + if has_action {
                    action_side + t.spacing.s1
                } else {
                    0.0
                };
            if let Some(open) = sub_open {
                let caret = if open {
                    icons::ph::CARET_DOWN
                } else {
                    crate::theme::directional_icon(self.ui.ctx(), icons::ph::CARET_RIGHT)
                };
                self.ui.painter().text(
                    pos2(end_x + t.sizes.icon_sm * 0.5, cy),
                    Align2::CENTER_CENTER,
                    caret,
                    icons::font(t.sizes.icon_sm),
                    icon_ink,
                );
                end_x += t.sizes.icon_sm + t.spacing.s1;
            }
            if let Some(bg_g) = badge_g {
                let br = Rect::from_min_size(
                    pos2(end_x, cy - bg_g.size().y * 0.5 - t.spacing.half),
                    vec2(bg_g.size().x + t.spacing.s2, bg_g.size().y + t.spacing.s1),
                );
                self.ui
                    .painter()
                    .rect_filled(br, t.radius.rounding_xs(), t.colors.muted);
                self.ui.painter().galley(
                    pos2(end_x + t.spacing.s1, cy - bg_g.size().y * 0.5),
                    bg_g,
                    ink,
                );
            }
        } else {
            let mut x = row_rect.left() + t.spacing.s2;
            if let Some(glyph) = item.icon {
                self.ui.painter().text(
                    pos2(x + t.sizes.icon_md * 0.5, cy),
                    Align2::CENTER_CENTER,
                    glyph,
                    icons::font(t.sizes.icon_base),
                    icon_ink,
                );
                x += icon_space;
            }
            self.ui
                .painter()
                .galley(pos2(x, cy - label_g.size().y * 0.5), label_g, ink);
            let mut end_x = row_rect.right()
                - t.spacing.s2
                - if has_action {
                    action_side + t.spacing.s1
                } else {
                    0.0
                };
            if let Some(open) = sub_open {
                let caret = if open {
                    icons::ph::CARET_DOWN
                } else {
                    crate::theme::directional_icon(self.ui.ctx(), icons::ph::CARET_RIGHT)
                };
                self.ui.painter().text(
                    pos2(end_x - t.sizes.icon_sm * 0.5, cy),
                    Align2::CENTER_CENTER,
                    caret,
                    icons::font(t.sizes.icon_sm),
                    icon_ink,
                );
                end_x -= t.sizes.icon_sm + t.spacing.s1;
            }
            if let Some(bg_g) = badge_g {
                let bw = bg_g.size().x + t.spacing.s2;
                let br = Rect::from_min_size(
                    pos2(end_x - bw, cy - bg_g.size().y * 0.5 - t.spacing.half),
                    vec2(bw, bg_g.size().y + t.spacing.s1),
                );
                self.ui
                    .painter()
                    .rect_filled(br, t.radius.rounding_xs(), t.colors.muted);
                self.ui.painter().galley(
                    pos2(end_x - bw + t.spacing.s1, cy - bg_g.size().y * 0.5),
                    bg_g,
                    ink,
                );
            }
        }
        crate::focus::ring(self.ui, &resp);
        if enabled && resp.hovered() {
            self.ui
                .ctx()
                .set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        SidebarMenuItemResponse {
            response: resp,
            action_response,
        }
    }
}

/// Nested sub-menu builder passed to [`SidebarMenuUi::sub_menu`].
pub struct SidebarSubMenuUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
    id: egui::Id,
    next_index: usize,
    focus_ids: Option<&'a mut Vec<egui::Id>>,
}

impl<'a> SidebarSubMenuUi<'a> {
    /// Render one indented sub-menu item.
    pub fn sub_item(&mut self, label: &str, active: bool, disabled: bool) -> Response {
        let idx = self.next_index;
        self.next_index += 1;
        let t = self.t;
        let enabled = self.ui.is_enabled() && !disabled;
        let (rect, _) = self.ui.allocate_exact_size(
            crate::focus::target(t, vec2(self.ui.available_width(), t.sizes.control_compact)),
            Sense::hover(),
        );
        let resp = self.ui.interact(
            rect,
            self.id.with(("sub", idx)),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        crate::a11y::describe(&resp, egui::Role::Link, label);
        if active {
            crate::a11y::node(&resp, |n| {
                n.set_aria_current(egui::accesskit::AriaCurrent::Page);
            });
        }
        if !enabled {
            crate::a11y::disabled(&resp);
        }
        let hv = if enabled {
            crate::motion::hover(self.ui, resp.id, resp.hovered())
        } else {
            0.0
        };
        let bg = if !enabled {
            Color32::TRANSPARENT
        } else if active {
            t.colors.row_selected
        } else {
            t.colors.row_hover.gamma_multiply(hv)
        };
        if bg.a() > 0 {
            self.ui
                .painter()
                .rect_filled(rect, t.radius.rounding_xs(), bg);
        }
        let ink = if !enabled {
            t.colors.disabled_foreground
        } else if active {
            t.colors.foreground
        } else {
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
        };
        let g = crate::theme::elided_weighted_galley(
            self.ui,
            label,
            t.typography.small,
            if active {
                t.typography.weight_medium
            } else {
                t.typography.weight_regular
            },
            ink,
            (rect.width() - t.spacing.s3).max(t.spacing.s5),
        );
        let x = if crate::theme::is_rtl(self.ui.ctx()) {
            rect.right() - t.spacing.s2 - g.size().x
        } else {
            rect.left() + t.spacing.s2
        };
        self.ui
            .painter()
            .galley(pos2(x, rect.center().y - g.size().y * 0.5), g, ink);
        crate::focus::ring(self.ui, &resp);
        if enabled && resp.hovered() {
            self.ui
                .ctx()
                .set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if let Some(ids) = self.focus_ids.as_deref_mut() {
            if enabled {
                ids.push(resp.id);
            }
        }
        resp
    }
}

/// Standard toolbar/header button that toggles [`SidebarState`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut state = tokito_ui::components::SidebarState::new(true);
/// let resp = tokito_ui::components::sidebar_trigger(ui, &t, &mut state);
/// let _ = resp.clicked();
/// # });
/// ```
pub fn sidebar_trigger(ui: &mut Ui, t: &Tokens, state: &mut SidebarState) -> Response {
    let enabled = ui.is_enabled();
    let side = t.sizes.control_sm;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(side, side)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if enabled && response.clicked() {
        state.toggle();
    }
    let is_open = if state.is_mobile {
        state.open_mobile
    } else {
        state.open
    };
    crate::a11y::button(&response, "Toggle sidebar");
    crate::a11y::expanded(&response, is_open);
    crate::a11y::node(&response, |n| {
        n.set_keyboard_shortcut("Ctrl+B".to_owned());
    });
    if !enabled {
        crate::a11y::disabled(&response);
    }
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    if hv > 0.0 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_sm(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let ink = if !enabled {
        t.colors.disabled_foreground
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icons::ph::SIDEBAR,
        icons::font(t.sizes.icon_md),
        ink,
    );
    crate::focus::ring(ui, &response);
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.on_hover_text("Toggle sidebar (Ctrl+B)")
}

fn load_persisted_bool(ui: &Ui, key: egui::Id, default: bool) -> bool {
    #[cfg(feature = "serde")]
    {
        ui.data_mut(|d| d.get_persisted::<bool>(key))
            .unwrap_or(default)
    }
    #[cfg(not(feature = "serde"))]
    {
        ui.data(|d| d.get_temp::<bool>(key).unwrap_or(default))
    }
}

fn save_persisted_bool(ui: &Ui, key: egui::Id, value: bool) {
    #[cfg(feature = "serde")]
    {
        ui.data_mut(|d| d.insert_persisted(key, value));
    }
    #[cfg(not(feature = "serde"))]
    {
        ui.data_mut(|d| d.insert_temp(key, value));
    }
}
