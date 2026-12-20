//! The bar across the top of an application window.
//!
//! [`AppHeader`] and [`app_header`] draw a bar with a leading, a centre and a
//! trailing slot, each filled by a closure. [`editable_title`] is a document
//! title that turns into a text field on click, for the centre slot. Reach for
//! them for the top bar of a page or tool, with a logo or menu at the start,
//! the document name in the middle and actions at the end.

use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{
    pos2, vec2, Align, Key, Layout, Modifiers, Rect, Response, Sense, Stroke, TextEdit, TextStyle,
    Ui, UiBuilder,
};
use std::hash::Hash;

/// Configurable product-neutral application header bar (`Role::Banner`) with
/// leading, centre, and trailing slots, optional bottom divider, and RTL mirroring.
///
/// The bar is `sizes.header_height` tall unless [`height`](AppHeader::height) says
/// otherwise, fills the available width on a `popover` background, and puts the
/// trailing slot against the end edge.
///
/// # Accessibility
///
/// The bar is a group with `Role::Banner`, named by the `accessible_label` given
/// to [`AppHeader::new`]. It adds no key handling: the controls in the slots
/// keep their own.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::AppHeader::new(ui, "top_bar", "Application header")
///     .bordered(true)
///     .show(
///         ui,
///         &t,
///         |ui| { ui.label("Workspace"); },
///         |ui| { ui.strong("Power supply"); },
///         |ui| { let _ = ui.button("Export"); },
///     );
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct AppHeader<'a> {
    id: egui::Id,
    label: &'a str,
    height: Option<f32>,
    bordered: bool,
}

/// Result returned by [`AppHeader::show`].
#[must_use]
pub struct AppHeaderResponse<L, C, R> {
    /// Outer banner landmark response.
    pub response: Response,
    /// Return value of the leading slot.
    pub leading: L,
    /// Return value of the centre slot.
    pub centre: C,
    /// Return value of the trailing slot.
    pub trailing: R,
}

