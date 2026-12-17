//! The type scale. Headings expose a level. Other styles are static text.
use super::TypeStyle;
use crate::tokens::Tokens;
use egui::{Color32, Response, RichText, Ui};

/// A run of text in one of the [`TypeStyle`] steps of the type scale.
///
/// The sizes, weights and inks come from the tokens, so text set this way
/// follows the theme. See [`TypeStyle`] for what each step looks like.
///
/// # Accessibility
///
/// [`TypeStyle::H1`] to [`TypeStyle::H4`] report a heading with levels 1 to
/// 4. Every other style reports a label. The text is not focusable.
///
/// ```
/// # use tokito_ui::{components::{TypeStyle, TypeText}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// TypeText::new(TypeStyle::H1, "Studio").show(ui, &t);
/// TypeText::new(TypeStyle::Muted, "Last saved a minute ago").show(ui, &t);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct TypeText<'a> {
    style: TypeStyle,
    text: &'a str,
}

impl<'a> TypeText<'a> {
    /// A `text` set in `style`.
    pub fn new(style: TypeStyle, text: &'a str) -> Self {
        Self { style, text }
    }

    /// Allocate the text and paint it. The [`Response`] senses hover only.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let Some((size, weight, color, level)) = style_metrics(self.style, t) else {
            return if self.style == TypeStyle::Blockquote {
                blockquote(ui, t, self.text)
            } else {
                inline_code(ui, t, self.text)
            };
        };
        let text = crate::theme::weight(RichText::new(self.text).size(size).color(color), weight);
        let response = ui.add(egui::Label::new(text));
        if let Some(level) = level {
            crate::a11y::heading(&response, self.text, level);
        } else {
            crate::a11y::describe(&response, egui::Role::Label, self.text);
        }
        response
    }
}

fn style_metrics(style: TypeStyle, t: &Tokens) -> Option<(f32, f32, Color32, Option<usize>)> {
    let regular = t.typography.weight_regular;
    let semibold = t.typography.weight_semibold;
    let fg = t.colors.foreground;
    Some(match style {
        TypeStyle::H1 => (t.typography.display, semibold, fg, Some(1)),
        TypeStyle::H2 => (t.typography.subtitle, semibold, fg, Some(2)),
        TypeStyle::H3 => (t.typography.label, semibold, fg, Some(3)),
        TypeStyle::H4 => (t.typography.small, semibold, fg, Some(4)),
        TypeStyle::P => (t.typography.body, regular, fg, None),
        TypeStyle::Lead => (t.typography.body, regular, t.colors.subtle_foreground, None),
        TypeStyle::Large => (t.typography.body, semibold, fg, None),
        TypeStyle::Small => (t.typography.small, regular, fg, None),
        TypeStyle::Muted => (t.typography.small, regular, t.colors.muted_foreground, None),
        TypeStyle::Blockquote | TypeStyle::InlineCode => return None,
    })
}

fn blockquote(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let response = ui
        .horizontal(|ui| {
            let rtl = crate::theme::is_rtl(ui.ctx());
            let bar = |ui: &mut Ui| {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(t.sizes.stroke, t.typography.body + t.spacing.s2),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(rect, t.radius.rounding_xs(), t.colors.border);
            };
            if rtl {
                let label = quote_label(ui, t, text);
                bar(ui);
                label
            } else {
                bar(ui);
                quote_label(ui, t, text)
            }
        })
        .inner;
    response
}

fn quote_label(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let response = ui.label(crate::theme::weight(
        RichText::new(text)
            .size(t.typography.body)
            .color(t.colors.subtle_foreground),
        t.typography.weight_regular,
    ));
    crate::a11y::describe(&response, egui::Role::Label, text);
    response
}

fn inline_code(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::monospace(t.typography.mono),
        Color32::PLACEHOLDER,
    );
    let pad = egui::vec2(t.spacing.s1, t.spacing.half);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, egui::Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter()
        .rect_filled(rect, t.radius.rounding_xs(), t.colors.card);
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        t.colors.foreground,
    );
    response
}

/// A vertical list. `ordered` numbers the rows; otherwise each row has a disc.
///
/// Each row is one line of body text with a marker (its number or a small
/// disc) at the inline start, in reading order. Rows do not wrap. The list
/// reports a list and each row a list item named by its text.
///
/// ```
/// # use tokito_ui::{components::type_list, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// type_list(ui, &t, &["Open the file", "Pick a layer", "Export"], true);
/// # });
/// ```
#[must_use]
pub fn type_list(ui: &mut Ui, t: &Tokens, items: &[&str], ordered: bool) -> Response {
    ui.scope_builder(
        egui::UiBuilder::new().accessibility_role(egui::Role::List),
        |ui| {
            for (index, item) in items.iter().enumerate() {
                let font = egui::FontId::proportional(t.typography.body);
                let galley = ui.painter().layout_no_wrap(
                    (*item).to_owned(),
                    font.clone(),
                    Color32::PLACEHOLDER,
                );
                let marker_w = t.sizes.icon_sm;
                let gap = t.spacing.s2;
                let row_h = galley.size().y.max(marker_w);
                let (rect, row) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), row_h),
                    egui::Sense::hover(),
                );
                crate::a11y::describe(&row, egui::Role::ListItem, item);
                let rtl = crate::theme::is_rtl(ui.ctx());
                let marker_x = if rtl {
                    rect.right() - marker_w
                } else {
                    rect.left()
                };
                let text_x = if rtl {
                    marker_x - gap - galley.size().x
                } else {
                    rect.left() + marker_w + gap
                };
                if ordered {
                    ui.painter().text(
                        egui::pos2(
                            if rtl { rect.right() } else { rect.left() },
                            rect.center().y,
                        ),
                        if rtl {
                            egui::Align2::RIGHT_CENTER
                        } else {
                            egui::Align2::LEFT_CENTER
                        },
                        format!("{}", index + 1),
                        font,
                        t.colors.subtle_foreground,
                    );
                } else {
                    ui.painter().circle_filled(
                        egui::pos2(marker_x + marker_w * 0.5, rect.center().y),
                        t.sizes.stroke,
                        t.colors.subtle_foreground,
                    );
                }
                ui.painter().galley(
                    egui::pos2(text_x, rect.center().y - galley.size().y * 0.5),
                    galley,
                    t.colors.foreground,
                );
            }
        },
    )
    .response
}
