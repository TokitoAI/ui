//! Text: headings, paragraphs and inline code and links.
use egui::{Color32, FontFamily, FontId, Frame, Id, Label, Margin, RichText, Sense, Ui};
use tokito_ui::{a11y, focus, theme};

use crate::content::{Inline, Rich};
use crate::layout::{Cx, Type};

/// The id under which a link to a section on the page leaves its target.
fn go_id() -> Id {
    Id::unique("tokito-ui-site-go")
}

/// The section a link asked to go to since the last call, if any.
pub fn take_go(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|d| d.remove_temp::<String>(go_id()))
}

/// Follows `href`: a `#section` scrolls, `?view=text` reloads the plain page, anything else opens in a new tab.
pub fn follow(ctx: &egui::Context, href: &str) {
    if let Some(section) = href.strip_prefix('#') {
        ctx.data_mut(|d| d.insert_temp(go_id(), section.to_owned()));
    } else if href.starts_with('?') {
        ctx.open_url(egui::OpenUrl::same_tab(href));
    } else {
        ctx.open_url(egui::OpenUrl::new_tab(href));
    }
}

/// How a run of text looks.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// The size in points.
    pub size: f32,
    /// The weight on the `wght` axis.
    pub weight: f32,
    /// The colour.
    pub color: Color32,
}

fn styled(text: &str, style: Style) -> RichText {
    theme::weight(
        RichText::new(text)
            .size(style.size)
            .color(style.color)
            .line_height(Some(style.size * Type::LINE)),
        style.weight,
    )
}

/// A heading at `level` 1 to 3, wrapped, named for assistive technology.
pub fn heading(ui: &mut Ui, cx: &Cx, level: usize, text: &str) -> egui::Response {
    let (size, spacing) = match level {
        1 => (cx.ty.h1, 1.2),
        2 => (cx.ty.h2, 1.25),
        _ => (cx.ty.h3, 1.35),
    };
    let rt = theme::weight(
        RichText::new(text)
            .size(size)
            .color(cx.t.colors.foreground)
            .line_height(Some(size * spacing)),
        cx.t.typography.weight_semibold,
    );
    let response = ui.add(Label::new(rt).wrap());
    a11y::heading(&response, text, level);
    response
}

/// A paragraph at the body size.
pub fn body(ui: &mut Ui, cx: &Cx, text: &str) -> egui::Response {
    paragraph(ui, cx, text, cx.ty.body, cx.t.colors.foreground)
}

/// A paragraph at the body size in the secondary colour.
pub fn muted(ui: &mut Ui, cx: &Cx, text: &str) -> egui::Response {
    paragraph(ui, cx, text, cx.ty.body, cx.t.colors.muted_foreground)
}

/// A paragraph at the lead size in the secondary colour.
pub fn lead(ui: &mut Ui, cx: &Cx, text: &str) -> egui::Response {
    paragraph(ui, cx, text, cx.ty.lead, cx.t.colors.muted_foreground)
}

/// Small text in the secondary colour.
pub fn caption(ui: &mut Ui, cx: &Cx, text: &str) -> egui::Response {
    paragraph(ui, cx, text, cx.ty.small, cx.t.colors.muted_foreground)
}

fn paragraph(ui: &mut Ui, cx: &Cx, text: &str, size: f32, color: Color32) -> egui::Response {
    let style = Style {
        size,
        weight: cx.t.typography.weight_regular,
        color,
    };
    ui.add(Label::new(styled(text, style)).wrap())
}

/// The small line of accent text above a heading.
pub fn eyebrow(ui: &mut Ui, cx: &Cx, text: &str) -> egui::Response {
    let style = Style {
        size: cx.ty.caption + 1.0,
        weight: cx.t.typography.weight_medium,
        color: cx.t.colors.primary,
    };
    ui.add(Label::new(styled(&text.to_uppercase(), style)).wrap())
}

/// Inline text with code spans and links, wrapped.
pub fn rich(ui: &mut Ui, cx: &Cx, text: &Rich, style: Style) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        for piece in &text.0 {
            match piece {
                Inline::Text(s) => words(ui, s, style),
                Inline::Code(s) => code(ui, cx, s, style.size),
                Inline::Link { text, href } => link(ui, cx, text, href, style),
            }
        }
    });
}

/// Plain words, each carrying its own trailing space so the line breaks between them.
fn words(ui: &mut Ui, text: &str, style: Style) {
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(' ').map_or(rest.len(), |i| i + 1);
        let (word, tail) = rest.split_at(end);
        ui.add(Label::new(styled(word, style)).selectable(true));
        rest = tail;
    }
}

fn code(ui: &mut Ui, cx: &Cx, text: &str, size: f32) {
    let t = cx.t;
    let font = FontId::new((size * 0.9).max(t.typography.mono), FontFamily::Monospace);
    let pad = t.spacing.s1_5;
    let width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), t.colors.foreground)
        .size()
        .x
        + 2.0 * pad
        + 2.0 * t.spacing.half;
    // A span goes to the next line whole when it does not fit on this one; only a span wider than the
    // whole line breaks inside.
    if width > ui.available_size_before_wrap().x {
        ui.end_row();
    }
    let fits = width <= ui.available_width();
    ui.add_space(t.spacing.half);
    Frame::new()
        .fill(t.colors.muted)
        .corner_radius(t.radius.rounding_xs())
        .inner_margin(Margin::symmetric(pad as i8, 1))
        .show(ui, |ui| {
            let label = Label::new(RichText::new(text).font(font).color(t.colors.foreground))
                .selectable(true);
            ui.add(if fits {
                label.wrap_mode(egui::TextWrapMode::Extend)
            } else {
                label.wrap()
            });
        });
    ui.add_space(t.spacing.half);
}

fn link(ui: &mut Ui, cx: &Cx, text: &str, href: &str, style: Style) {
    let rt = theme::weight(
        RichText::new(text)
            .size(style.size)
            .color(cx.t.colors.primary)
            .underline()
            .line_height(Some(style.size * Type::LINE)),
        cx.t.typography.weight_medium,
    );
    let response = ui.add(Label::new(rt).sense(Sense::click()));
    focus::ring(ui, &response);
    a11y::describe(&response, egui::Role::Link, text);
    if response.clicked() {
        follow(ui.ctx(), href);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}
