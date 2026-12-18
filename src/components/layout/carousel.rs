//! A carousel that shows one or more slides at a time and steps through them.
//!
//! [`Carousel`] draws the viewport, the previous and next buttons, optional dot
//! indicators and an optional autoplay toggle. The caller keeps the active slide
//! in a [`CarouselState`] and draws each slide in a closure. [`CarouselLabels`]
//! holds every accessible name so an app can localise them. Reach for it for a
//! gallery or a row of cards that does not fit at once, and give it a fixed
//! [`height`](Carousel::height).

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Align2, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, UiBuilder,
};
use std::hash::Hash;

/// Slide progression axis for a [`Carousel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CarouselOrientation {
    /// Horizontal slide track.
    #[default]
    Horizontal,
    /// Vertical slide track.
    Vertical,
}

/// Placement of Previous / Next controls for a [`Carousel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CarouselControls {
    /// Controls sit outside the viewport edges.
    #[default]
    Outside,
    /// Controls float inset over the viewport edges.
    Overlay,
    /// No built-in controls; caller drives [`CarouselState`] directly.
    None,
}

/// Localisable accessible labels for [`Carousel`] controls.
///
/// Defaults to English via [`CarouselLabels::english`] / [`Default::default`].
/// Override any field to localise or customise control names.
///
/// ```
/// let mut labels = tokito_ui::components::CarouselLabels::english();
/// labels.previous_slide = "Diapositiva anterior";
/// labels.next_slide = "Siguiente diapositiva";
/// assert_eq!(labels.previous_slide, "Diapositiva anterior");
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CarouselLabels<'a> {
    /// Accessible name for the Previous control (default `"Previous slide"`).
    pub previous_slide: &'a str,
    /// Accessible name for the Next control (default `"Next slide"`).
    pub next_slide: &'a str,
    /// Accessible name for the autoplay button when paused (default `"Start automatic slide show"`).
    pub start_autoplay: &'a str,
    /// Accessible name for the autoplay button when running (default `"Stop automatic slide show"`).
    pub stop_autoplay: &'a str,
    /// Prefix for indicator dot names, formatted as `"{go_to_slide_prefix} {n}"` (default `"Go to slide"`).
    pub go_to_slide_prefix: &'a str,
    /// Accessible name for the dot indicator `TabList` (default `"Slide pagination"`).
    pub slide_pagination: &'a str,
}

impl Default for CarouselLabels<'static> {
    fn default() -> Self {
        Self::english()
    }
}

impl<'a> CarouselLabels<'a> {
    /// Default English control labels.
    pub const fn english() -> CarouselLabels<'static> {
        CarouselLabels {
            previous_slide: "Previous slide",
            next_slide: "Next slide",
            start_autoplay: "Start automatic slide show",
            stop_autoplay: "Stop automatic slide show",
            go_to_slide_prefix: "Go to slide",
            slide_pagination: "Slide pagination",
        }
    }
}

/// Caller-owned slide index and autoplay state for [`Carousel`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CarouselState {
    /// Zero-based active slide index.
    pub index: usize,
    /// `true` when automatic slide progression is paused by the user.
    pub autoplay_paused: bool,
}

impl CarouselState {
    /// Create state starting at `index` with autoplay unpaused.
    #[must_use]
    pub fn new(index: usize) -> Self {
        Self {
            index,
            autoplay_paused: false,
        }
    }

    /// Returns `true` if autoplay is paused.
    #[must_use]
    pub fn is_autoplay_paused(&self) -> bool {
        self.autoplay_paused
    }

    /// Pause or resume autoplay.
    pub fn set_autoplay_paused(&mut self, paused: bool) {
        self.autoplay_paused = paused;
    }

    /// Toggle autoplay between paused and running.
    pub fn toggle_autoplay(&mut self) {
        self.autoplay_paused = !self.autoplay_paused;
    }

    /// Returns `true` if stepping backwards is permitted.
    #[must_use]
    pub fn can_prev(&self, count: usize, loop_slides: bool) -> bool {
        count > 1 && (loop_slides || self.index > 0)
    }

