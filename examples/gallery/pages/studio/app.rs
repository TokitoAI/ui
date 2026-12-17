//! App pieces: the header with billing extras, save status, inline gates,
//! CAD tool buttons, the suggestion card and drag and drop.
use super::super::super::c;
use super::{last_choice, with_state};
use eframe::egui;
use tokito_ui::components::paint_phosphor_glyph;
use tokito_ui::studio::*;
use tokito_ui::{icons, Tokens};

#[derive(Clone)]
struct Header {
    name: String,
    editing: bool,
}

impl Default for Header {
    fn default() -> Self {
        Self {
            name: "Power supply".to_owned(),
            editing: false,
        }
    }
}

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Studio app", None);
    ui.add_space(t.spacing.s2_5);
    header(ui, t);
    ui.add_space(t.spacing.s2);
    gates(ui, t);
    ui.add_space(t.spacing.s2);
    tools(ui, t);
    ui.add_space(t.spacing.s2);
    suggestion(ui, t);
    ui.add_space(t.spacing.s2);
    dragging(ui, t);
}

fn header(ui: &mut egui::Ui, t: &Tokens) {
    ui.label("Header with the usage ring, the plan line and the attention dot");
    let orgs = [AccountOrg::new("personal", "Personal", true)];
    let info = AccountInfo::new("Joel Libni", "joel@example.com", &orgs);
    let mut plan = AccountPlanLine::new(PlanIcon::Mark, "Pro plan", "Payment failed");
    plan.hint_ink = Some(t.colors.destructive);
    let mut usage = UsageRing::for_window(85, false, false);
    usage.label = Some("58 left");
    let mut extras = AccountExtras::default();
    extras.plan_line = Some(plan);
    extras.usage = Some(usage);
    extras.attention = true;
    let status = SaveStatusView::new(
        icons::ph::CLOUD_CHECK,
        Some("Saved"),
        SaveTone::Neutral,
        false,
    );
    with_state(ui, "header", |ui, h: &mut Header| {
        let out = studio_header_with(
            ui,
            t,
            &mut h.name,
            &mut h.editing,
            Some(&status),
            "gallery_studio_header",
            &AccountSlot::SignedIn(info),
            &extras,
        );
        if out.open_billing {
            last_choice(ui, "header", Some("Plan & billing".to_owned()));
        }
    });
    last_choice(ui, "header", None);

    ui.label("Save status on its own");
    let attention = SaveStatusView::new(
        icons::ph::CLOUD_WARNING,
        Some("A change wasn't added"),
        SaveTone::Attention,
        false,
    );
    if save_status(ui, t, "gallery_save_alone", &attention).clicked() {
        last_choice(ui, "save_status", Some("Save status".to_owned()));
    }
    last_choice(ui, "save_status", None);
}

fn gates(ui: &mut egui::Ui, t: &Tokens) {
    ui.label("Inline gate: plain, and with a link beside the button");
    ui.scope(|ui| {
        ui.set_max_width(t.spacing.s8 * 14.0);
        if inline_gate(
            ui,
            t,
            icons::ph::SPARKLE,
            "Sign in to continue",
            "Your message is kept while you sign in.",
            Some("It takes about a minute."),
            "Sign in",
        ) {
            last_choice(ui, "gate", Some("Sign in".to_owned()));
        }
        ui.add_space(t.spacing.s2);
        let mut gate = InlineGate::new(
            "You've used this week's 12 credits",
            "Upgrade, or wait until Monday.",
        );
        gate.button = Some((c::ButtonKind::Primary, "Upgrade"));
        gate.link = Some("See usage");
        let out = inline_gate_with(ui, t, gate);
        if out.button {
            last_choice(ui, "gate", Some("Upgrade".to_owned()));
        }
        if out.link {
            last_choice(ui, "gate", Some("See usage".to_owned()));
        }
        last_choice(ui, "gate", None);
    });
}

