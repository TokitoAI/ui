//! Prices for a settings row's control slot and a dialog's total.
use crate::theme::text_format;
use crate::Tokens;
use egui::text::LayoutJob;
use egui::{Response, Sense, Ui};

/// A price in a settings row's control slot: `main` at 13 / 500 in `foreground`,
/// then `sub` at 12 in `subtle_foreground` ("₹2,478 a month" + "· incl. GST").
/// Either may be empty. It is not interactive and is read as one label.
///
/// ```
/// # use tokito_ui::{studio::{price_value}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// price_value(ui, &t, "₹2,478 a month", "· incl. GST");
/// # });
/// ```
pub fn price_value(ui: &mut Ui, t: &Tokens, main: &str, sub: &str) -> Response {
    price_job(
        ui,
        t,
        main,
        sub,
        t.typography.label,
        t.typography.weight_medium,
    )
}

/// A dialog's total price: `main` at the `title` size (20) / 600 in `foreground`, then `sub` at 12 in `subtle_foreground`.
/// Either may be empty. It is not interactive and is read as one label.
/// Use it once per dialog, for the number the person pays.
///
/// ```
/// # use tokito_ui::{studio::{price_value_large}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// price_value_large(ui, &t, "₹1,785", "for 1,500 credits");
/// # });
/// ```
pub fn price_value_large(ui: &mut Ui, t: &Tokens, main: &str, sub: &str) -> Response {
    price_job(
        ui,
        t,
        main,
        sub,
        t.typography.title,
        t.typography.weight_semibold,
    )
}

fn price_job(
    ui: &mut Ui,
    t: &Tokens,
    main: &str,
    sub: &str,
    main_size: f32,
    main_weight: f32,
) -> Response {
    let mut job = LayoutJob::default();
    job.append(
        main,
        0.0,
        text_format(main_size, t.colors.foreground, main_weight),
    );
    if !sub.is_empty() {
        let gap = if main.is_empty() { 0.0 } else { t.spacing.s1 };
        job.append(
            sub,
            gap,
            text_format(
                t.typography.small,
                t.colors.subtle_foreground,
                t.typography.weight_regular,
            ),
        );
    }
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(g.size(), Sense::hover());
    let said = format!("{main} {sub}");
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, said.trim()));
    ui.painter().galley(rect.min, g, t.colors.foreground);
    response
}