    /// Returns `true` if stepping forwards is permitted.
    #[must_use]
    pub fn can_next(&self, count: usize, loop_slides: bool) -> bool {
        count > 1 && (loop_slides || self.index + 1 < count)
    }

    /// Advance one slide backward. Returns `true` if `index` changed.
    pub fn prev(&mut self, count: usize, loop_slides: bool) -> bool {
        if !self.can_prev(count, loop_slides) {
            return false;
        }
        if self.index == 0 {
            self.index = count - 1;
        } else {
            self.index -= 1;
        }
        true
    }

    /// Advance one slide forward. Returns `true` if `index` changed.
    pub fn next(&mut self, count: usize, loop_slides: bool) -> bool {
        if !self.can_next(count, loop_slides) {
            return false;
        }
        if self.index + 1 >= count {
            self.index = 0;
        } else {
            self.index += 1;
        }
        true
    }
}

/// Slide carousel with horizontal/vertical tracks, smooth reduced-motion-aware
/// offset transitions, drag/swipe navigation, loop mode, multi-slide views,
/// Prev/Next buttons, dot indicators, RTL mirroring, and WAI-ARIA Carousel
/// keyboard and AccessKit semantics.
///
/// Pass the slide count and a closure that draws slide `index`. The carousel
/// keeps `state.index` inside the valid range. With
/// [`items_per_view`](Carousel::items_per_view) above 1 the carousel steps one
/// slide at a time and has one position, and one dot, for each start slide
/// that still fills the viewport.
///
/// # Keyboard
///
/// While the viewport, a button or a dot has focus, the arrow keys step to the
/// previous and next slide: Left and Right for a horizontal carousel (mirrored in
/// RTL), Up and Down for a vertical one. Stepping wraps at the ends only with
/// [`loop_slides`](Carousel::loop_slides). Home goes to the first slide and End to
/// the last. The buttons and dots are Tab stops, and Enter or Space activates them.
/// Keyboard and button navigation pause autoplay.
///
/// # Accessibility
///
/// The carousel is a `Role::Region` named by
/// [`accessible_label`](Carousel::accessible_label) (default "Carousel") with the
/// role description "carousel". Each visible slide is a group with the role
/// description "slide" and the name "n of count". The previous, next and
/// autoplay controls are buttons named from [`CarouselLabels`]. Dots form a
/// `Role::TabList` named by `slide_pagination`, and each is a `Role::Tab`
/// "Go to slide n" that reports selected and, for the current one,
/// `aria-current`. Disabled controls are reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut state = tokito_ui::components::CarouselState::new(0);
/// let resp = tokito_ui::components::Carousel::new(ui, "gallery_carousel")
///     .height(120.0)
///     .show_dots(true)
///     .show(ui, &t, &mut state, 3, |ui, idx| {
///         ui.label(format!("Slide {}", idx + 1));
///     });
/// let _ = resp.changed;
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Carousel<'a> {
    id: egui::Id,
    orientation: CarouselOrientation,
    controls: CarouselControls,
    show_dots: bool,
    loop_slides: bool,
    items_per_view: usize,
    gap: Option<f32>,
    height: Option<f32>,
    autoplay_interval: Option<f32>,
    pause_on_hover: bool,
    pause_on_focus: bool,
    allow_autoplay_under_reduced_motion: bool,
    accessible_label: &'a str,
    labels: CarouselLabels<'a>,
}

/// Result returned by [`Carousel::show`].
#[must_use]
pub struct CarouselResponse {
    /// Outer region response.
    pub response: Response,
    /// Active zero-based slide index after interaction this frame.
    pub index: usize,
    /// `true` if the active slide changed this frame.
    pub changed: bool,
    /// `true` if autoplay is actively advancing (not paused, hovered, focused, or suppressed by reduced motion).
    pub autoplay_active: bool,
}

