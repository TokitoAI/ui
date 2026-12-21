//! Billing pieces: usage meter, ring, summary and note, plan options, the
//! pill link, and the quiet price and link lines.
use super::super::super::c;
use super::{last_choice, with_state};
use eframe::egui;
use tokito_ui::studio::*;
use tokito_ui::Tokens;

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Billing", None);
    ui.add_space(t.spacing.s2_5);
    let column = t.spacing.s8 * 14.0;

    ui.label("Usage ring: quiet, accent, warning, danger, top-up, with a count");
    ui.horizontal(|ui| {
        for (used, exhausted, topup, label) in [
            (20, false, false, None),
            (60, false, false, None),
            (85, false, false, Some("58 left")),
            (100, true, false, Some("0 left")),
            (100, false, true, Some("372 top-up")),
        ] {
            let mut ring = UsageRing::for_window(used, exhausted, topup);
            ring.label = label;
            let _ = usage_ring(ui, t, ring);
        }
    });
    ui.add_space(t.spacing.s2);

    ui.label("Header usage button, its summary popover, and the composer note");
    ui.horizontal(|ui| {
        with_state(ui, "usage_open", |ui, open: &mut bool| {
            let mut ring = UsageRing::for_window(35, false, false);
            ring.label = Some("412 left");
            let button = usage_ring_button(ui, t, ring, *open);
            let mut summary =
                UsageSummary::new("Pro · credits this week", "412", " of 635 left", 35);
            summary.reset_text = "Resets Mon 5:30 AM";
            summary.right_text = "35% used";
            c::popover(&button, "gallery_usage_summary", t.spacing.s8 * 8.0, |ui| {
                usage_summary(ui, t, summary);
            });
            *open = button.clicked() != *open;
        });
    });
    let mut note_ring = UsageRing::for_window(90, false, false);
    note_ring.label = Some("58 left");
    let _ = usage_note(
        ui,
        t,
        note_ring,
        "58 credits left this week",
        "· resets Mon 5:30 AM",
    );
    ui.add_space(t.spacing.s2);

    ui.label("Usage meter in a card: current, and nearly used up");
    ui.scope(|ui| {
        ui.set_max_width(column);
        settings_card(ui, t, |ui| {
            let mut quiet = UsageMeter::new("This week", "412", "635", 35);
            quiet.reset_text = "Resets Mon 5:30 AM";
            quiet.right_text = "35% used";
            let _ = usage_meter(ui, t, quiet);
            let mut warn = UsageMeter::new("Team credits this week", "58", "635", 91);
            warn.reset_text = "Resets Mon 5:30 AM";
            warn.right_text = "91% used";
            let _ = usage_meter(ui, t, warn);
        });
    });
    ui.add_space(t.spacing.s2);

    ui.label("Pill link: neutral, warning, danger");
    ui.horizontal(|ui| {
        let mut neutral = PillLink::new("Pro plan", PillTone::Neutral);
        neutral.icon = Some(PlanIcon::Mark);
        let mut warning = PillLink::new("Pro · ends Dec 28", PillTone::Warning);
        warning.icon = Some(PlanIcon::Mark);
        let danger = PillLink::new("Pro · payment failed", PillTone::Danger);
        for pill in [neutral, warning, danger] {
            if pill_link(ui, t, pill).clicked() {
                last_choice(ui, "billing", Some(pill.text.to_owned()));
            }
        }
    });
    ui.add_space(t.spacing.s2);

    ui.label("Plan options: one, and a pair");
    ui.scope(|ui| {
        ui.set_max_width(column);
        let free = PlanOption::new(
            PlanIcon::for_key("free"),
            "Free",
            "₹0",
            "forever",
            PlanButton::new(c::ButtonKind::Secondary, "Current plan"),
        );
        let mut pro = PlanOption::new(
            PlanIcon::for_key("pro"),
            "Pro",
            "₹2,100",
            "a month + GST",
            PlanButton::new(c::ButtonKind::Primary, "Upgrade to Pro"),
        );
        pro.badge = Some("Recommended");
        pro.tax_line = Some("₹2,478 a month incl. GST");
        pro.features = &["635 credits a week", "Priority generation"];
        pro.recommended = true;
        pro.hint = Some("Cancel any time");
        let mut disabled = free;
        disabled.button.enabled = false;
        if plan_option(ui, t, disabled).clicked() {
            last_choice(ui, "billing", Some("Free".to_owned()));
        }
        ui.add_space(t.spacing.s2);
        let [left, right] = plan_option_pair(ui, t, free, pro);
        if left.clicked() || right.clicked() {
            last_choice(ui, "billing", Some("Plan button".to_owned()));
        }
    });
    last_choice(ui, "billing", None);
    ui.add_space(t.spacing.s2);

    ui.label("Price, quiet link and quiet line in settings rows");
    ui.scope(|ui| {
        ui.set_max_width(column);
        settings_card(ui, t, |ui| {
            let mut price = SettingsRow::default();
            price.label = "Pro";
            let _ = settings_row(ui, t, price, |ui| {
                let _ = price_value(ui, t, "₹2,478 a month", "· incl. GST");
            });
            let mut link = SettingsRow::default();
            link.label = "Checkout";
            let _ = settings_row(ui, t, link, |ui| {
                let _ = quiet_link(ui, t, "Reopen checkout");
            });
        });
        let _ = quiet_line(ui, t, "Projects are in your personal organization for now.");
        ui.add_space(t.spacing.s2);
        ui.label("Dialog total");
        let _ = price_value_large(ui, t, "₹1,785", "for 1,500 credits");
    });
}