fn tools(ui: &mut egui::Ui, t: &Tokens) {
    ui.label("CAD tool buttons: the plain one, then size and variant options");
    with_state(ui, "tool", |ui, picked: &mut usize| {
        ui.horizontal(|ui| {
            if cad_tool_button(
                ui,
                t,
                t.sizes.control_tall,
                *picked == 0,
                "Select",
                paint_phosphor_glyph(icons::ph::CURSOR),
            )
            .clicked()
            {
                *picked = 0;
            }
            for (i, (name, key, size, variant)) in [
                ("Wire", "W", CadToolSize::Sm, CadToolVariant::Default),
                ("Label", "L", CadToolSize::Md, CadToolVariant::Outline),
                ("Place", "P", CadToolSize::Lg, CadToolVariant::Outline),
            ]
            .into_iter()
            .enumerate()
            {
                let opts = CadToolButtonOptions::new(name)
                    .shortcut(key)
                    .selected(*picked == i + 1)
                    .size(size)
                    .variant(variant);
                if cad_tool_button_with(
                    ui,
                    t,
                    ("gallery_tool", name),
                    opts,
                    paint_phosphor_glyph(icons::ph::PEN_NIB),
                )
                .clicked()
                {
                    *picked = i + 1;
                }
            }
        });
    });
}

fn suggestion(ui: &mut egui::Ui, t: &Tokens) {
    ui.label("Suggestion card");
    let ops = [
        SuggestionOpRow::new("Place U5 (TPS62130) at (120, 140)", "AI model"),
        SuggestionOpRow::new("Connect U5.VOUT to net 3V3", "AI model"),
    ];
    ui.scope(|ui| {
        ui.set_max_width(t.spacing.s8 * 14.0);
        with_state(
            ui,
            "suggestion",
            |ui, (state, phase): &mut (SuggestionCardState, u8)| {
                let status = match phase {
                    0 => SuggestionCardStatus::Pending,
                    1 => SuggestionCardStatus::AppliedAll,
                    _ => SuggestionCardStatus::Discarded,
                };
                match suggestion_card(ui, t, "Add a regulator", status, &ops, state) {
                    Some(SuggestionCardAction::ApplySelected) => *phase = 1,
                    Some(SuggestionCardAction::DiscardAll) => *phase = 2,
                    _ => {}
                }
                if *phase != 0
                    && c::text_button(
                        ui,
                        t,
                        c::ButtonKind::Secondary,
                        "Propose again",
                        t.sizes.control_sm,
                    )
                    .clicked()
                {
                    *phase = 0;
                }
            },
        );
    });
}

fn dragging(ui: &mut egui::Ui, t: &Tokens) {
    ui.label("Drag a card onto the folder; a trash row with Restore");
    ui.scope(|ui| {
        ui.set_max_width(t.spacing.s8 * 14.0);
        let _ = drag_source(ui, "gallery_drag_card", 7_u32, |ui| {
            ui.label("Bench supply (drag me)");
        });
        let (rect, over) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), t.sizes.control_tall),
            egui::Sense::hover(),
        );
        ui.painter().rect_stroke(
            rect,
            t.radius.rounding_sm(),
            egui::Stroke::new(t.sizes.stroke, t.colors.border),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Archive",
            egui::FontId::proportional(t.typography.label),
            t.colors.muted_foreground,
        );
        if over.dnd_hover_payload::<u32>().is_some() {
            drop_highlight(ui, t, rect);
        }
        if over.dnd_release_payload::<u32>().is_some() {
            last_choice(ui, "drag", Some("Dropped on Archive".to_owned()));
        }
        ui.add_space(t.spacing.s2);
        if action_row(
            ui,
            t,
            icons::ph::TRASH,
            "Bench supply",
            "Moved to the trash 2 days ago",
            "Restore",
        )
        .clicked()
        {
            last_choice(ui, "drag", Some("Restore".to_owned()));
        }
        last_choice(ui, "drag", None);
    });
}