impl<'a> Carousel<'a> {
    /// Creates a carousel with a stable `id_source`. It is horizontal with outside buttons, no dots, no loop, no autoplay and one slide per view.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            orientation: CarouselOrientation::default(),
            controls: CarouselControls::default(),
            show_dots: false,
            loop_slides: false,
            items_per_view: 1,
            gap: None,
            height: None,
            autoplay_interval: None,
            pause_on_hover: true,
            pause_on_focus: true,
            allow_autoplay_under_reduced_motion: false,
            accessible_label: "Carousel",
            labels: CarouselLabels::english(),
        }
    }

    /// Select horizontal or vertical slide axis.
    pub fn orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Choose `Outside`, `Overlay`, or `None` Prev/Next buttons.
    pub fn controls(mut self, controls: CarouselControls) -> Self {
        self.controls = controls;
        self
    }

    /// Show dot indicators below the carousel.
    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Wrap from the last slide back to the first (and vice versa).
    pub fn loop_slides(mut self, loop_slides: bool) -> Self {
        self.loop_slides = loop_slides;
        self
    }

    /// Number of slides visible simultaneously in the viewport (minimum `1`).
    pub fn items_per_view(mut self, count: usize) -> Self {
        self.items_per_view = count.max(1);
        self
    }

    /// Spacing between slides (defaults to `tokens.spacing.s3`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// Explicit viewport height (defaults to `tokens.sizes.menu_scroll_height`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(1.0));
        self
    }

    /// Accessible label for the carousel landmark (`Role::Region`).
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = label;
        self
    }

    /// Override the localisable accessible labels for Previous, Next, Play/Pause,
    /// indicator dots, and the dot `TabList` (defaults to [`CarouselLabels::english`]).
    pub fn labels(mut self, labels: CarouselLabels<'a>) -> Self {
        self.labels = labels;
        self
    }

    /// Enable automatic slide advancement every `interval_secs` seconds.
    ///
    /// Renders a Play/Pause toggle button (`"Start automatic slide show"` /
    /// `"Stop automatic slide show"`), pauses on hover, focus, or manual slide
    /// navigation, and stays paused under reduced motion unless
    /// [`Self::allow_autoplay_under_reduced_motion`] is set or the user presses Play.
    pub fn autoplay(mut self, interval_secs: f32) -> Self {
        self.autoplay_interval = Some(interval_secs.max(0.1));
        self
    }

    /// Pause autoplay while the pointer hovers over the carousel (default `true`).
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    /// Pause autoplay while any carousel control has keyboard focus (default `true`).
    pub fn pause_on_focus(mut self, pause: bool) -> Self {
        self.pause_on_focus = pause;
        self
    }

    /// Allow autoplay to run by default even when reduced motion is active (default `false`).
    pub fn allow_autoplay_under_reduced_motion(mut self, allow: bool) -> Self {
        self.allow_autoplay_under_reduced_motion = allow;
        self
    }

    /// Draws the carousel for `slide_count` slides, calling `add_slide` with each visible slide's index.
    ///
    /// It updates `state` when the user steps or drags, and reports that in [`CarouselResponse`].
    pub fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        state: &mut CarouselState,
        slide_count: usize,
        mut add_slide: impl FnMut(&mut Ui, usize),
    ) -> CarouselResponse {
        let max_index = slide_count.saturating_sub(self.items_per_view.min(slide_count.max(1)));
        let page_count = max_index + 1;
        if slide_count > 0 {
            state.index = state.index.min(max_index);
        } else {
            state.index = 0;
        }
        let original = state.index;
        let enabled = ui.is_enabled();
        let rtl = crate::theme::is_rtl(ui.ctx());
        let gap = self.gap.unwrap_or(t.spacing.s3);
        let viewport_h = self.height.unwrap_or(t.sizes.menu_scroll_height);
        let btn_side = t.sizes.control_sm;
        let mut autoplay_active = false;

        let region_resp = crate::a11y::group(
            ui,
            self.id,
            egui::Role::Region,
            self.accessible_label,
            |ui| {
                let uid = ui.unique_id();
                crate::a11y::node_by_id(ui.ctx(), uid, |n| {
                    n.set_role_description("carousel".to_owned());
                });

                let (prev_glyph, next_glyph) = match self.orientation {
                    CarouselOrientation::Horizontal => (
                        crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_LEFT),
                        crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT),
                    ),
                    CarouselOrientation::Vertical => (icons::ph::CARET_UP, icons::ph::CARET_DOWN),
                };

                let prev_id = self.id.with("prev");
                let next_id = self.id.with("next");
                let play_id = self.id.with("autoplay_toggle");
                let viewport_id = self.id.with("viewport");
                let drag_key = self.id.with("drag_px");
                let last_tick_key = self.id.with("autoplay_last_tick");
                let rm_override_key = self.id.with("autoplay_rm_override");

                let mut user_interacted = false;
                let mut any_hovered = false;

                // Handle keyboard navigation when viewport or any control has focus.
                let focused = ui.memory(|m| m.focused());
                let carousel_focused = focused.is_some_and(|fid| {
                    fid == viewport_id
                        || fid == prev_id
                        || fid == next_id
                        || fid == play_id
                        || (0..page_count).any(|i| fid == self.id.with(("dot", i)))
                });
                if enabled && carousel_focused && !crate::keyboard::composing(ui.ctx()) {
                    let (prev_key, next_key) = match (self.orientation, rtl) {
                        (CarouselOrientation::Horizontal, true) => {
                            (Key::ArrowRight, Key::ArrowLeft)
                        }
                        (CarouselOrientation::Horizontal, false) => {
                            (Key::ArrowLeft, Key::ArrowRight)
                        }
                        (CarouselOrientation::Vertical, _) => (Key::ArrowUp, Key::ArrowDown),
                    };
                    ui.input_mut(|i| {
                        if i.consume_key(Modifiers::NONE, next_key) {
                            state.next(page_count, self.loop_slides);
                            user_interacted = true;
                        } else if i.consume_key(Modifiers::NONE, prev_key) {
                            state.prev(page_count, self.loop_slides);
                            user_interacted = true;
                        } else if i.consume_key(Modifiers::NONE, Key::Home) {
                            state.index = 0;
                            user_interacted = true;
                        } else if i.consume_key(Modifiers::NONE, Key::End) {
                            state.index = max_index;
                            user_interacted = true;
                        }
                    });
                }

                let mut render_viewport =
                    |ui: &mut Ui,
                     state: &mut CarouselState,
                     avail_w: f32,
                     overlay_controls: bool,
                     user_interacted: &mut bool,
                     any_hovered: &mut bool| {
                        let (vp_rect, _) = ui.allocate_exact_size(
                            vec2(avail_w.max(t.sizes.target_size), viewport_h),
                            Sense::hover(),
                        );
                        let vp_resp = ui.interact(
                            vp_rect,
                            viewport_id,
                            if enabled {
                                Sense::drag()
                            } else {
                                Sense::hover()
                            },
                        );
                        if vp_resp.hovered() || ui.rect_contains_pointer(vp_rect) {
                            *any_hovered = true;
                        }

                        // Pointer swipe/drag support.
                        let mut drag_offset =
                            ui.data(|d| d.get_temp::<f32>(drag_key).unwrap_or(0.0));
                        let slide_extent = match self.orientation {
                            CarouselOrientation::Horizontal => ((vp_rect.width()
                                - gap * (self.items_per_view - 1) as f32)
                                / self.items_per_view as f32)
                                .max(1.0),
                            CarouselOrientation::Vertical => ((vp_rect.height()
                                - gap * (self.items_per_view - 1) as f32)
                                / self.items_per_view as f32)
                                .max(1.0),
                        };
                        let stride = slide_extent + gap;

                        if enabled && vp_resp.dragged() {
                            let d = vp_resp.drag_delta();
                            let delta = match (self.orientation, rtl) {
                                (CarouselOrientation::Horizontal, true) => -d.x,
                                (CarouselOrientation::Horizontal, false) => d.x,
                                (CarouselOrientation::Vertical, _) => d.y,
                            };
                            drag_offset += delta;
                            *user_interacted = true;
                            ui.data_mut(|d| d.insert_temp(drag_key, drag_offset));
                        } else if vp_resp.drag_stopped() {
                            let threshold = t.sizes.control_lg.min(slide_extent * 0.5);
                            if drag_offset < -threshold {
                                state.next(page_count, self.loop_slides);
                                *user_interacted = true;
                            } else if drag_offset > threshold {
                                state.prev(page_count, self.loop_slides);
                                *user_interacted = true;
                            }
                            drag_offset = 0.0;
                            ui.data_mut(|d| d.insert_temp(drag_key, 0.0f32));
                        }

                        let target_offset = state.index as f32 * stride;
                        let anim_offset = crate::motion::value(
                            ui.ctx(),
                            self.id.with("offset"),
                            target_offset,
                            t.motion.base,
                        ) - drag_offset;

                        for i in 0..slide_count {
                            let slide_start = i as f32 * stride - anim_offset;
                            let srect = match (self.orientation, rtl) {
                                (CarouselOrientation::Horizontal, true) => Rect::from_min_size(
                                    pos2(
                                        vp_rect.right() - slide_start - slide_extent,
                                        vp_rect.top(),
                                    ),
                                    vec2(slide_extent, vp_rect.height()),
                                ),
                                (CarouselOrientation::Horizontal, false) => Rect::from_min_size(
                                    pos2(vp_rect.left() + slide_start, vp_rect.top()),
                                    vec2(slide_extent, vp_rect.height()),
                                ),
                                (CarouselOrientation::Vertical, _) => Rect::from_min_size(
                                    pos2(vp_rect.left(), vp_rect.top() + slide_start),
                                    vec2(vp_rect.width(), slide_extent),
                                ),
                            };
                            if !srect.intersects(vp_rect) {
                                continue;
                            }
                            let sid = self.id.with(("slide", i));
                            let mut child = ui.new_child(
                                UiBuilder::new()
                                    .id_salt(sid)
                                    .max_rect(srect)
                                    .layout(crate::theme::vertical(ui.ctx()))
                                    .accessibility_role(egui::Role::Group),
                            );
                            child.set_clip_rect(srect.intersect(vp_rect).intersect(ui.clip_rect()));
                            let cuid = child.unique_id();
                            crate::a11y::node_by_id(ui.ctx(), cuid, |n| {
                                n.set_role_description("slide".to_owned());
                                n.set_label(format!("{} of {slide_count}", i + 1));
                            });
                            add_slide(&mut child, i);
                        }

                        if overlay_controls {
                            let inset = t.spacing.s2;
                            let (prev_pos, next_pos) = match (self.orientation, rtl) {
                                (CarouselOrientation::Horizontal, true) => (
                                    pos2(
                                        vp_rect.right() - inset - btn_side * 0.5,
                                        vp_rect.center().y,
                                    ),
                                    pos2(
                                        vp_rect.left() + inset + btn_side * 0.5,
                                        vp_rect.center().y,
                                    ),
                                ),
                                (CarouselOrientation::Horizontal, false) => (
                                    pos2(
                                        vp_rect.left() + inset + btn_side * 0.5,
                                        vp_rect.center().y,
                                    ),
                                    pos2(
                                        vp_rect.right() - inset - btn_side * 0.5,
                                        vp_rect.center().y,
                                    ),
                                ),
                                (CarouselOrientation::Vertical, _) => (
                                    pos2(
                                        vp_rect.center().x,
                                        vp_rect.top() + inset + btn_side * 0.5,
                                    ),
                                    pos2(
                                        vp_rect.center().x,
                                        vp_rect.bottom() - inset - btn_side * 0.5,
                                    ),
                                ),
                            };
                            let prev_rect =
                                Rect::from_center_size(prev_pos, vec2(btn_side, btn_side));
                            let pr = draw_carousel_btn_at(
                                ui,
                                t,
                                prev_rect,
                                prev_id,
                                prev_glyph,
                                self.labels.previous_slide,
                                enabled && state.can_prev(page_count, self.loop_slides),
                            );
                            if pr.hovered() {
                                *any_hovered = true;
                            }
                            if pr.clicked() {
                                state.prev(page_count, self.loop_slides);
                                *user_interacted = true;
                            }
                            let next_rect =
                                Rect::from_center_size(next_pos, vec2(btn_side, btn_side));
                            let nr = draw_carousel_btn_at(
                                ui,
                                t,
                                next_rect,
                                next_id,
                                next_glyph,
                                self.labels.next_slide,
                                enabled && state.can_next(page_count, self.loop_slides),
                            );
                            if nr.hovered() {
                                *any_hovered = true;
                            }
                            if nr.clicked() {
                                state.next(page_count, self.loop_slides);
                                *user_interacted = true;
                            }
                        }
                    };

                match self.controls {
                    CarouselControls::Outside => match self.orientation {
                        CarouselOrientation::Horizontal => {
                            let total_w = ui.available_width();
                            let vp_w = (total_w - (btn_side + t.spacing.s2) * 2.0)
                                .max(t.sizes.target_size);
                            ui.allocate_ui_with_layout(
                                vec2(total_w, self.height.unwrap_or(btn_side).max(btn_side)),
                                crate::theme::horizontal(ui.ctx(), Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = t.spacing.s2;
                                    let pr = draw_carousel_btn(
                                        ui,
                                        t,
                                        prev_id,
                                        prev_glyph,
                                        self.labels.previous_slide,
                                        enabled && state.can_prev(page_count, self.loop_slides),
                                        btn_side,
                                    );
                                    if pr.hovered() {
                                        any_hovered = true;
                                    }
                                    if pr.clicked() {
                                        state.prev(page_count, self.loop_slides);
                                        user_interacted = true;
                                    }
                                    render_viewport(
                                        ui,
                                        state,
                                        vp_w,
                                        false,
                                        &mut user_interacted,
                                        &mut any_hovered,
                                    );
                                    let nr = draw_carousel_btn(
                                        ui,
                                        t,
                                        next_id,
                                        next_glyph,
                                        self.labels.next_slide,
                                        enabled && state.can_next(page_count, self.loop_slides),
                                        btn_side,
                                    );
                                    if nr.hovered() {
                                        any_hovered = true;
                                    }
                                    if nr.clicked() {
                                        state.next(page_count, self.loop_slides);
                                        user_interacted = true;
                                    }
                                },
                            );
                        }
                        CarouselOrientation::Vertical => {
                            let avail_w = ui.available_width();
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = t.spacing.s2;
                                let pr = draw_carousel_btn(
                                    ui,
                                    t,
                                    prev_id,
                                    prev_glyph,
                                    self.labels.previous_slide,
                                    enabled && state.can_prev(page_count, self.loop_slides),
                                    btn_side,
                                );
                                if pr.hovered() {
                                    any_hovered = true;
                                }
                                if pr.clicked() {
                                    state.prev(page_count, self.loop_slides);
                                    user_interacted = true;
                                }
                                render_viewport(
                                    ui,
                                    state,
                                    avail_w,
                                    false,
                                    &mut user_interacted,
                                    &mut any_hovered,
                                );
                                let nr = draw_carousel_btn(
                                    ui,
                                    t,
                                    next_id,
                                    next_glyph,
                                    self.labels.next_slide,
                                    enabled && state.can_next(page_count, self.loop_slides),
                                    btn_side,
                                );
                                if nr.hovered() {
                                    any_hovered = true;
                                }
                                if nr.clicked() {
                                    state.next(page_count, self.loop_slides);
                                    user_interacted = true;
                                }
                            });
                        }
                    },
                    CarouselControls::Overlay => {
                        let avail_w = ui.available_width();
                        render_viewport(
                            ui,
                            state,
                            avail_w,
                            true,
                            &mut user_interacted,
                            &mut any_hovered,
                        );
                    }
                    CarouselControls::None => {
                        let avail_w = ui.available_width();
                        render_viewport(
                            ui,
                            state,
                            avail_w,
                            false,
                            &mut user_interacted,
                            &mut any_hovered,
                        );
                    }
                }

                let show_play = self.autoplay_interval.is_some() && page_count > 1;
                let show_dots = self.show_dots && page_count > 1;
                let reduced = crate::motion::reduced(ui.ctx());
                let rm_override = ui.data(|d| d.get_temp::<bool>(rm_override_key).unwrap_or(false));
                let suppressed_by_rm =
                    reduced && !self.allow_autoplay_under_reduced_motion && !rm_override;

                if show_dots || show_play {
                    ui.add_space(t.spacing.s2);
                    let dot_hit = t.sizes.target_size;
                    let dots_w = if show_dots {
                        page_count as f32 * dot_hit
                            + (page_count.saturating_sub(1)) as f32 * t.spacing.s1
                    } else {
                        0.0
                    };
                    let play_w = if show_play {
                        t.sizes.target_size + if show_dots { t.spacing.s2 } else { 0.0 }
                    } else {
                        0.0
                    };
                    let pad = ((ui.available_width() - (dots_w + play_w)) * 0.5).max(0.0);
                    ui.horizontal(|ui| {
                        ui.add_space(pad);
                        ui.spacing_mut().item_spacing.x = t.spacing.s2;
                        if show_play {
                            let effectively_paused = state.autoplay_paused || suppressed_by_rm;
                            let glyph = if effectively_paused {
                                icons::ph::PLAY
                            } else {
                                icons::ph::PAUSE
                            };
                            let label = if effectively_paused {
                                self.labels.start_autoplay
                            } else {
                                self.labels.stop_autoplay
                            };
                            let pr = draw_carousel_btn(
                                ui,
                                t,
                                play_id,
                                glyph,
                                label,
                                enabled,
                                t.sizes.target_size,
                            );
                            if pr.hovered() {
                                any_hovered = true;
                            }
                            if enabled && pr.clicked() {
                                if effectively_paused {
                                    state.autoplay_paused = false;
                                    if reduced && !self.allow_autoplay_under_reduced_motion {
                                        ui.data_mut(|d| d.insert_temp(rm_override_key, true));
                                    }
                                } else {
                                    state.autoplay_paused = true;
                                    ui.data_mut(|d| d.insert_temp(rm_override_key, false));
                                }
                                let now = ui.input(|i| i.time);
                                ui.data_mut(|d| d.insert_temp(last_tick_key, now));
                            }
                        }
                        if show_dots {
                            ui.spacing_mut().item_spacing.x = t.spacing.s1;
                            crate::a11y::group(
                                ui,
                                self.id.with("dots"),
                                egui::Role::TabList,
                                self.labels.slide_pagination,
                                |ui| {
                                    for i in 0..page_count {
                                        let active = i == state.index;
                                        let (rect, _) = ui.allocate_exact_size(
                                            vec2(dot_hit, dot_hit),
                                            Sense::hover(),
                                        );
                                        let resp = ui.interact(
                                            rect,
                                            self.id.with(("dot", i)),
                                            if enabled {
                                                Sense::click()
                                            } else {
                                                Sense::hover()
                                            },
                                        );
                                        if resp.hovered() {
                                            any_hovered = true;
                                        }
                                        crate::a11y::describe(
                                            &resp,
                                            egui::Role::Tab,
                                            &format!(
                                                "{} {}",
                                                self.labels.go_to_slide_prefix,
                                                i + 1
                                            ),
                                        );
                                        crate::a11y::selected(&resp, active);
                                        if active {
                                            crate::a11y::node(&resp, |n| {
                                                n.set_aria_current(
                                                    egui::accesskit::AriaCurrent::True,
                                                );
                                            });
                                        }
                                        if !enabled {
                                            crate::a11y::disabled(&resp);
                                        }
                                        let hv = if enabled {
                                            crate::motion::hover(ui, resp.id, resp.hovered())
                                        } else {
                                            0.0
                                        };
                                        let dot_color = if !enabled {
                                            t.colors.disabled_foreground
                                        } else if active {
                                            t.colors.primary
                                        } else {
                                            lerp_color(
                                                t.colors.border_strong,
                                                t.colors.foreground,
                                                hv,
                                            )
                                        };
                                        let dot_r = if active {
                                            t.spacing.s1 + t.sizes.stroke
                                        } else {
                                            t.spacing.s1
                                        };
                                        ui.painter().circle_filled(rect.center(), dot_r, dot_color);
                                        crate::focus::ring(ui, &resp);
                                        if enabled && resp.hovered() {
                                            ui.ctx()
                                                .set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if enabled && resp.clicked() {
                                            state.index = i;
                                            user_interacted = true;
                                        }
                                    }
                                },
                            );
                        }
                    });
                }

                // Autoplay timer: pauses on hover, focus, user interaction, or reduced motion.
                if let Some(interval) = self.autoplay_interval {
                    let now = ui.input(|i| i.time);
                    if user_interacted {
                        state.autoplay_paused = true;
                        ui.data_mut(|d| d.insert_temp(last_tick_key, now));
                    } else {
                        let rm_blocked = reduced
                            && !self.allow_autoplay_under_reduced_motion
                            && !ui.data(|d| d.get_temp::<bool>(rm_override_key).unwrap_or(false));
                        let hovered_pause = self.pause_on_hover && any_hovered;
                        let focused_pause = self.pause_on_focus && carousel_focused;
                        let can_advance = enabled
                            && page_count > 1
                            && !state.autoplay_paused
                            && !rm_blocked
                            && !hovered_pause
                            && !focused_pause
                            && state.can_next(page_count, self.loop_slides);
                        if can_advance {
                            autoplay_active = true;
                            let last = ui.data(|d| d.get_temp::<f64>(last_tick_key));
                            match last {
                                None => {
                                    ui.data_mut(|d| d.insert_temp(last_tick_key, now));
                                    ui.ctx().request_repaint_after(
                                        std::time::Duration::from_secs_f32(interval),
                                    );
                                }
                                Some(prev_t) => {
                                    let elapsed = now - prev_t;
                                    if elapsed >= f64::from(interval) {
                                        state.next(page_count, self.loop_slides);
                                        ui.data_mut(|d| d.insert_temp(last_tick_key, now));
                                        ui.ctx().request_repaint_after(
                                            std::time::Duration::from_secs_f32(interval),
                                        );
                                    } else {
                                        let rem = (f64::from(interval) - elapsed).max(0.02) as f32;
                                        ui.ctx().request_repaint_after(
                                            std::time::Duration::from_secs_f32(rem),
                                        );
                                    }
                                }
                            }
                        } else {
                            // Keep timestamp fresh while suspended so resume waits a full interval.
                            ui.data_mut(|d| d.insert_temp(last_tick_key, now));
                        }
                    }
                }
            },
        )
        .response;

        CarouselResponse {
            response: region_resp,
            index: state.index,
            changed: state.index != original,
            autoplay_active,
        }
    }
}

