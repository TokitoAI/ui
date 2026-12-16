use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Response, Sense, Stroke, TextStyle, Ui};

/// One row in the [`conversation_sidebar`](crate::studio::conversation_sidebar) list.
///
/// Two-line layout: title (bold when `selected`) + relative time on top,
/// muted preview snippet underneath. Set `workshop = true` to paint a globe
/// glyph beside the title for the cross-design Workshop thread.
pub fn thread_row(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    preview: &str,
    time: &str,
    selected: bool,
    workshop: bool,
) -> Response {
    let h = t.sizes.row_height_lg;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), h)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::Button, title);
    crate::a11y::selected(&response, selected);
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let fill = if selected {
        t.colors.primary_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.colors.card_hover, hv)
    };
    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    // Active row: 1px accent border turns the soft wash into a defined card
    // instead of a muddy slab (matches the active tab pill).
    if selected {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.primary),
            egui::StrokeKind::Outside,
        );
    }

    let pad = t.spacing.s2;
    let inner = rect.shrink2(vec2(pad + t.spacing.s1, pad));
    let painter = ui.painter().with_clip_rect(inner);
    let mut top = inner.left_top();
    let title_y = top.y + t.spacing.s2;
    let preview_y = top.y + t.sizes.control_compact;

    if workshop {
        painter.text(
            pos2(top.x, title_y),
            egui::Align2::LEFT_CENTER,
            icons::ph::GLOBE,
            icons::font(t.typography.label),
            if selected {
                t.colors.primary
            } else {
                t.colors.subtle_foreground
            },
        );
        top.x += t.sizes.icon_button;
    }
    // Selected vs unselected uses the row's wash (`primary_soft`) as the
    // signal; title text stays the same ink either way for legibility.
    let time_font = TextStyle::Small.resolve(ui.style());
    let time_width = if time.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(
                time.to_owned(),
                time_font.clone(),
                crate::tokens::TEXTURE_TINT,
            )
            .size()
            .x
            + t.spacing.s2
    };
    let title_width = (inner.right() - time_width - top.x).max(0.0);
    painter.text(
        pos2(top.x, title_y),
        egui::Align2::LEFT_CENTER,
        truncate_for(ui, title, TextStyle::Body, title_width),
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );

    // Time right-aligned on the top row.
    painter.text(
        pos2(inner.right(), title_y),
        egui::Align2::RIGHT_CENTER,
        time,
        time_font,
        t.colors.muted_foreground,
    );

    // Preview -- single-line, hard truncate.
    painter.text(
        pos2(inner.left(), preview_y),
        egui::Align2::LEFT_CENTER,
        truncate_for(ui, preview, TextStyle::Small, inner.width()),
        TextStyle::Small.resolve(ui.style()),
        if selected {
            t.colors.subtle_foreground
        } else {
            t.colors.muted_foreground
        },
    );

    response
}

fn truncate_for(ui: &Ui, s: &str, text_style: TextStyle, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = one_line.trim();
    if s.is_empty() {
        return String::new();
    }
    let style = text_style.resolve(ui.style());
    let galley =
        ui.painter()
            .layout_no_wrap(s.to_string(), style.clone(), crate::tokens::TEXTURE_TINT);
    if galley.size().x <= max_w {
        return s.to_string();
    }
    let mut buf = String::new();
    for ch in s.chars() {
        buf.push(ch);
        let g = ui.painter().layout_no_wrap(
            format!("{buf}…"),
            style.clone(),
            crate::tokens::TEXTURE_TINT,
        );
        if g.size().x > max_w {
            buf.pop();
            buf.push('…');
            return buf;
        }
    }
    buf
}
