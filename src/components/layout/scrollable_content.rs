use crate::tokens::Tokens;
use egui::{Rect, Ui, UiBuilder, Vec2};
use std::hash::Hash;

/// Scrollable axis configuration for [`ScrollArea`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollAxis {
    /// Vertical scrolling only.
    #[default]
    Vertical,
    /// Horizontal scrolling only.
    Horizontal,
    /// Both horizontal and vertical scrolling.
    Both,
}

/// Scrollbar visibility policy for [`ScrollArea`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollbarMode {
    /// Floating scrollbar shown when content overflows (egui `VisibleWhenNeeded`).
    #[default]
    AutoHide,
    /// Scrollbar always visible (`AlwaysVisible`).
    Always,
    /// Scrollbar hidden while wheel/drag scrolling still works (`AlwaysHidden`).
    Hidden,
}

/// Token-styled scroll container wrapping `egui::ScrollArea` with multi-axis
/// support, reduced-motion handling, offset control, and `Role::ScrollView`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::ScrollArea::new(ui, "log_scroll")
///     .max_height(120.0)
///     .accessible_label("Build log")
///     .show(ui, &t, |ui| {
///         for i in 0..8 {
///             ui.label(format!("Line {i}"));
///         }
///     });
/// let _ = resp.state_offset;
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct ScrollArea<'a> {
    id: egui::Id,
    axis: ScrollAxis,
    scrollbar: ScrollbarMode,
    max_height: Option<f32>,
    max_width: Option<f32>,
    auto_shrink: [bool; 2],
    offset_override: Option<Vec2>,
    accessible_label: Option<&'a str>,
}

/// Result returned by [`ScrollArea::show`].
#[must_use]
pub struct ScrollAreaResponse<R> {
    /// Inner closure return value.
    pub inner: R,
    /// Current scroll offset in points.
    pub state_offset: Vec2,
    /// Measured size of the scrolled content.
    pub content_size: Vec2,
    /// Visible viewport rectangle.
    pub inner_rect: Rect,
}

impl<'a> ScrollArea<'a> {
    /// Create a scroll area scoped to `ui` with a stable `id_source`.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            axis: ScrollAxis::default(),
            scrollbar: ScrollbarMode::default(),
            max_height: None,
            max_width: None,
            auto_shrink: [false, false],
            offset_override: None,
            accessible_label: None,
        }
    }

    /// Choose `Vertical`, `Horizontal`, or `Both` scroll axes.
    pub fn axis(mut self, axis: ScrollAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Choose scrollbar visibility (`AutoHide`, `Always`, or `Hidden`).
    pub fn scrollbar(mut self, mode: ScrollbarMode) -> Self {
        self.scrollbar = mode;
        self
    }

    /// Limit the viewport height in points.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    /// Limit the viewport width in points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(0.0));
        self
    }

    /// Configure `[horizontal, vertical]` auto-shrink behaviour.
    pub fn auto_shrink(mut self, shrink: [bool; 2]) -> Self {
        self.auto_shrink = shrink;
        self
    }

    /// Programmatically set the scroll offset for this frame.
    pub fn scroll_offset(mut self, offset: Vec2) -> Self {
        self.offset_override = Some(offset);
        self
    }

    /// Set the accessible name for the `ScrollView` region.
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = Some(label);
        self
    }

    /// Render the scroll area.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollAreaResponse<R> {
        let dirs = match self.axis {
            ScrollAxis::Vertical => [false, true],
            ScrollAxis::Horizontal => [true, false],
            ScrollAxis::Both => [true, true],
        };
        let visibility = match self.scrollbar {
            ScrollbarMode::AutoHide => egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
            ScrollbarMode::Always => egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
            ScrollbarMode::Hidden => egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
        };

        let out = ui
            .scope_builder(
                UiBuilder::new()
                    .id_salt(self.id.with("region"))
                    .accessibility_role(egui::Role::ScrollView),
                |ui| {
                    if let Some(label) = self.accessible_label {
                        crate::a11y::set_name(ui.ctx(), ui.unique_id(), label);
                    }
                    let scroll_style = &mut ui.spacing_mut().scroll;
                    scroll_style.bar_width = t.sizes.scrollbar_width;
                    scroll_style.floating = self.scrollbar == ScrollbarMode::AutoHide;
                    scroll_style.bar_inner_margin = t.spacing.s1;
                    scroll_style.bar_outer_margin = t.spacing.half;
                    ui.visuals_mut().widgets.inactive.bg_fill = t
                        .colors
                        .border_strong
                        .gamma_multiply(t.opacity.scroll_handle);
                    ui.visuals_mut().widgets.hovered.bg_fill = t.colors.border_strong;
                    ui.visuals_mut().widgets.active.bg_fill = t.colors.primary;

                    let mut area = egui::ScrollArea::new(dirs)
                        .id_salt(self.id)
                        .scroll_bar_visibility(visibility)
                        .auto_shrink(self.auto_shrink)
                        .animated(!crate::motion::reduced(ui.ctx()));
                    if let Some(h) = self.max_height {
                        area = area.max_height(h);
                    }
                    if let Some(w) = self.max_width {
                        area = area.max_width(w);
                    }
                    if let Some(offset) = self.offset_override {
                        area = area.scroll_offset(offset);
                    }
                    area.show(ui, add_contents)
                },
            )
            .inner;

        ScrollAreaResponse {
            inner: out.inner,
            state_offset: out.state.clamped_offset(),
            content_size: out.content_size,
            inner_rect: out.inner_rect,
        }
    }
}

/// A vertically scrollable body bounded by its allocated viewport. Compose
/// after [`docked_footer`](crate::components::docked_footer) so content cannot
/// push persistent actions off-screen.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::scrollable_content(ui, &t, "inspector_body", |ui| {
///     ui.label("Scrollable inspector body");
/// });
/// # });
/// ```
pub fn scrollable_content<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let max_h = ui.available_height().max(0.0);
    ScrollArea::new(ui, id_source)
        .axis(ScrollAxis::Vertical)
        .max_height(max_h)
        .auto_shrink([false, false])
        .show(ui, t, add_contents)
        .inner
}