fn draw_carousel_btn(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    glyph: &str,
    label: &str,
    enabled: bool,
    side: f32,
) -> Response {
    let (rect, _) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(side, side)), Sense::hover());
    draw_carousel_btn_at(ui, t, rect, id, glyph, label, enabled)
}

fn draw_carousel_btn_at(
    ui: &mut Ui,
    t: &Tokens,
    rect: Rect,
    id: egui::Id,
    glyph: &str,
    label: &str,
    enabled: bool,
) -> Response {
    let resp = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    crate::a11y::button(&resp, label);
    if !enabled {
        crate::a11y::disabled(&resp);
    }
    let hv = if enabled {
        crate::motion::hover(ui, resp.id, resp.hovered())
    } else {
        0.0
    };
    // Opaque in every state: the arrows float over a slide, and a see-through disc reads as hollow.
    let fill = lerp_color(t.colors.popover, t.colors.card_hover, hv);
    let border = if !enabled {
        lerp_color(t.colors.popover, t.colors.border, t.opacity.disabled)
    } else {
        lerp_color(t.colors.border, t.colors.border_strong, hv)
    };
    let ink = if !enabled {
        t.colors.disabled_foreground
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };
    let radius = egui::CornerRadius::same((rect.width().min(rect.height()) * 0.5) as u8);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        icons::font(t.sizes.icon_sm),
        ink,
    );
    crate::focus::ring(ui, &resp);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