impl<'a> AppHeader<'a> {
    /// Creates a header with a stable `id_source` and the accessible name of its banner. By default it is `sizes.header_height` tall and has no divider.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug, accessible_label: &'a str) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            label: accessible_label,
            height: None,
            bordered: false,
        }
    }

    /// Override header bar height (defaults to `tokens.sizes.header_height`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(1.0));
        self
    }

    /// Paint a bottom hairline divider beneath the header.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Draws the three slots in logical order (leading, centre, trailing) and returns what each closure returned.
    pub fn show<L, C, R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        leading: impl FnOnce(&mut Ui) -> L,
        centre: impl FnOnce(&mut Ui) -> C,
        trailing: impl FnOnce(&mut Ui) -> R,
    ) -> AppHeaderResponse<L, C, R> {
        let height = self.height.unwrap_or(t.sizes.header_height);
        let mut l_out = None;
        let mut c_out = None;
        let mut r_out = None;
        let banner = crate::a11y::group(ui, self.id, egui::Role::Banner, self.label, |ui| {
            let frame_resp = egui::Frame::new()
                .fill(t.colors.popover)
                .inner_margin(egui::Margin::symmetric(t.spacing.s3 as i8, 0))
                .show(ui, |ui| {
                    let (row, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
                    let ctx = ui.ctx().clone();
                    let rtl = crate::theme::is_rtl(&ctx);

                    let mut leading_ui = ui.new_child(
                        UiBuilder::new()
                            .id_salt(self.id.with("leading"))
                            .max_rect(row)
                            .layout(crate::theme::horizontal(&ctx, Align::Center)),
                    );
                    l_out = Some(leading(&mut leading_ui));

                    // The centre slot is centred on the bar, whatever the slots beside it hold.
                    // Its width is last frame's, so the first frame draws it a little off centre.
                    let centre_key = self.id.with("centre_w");
                    let prev_w = ui.data(|d| d.get_temp::<f32>(centre_key).unwrap_or(0.0));
                    let centre_rect = if rtl {
                        Rect::from_min_max(row.min, pos2(row.center().x + prev_w * 0.5, row.max.y))
                    } else {
                        Rect::from_min_max(pos2(row.center().x - prev_w * 0.5, row.min.y), row.max)
                    };
                    let mut centre_ui = ui.new_child(
                        UiBuilder::new()
                            .id_salt(self.id.with("centre"))
                            .max_rect(centre_rect)
                            .layout(crate::theme::horizontal(&ctx, Align::Center)),
                    );
                    c_out = Some(centre(&mut centre_ui));
                    let measured_w = centre_ui.min_rect().width();
                    if (measured_w - prev_w).abs() > 0.5 {
                        ui.data_mut(|d| d.insert_temp(centre_key, measured_w));
                        ctx.request_repaint();
                    }

                    let trailing_layout = if rtl {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    let mut trailing_ui = ui.new_child(
                        UiBuilder::new()
                            .id_salt(self.id.with("trailing"))
                            .max_rect(row)
                            .layout(trailing_layout),
                    );
                    r_out = Some(trailing(&mut trailing_ui));
                });
            if self.bordered {
                let rect = frame_resp.response.rect;
                ui.painter().line_segment(
                    [rect.left_bottom(), rect.right_bottom()],
                    Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
                );
            }
        });

        AppHeaderResponse {
            response: banner.response,
            leading: l_out.expect("leading slot ran"),
            centre: c_out.expect("centre slot ran"),
            trailing: r_out.expect("trailing slot ran"),
        }
    }
}

/// Result returned by [`editable_title`].
#[must_use]
pub struct EditableTitleResponse {
    /// Interactive button or text-edit response.
    pub response: Response,
    /// `true` on the frame Enter committed a non-empty trimmed title.
    pub committed: bool,
    /// `true` on the frame Escape cancelled editing.
    pub cancelled: bool,
}

/// Inline-editable header title: renders as a focusable button at rest and
/// switches to a single-line [`TextEdit`] when activated, restoring focus to
/// the title button on commit (Enter) or cancel (Escape).
///
/// The caller owns both `value` (the title) and `is_editing`: a click on the
/// title sets `is_editing` to `true`, and the function sets it back to `false`
/// when editing ends. `max_width` is the widest the title may be: longer text is
/// elided at rest, and the editor is at least `sizes.menu_min_width` wide.
/// `accessible_name` names what is being renamed.
///
/// # Keyboard
///
/// Tab focuses the title button and Enter or Space opens the editor. In the
/// editor, Enter commits when the trimmed text is not empty (the trimmed text is
/// stored in `value`) and returns focus to the title button. Enter on empty or
/// blank text ends editing without a commit and puts back in `value` the text it
/// held before editing began. Escape cancels, puts the same text back in `value` and returns focus to where it
/// was before editing began. Losing focus any other way ends editing and reports
/// neither commit nor cancel. Enter is left to the input method while text is
/// being composed.
///
/// # Accessibility
///
/// At rest the title is a button named "Rename {accessible_name}: {value}" and is
/// reported disabled when the `Ui` is disabled. While editing it is a
/// `Role::TextInput` named `accessible_name`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut name = "Power supply".to_owned();
/// let mut editing = false;
/// let resp = tokito_ui::components::editable_title(
///     ui,
///     &t,
///     "doc_title",
///     &mut name,
///     &mut editing,
///     240.0,
///     "Document title",
/// );
/// let _ = resp.committed;
/// # });
/// ```
pub fn editable_title(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    is_editing: &mut bool,
    max_width: f32,
    accessible_name: &str,
) -> EditableTitleResponse {
    let id = ui.make_persistent_id(id_source);
    let btn_id = id.with("btn");
    let edit_id = id.with("edit");
    let return_key = id.with("return_focus");
    let before_key = id.with("before_edit");
    let enabled = ui.is_enabled();
    let mut committed = false;
    let mut cancelled = false;

    if *is_editing && enabled {
        // The text from before the edit, kept so a blank Enter can put it back.
        let before_edit = ui.data_mut(|d| {
            d.get_temp_mut_or_insert_with(before_key, || value.clone())
                .clone()
        });
        crate::keyboard::claim_escape(ui.ctx(), edit_id);
        let edit_w = max_width.max(t.sizes.menu_min_width);
        // The editor draws the title exactly as it rests: the same inset and the same weight.
        let size = TextStyle::Body.resolve(ui.style()).size;
        let ink = ui.visuals().text_color();
        let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
            let mut job = egui::text::LayoutJob::single_section(
                text.as_str().to_owned(),
                crate::theme::text_format(size, ink, t.typography.weight_semibold),
            );
            job.wrap.max_width = wrap_width;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let edit = crate::keyboard::guard_enter(
            ui.ctx(),
            TextEdit::singleline(value)
                .id(edit_id)
                .desired_width(edit_w)
                .margin(egui::Margin::symmetric(
                    t.spacing.s1_5 as i8,
                    t.spacing.half as i8,
                ))
                .layouter(&mut layouter),
        );
        let resp = ui.add(edit);
        crate::a11y::describe(&resp, egui::Role::TextInput, accessible_name);
        crate::focus::ring(ui, &resp);

        if !resp.has_focus() && !resp.lost_focus() {
            resp.request_focus();
        }
        let esc = crate::keyboard::take_escape(ui.ctx(), edit_id);
        let enter = !crate::keyboard::composing(ui.ctx())
            && resp.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter) && i.modifiers == Modifiers::NONE);

        if esc {
            *value = before_edit;
            *is_editing = false;
            cancelled = true;
            if let Some(ret) = ui.data(|d| d.get_temp::<crate::focus::FocusReturn>(return_key)) {
                ret.restore(ui.ctx());
            } else {
                ui.memory_mut(|m| m.request_focus(btn_id));
            }
        } else if enter {
            let trimmed = value.trim().to_owned();
            if trimmed.is_empty() {
                *value = before_edit;
            } else {
                *value = trimmed;
                committed = true;
            }
            *is_editing = false;
            ui.memory_mut(|m| m.request_focus(btn_id));
        } else if resp.lost_focus() {
            *is_editing = false;
        }
        if !*is_editing {
            ui.data_mut(|d| d.remove_temp::<String>(before_key));
        }

        return EditableTitleResponse {
            response: resp,
            committed,
            cancelled,
        };
    }

    ui.data_mut(|d| d.remove_temp::<String>(before_key));
    let font = TextStyle::Body.resolve(ui.style());
    let ink_rest = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let galley = crate::theme::elided_weighted_galley(
        ui,
        value,
        font.size,
        t.typography.weight_semibold,
        ink_rest,
        (max_width - t.spacing.s3).max(t.sizes.target_size),
    );
    let desired = vec2(
        galley.size().x + t.spacing.s3,
        (galley.size().y + t.spacing.s2).max(t.sizes.control_sm),
    );
    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, desired), Sense::hover());
    let resp = ui.interact(
        rect,
        btn_id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let a11y_label = format!("Rename {accessible_name}: {value}");
    crate::a11y::button(&resp, &a11y_label);
    if !enabled {
        crate::a11y::disabled(&resp);
    }
    let hv = if enabled {
        crate::motion::hover(ui, resp.id, resp.hovered())
    } else {
        0.0
    };
    if hv > 0.0 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_xs(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let ink = if !enabled {
        t.colors.disabled_foreground
    } else {
        lerp_color(t.colors.foreground, t.colors.foreground, hv)
    };
    ui.painter().galley(
        pos2(
            rect.left() + t.spacing.s1_5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        ink,
    );
    crate::focus::ring(ui, &resp);
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if enabled && resp.clicked() {
        let ret = crate::focus::FocusReturn::capture(ui.ctx());
        ui.data_mut(|d| d.insert_temp(return_key, ret));
        *is_editing = true;
        ui.memory_mut(|m| m.request_focus(edit_id));
    }

    EditableTitleResponse {
        response: resp,
        committed,
        cancelled,
    }
}

/// Draw the leading and trailing slots against opposite edges and centre the
/// middle slot on the bar. To size content from the space left after a logo,
/// draw both in the leading slot and leave the centre slot empty.
///
/// A shorthand for [`AppHeader`] with the default height and a divider off.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// tokito_ui::components::app_header(ui, &t, "header", "Project controls",
///     |ui| { ui.label("Files"); },
///     |ui| { ui.heading("Projects"); },
///     |ui| { let _ = ui.button("Share"); });
/// # });
/// ```
pub fn app_header(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    leading: impl FnOnce(&mut Ui),
    centre: impl FnOnce(&mut Ui),
    trailing: impl FnOnce(&mut Ui),
) -> Response {
    AppHeader::new(ui, id_source, label)
        .show(ui, t, leading, centre, trailing)
        .response
}
