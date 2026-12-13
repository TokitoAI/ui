//! Renders the billing primitives to PNGs at 2 pixels per point, to compare
//! against the S5c mock (TokitoAI/tokito#1447). Nothing asserts on pixels: it
//! needs a GPU adapter and the app's Inter Variable font, so it only runs when
//! asked:
//!
//! ```text
//! TOKITO_RENDER_DIR=/some/dir TOKITO_INTER=/path/to/InterVar.ttf \
//!   cargo test --lib billing_visual -- --ignored
//! ```

use crate::billing::*;
use crate::brand::{plan_icon, Plan, PlanIcon};
use crate::components::{self as c, BannerKind, ButtonKind, ButtonSize, InlineGate};
use crate::menu::{menu_row, menu_separator, MenuRow};
use crate::settings::*;
use crate::Tokens;
use egui::{vec2, Vec2};
use egui_kittest::Harness;
use std::path::PathBuf;
use std::sync::Arc;

fn out_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("TOKITO_RENDER_DIR")?);
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    crate::theme::add_phosphor(&mut fonts);
    if let Some(path) = std::env::var_os("TOKITO_INTER") {
        let bytes = std::fs::read(path).expect("read Inter");
        fonts
            .font_data
            .insert("inter".into(), Arc::new(egui::FontData::from_owned(bytes)));
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "inter".into());
    }
    fonts
}

fn render(
    dir: &std::path::Path,
    name: &str,
    dark: bool,
    size: Vec2,
    mut f: impl FnMut(&mut egui::Ui, &Tokens),
) {
    let t = if dark {
        Tokens::dark()
    } else {
        Tokens::light()
    };
    let mut first = true;
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(2.0)
        .with_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .wgpu()
        .build_ui(move |ui| {
            if first {
                first = false;
                ui.ctx().set_fonts(fonts());
                crate::theme::apply(ui.ctx(), &t);
                return;
            }
            let r = ui.max_rect();
            ui.painter().rect_filled(r, 0.0, t.bg_chrome);
            let inner = r.shrink(24.0);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            child.spacing_mut().item_spacing.y = 0.0;
            f(&mut child, &t);
        });
    for _ in 0..10 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    let img = h.render().expect("render");
    img.save(dir.join(name)).expect("save png");
}

const W: f32 = 556.0 + 48.0;

fn plan_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    plan: Plan,
    name: &str,
    badge: Option<RowBadge<'_>>,
    desc: &str,
    right: impl FnOnce(&mut egui::Ui),
) {
    settings_row(
        ui,
        t,
        SettingsRow {
            label: name,
            description: Some(desc),
            prominent: true,
            leading: Some(Leading::Plan {
                icon: PlanIcon::Bundled(plan),
                size: 28.0,
            }),
            badge,
            ..Default::default()
        },
        right,
    );
}

#[test]
#[ignore = "renders PNGs; needs a GPU adapter and TOKITO_RENDER_DIR"]
fn billing_visual() {
    let Some(dir) = out_dir() else { return };

    // Plan card in every billing state.
    render(&dir, "plan-states.png", true, vec2(W, 980.0), |ui, t| {
        settings_page(ui, t, "Plan & billing", |ui| {
            settings_section_first(ui, t, "Free");
            settings_card(ui, t, |ui| {
                plan_row(ui, t, Plan::Free, "Free", None, "12 credits a week", |ui| {
                    c::text_button_sized(
                        ui,
                        t,
                        ButtonKind::Primary,
                        ButtonSize::Sm,
                        "Upgrade to Pro",
                    );
                });
            });
            settings_section(ui, t, "Activating / waiting");
            settings_card(ui, t, |ui| {
                plan_row(
                    ui,
                    t,
                    Plan::Pro,
                    "Pro",
                    Some(RowBadge { kind: BannerKind::Accent, text: "Activating", spinner: true }),
                    "Finish paying in your browser. This page updates by itself when Razorpay confirms, usually within seconds.",
                    |ui| {
                        c::icon_text_button_sized(ui, t, ButtonKind::Secondary, ButtonSize::Sm, crate::icons::ph::ARROW_SQUARE_OUT, "Reopen checkout");
                    },
                );
                plan_row(
                    ui,
                    t,
                    Plan::Pro,
                    "Pro",
                    Some(RowBadge {
                        kind: BannerKind::Info,
                        text: "Waiting for payment",
                        spinner: false,
                    }),
                    "If you've paid, confirmation can take a minute. Checked 2 min ago.",
                    |ui| {
                        c::icon_text_button_sized(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            ButtonSize::Sm,
                            crate::icons::ph::ARROW_CLOCKWISE,
                            "Refresh",
                        );
                        ui.add_space(4.0);
                        quiet_link(ui, t, "Reopen checkout");
                    },
                );
            });
            settings_section(ui, t, "Active");
            settings_card(ui, t, |ui| {
                plan_row(
                    ui,
                    t,
                    Plan::Pro,
                    "Pro",
                    None,
                    "Renews on Jan 13, 2027",
                    |ui| {
                        price_value(ui, t, "₹2,478", "a month · incl. GST");
                    },
                );
                settings_row(
                    ui,
                    t,
                    SettingsRow {
                        label: "Cancel plan",
                        description: Some("You keep Pro until Jan 13, 2027, then move to Free."),
                        ..Default::default()
                    },
                    |ui| {
                        c::text_button_sized(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            ButtonSize::Sm,
                            "Cancel plan…",
                        );
                    },
                );
                settings_row(
                    ui,
                    t,
                    SettingsRow {
                        label: "Cancel Pro?",
                        description: Some("Your plan stays active until Jan 13, 2027. Then you move to Free (12 a week). Your projects aren't affected. This can't be undone."),
                        ..Default::default()
                    },
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        c::text_button_sized(ui, t, ButtonKind::Secondary, ButtonSize::Sm, "Keep Pro");
                        c::text_button_sized(ui, t, ButtonKind::Danger, ButtonSize::Sm, "Cancel plan");
                    },
                );
            });
            settings_section(ui, t, "Cancelling / past due / paused / lapsed");
            settings_card(ui, t, |ui| {
                plan_row(
                    ui,
                    t,
                    Plan::Pro,
                    "Pro",
                    Some(RowBadge {
                        kind: BannerKind::Warning,
                        text: "Cancelling",
                        spinner: false,
                    }),
                    "Ends on Jan 13, 2027. Then you move to Free.",
                    |ui| {
                        price_value(ui, t, "₹2,478", "a month · incl. GST");
                    },
                );
                plan_row(
                    ui, t, Plan::Pro, "Pro",
                    Some(RowBadge { kind: BannerKind::Danger, text: "Payment failed", spinner: false }),
                    "Your Dec 13 payment didn't go through. Razorpay will retry and has emailed you a link to pay. Pro stays on until Jan 20.",
                    |ui| { price_value(ui, t, "₹2,478", "a month · incl. GST"); },
                );
                plan_row(
                    ui, t, Plan::Pro, "Pro",
                    Some(RowBadge { kind: BannerKind::Info, text: "Paused", spinner: false }),
                    "Payments are on hold, so you have the Free allowance of 12 credits a week. Check your email from Razorpay to update your payment method.",
                    |_| {},
                );
                plan_row(
                    ui,
                    t,
                    Plan::Free,
                    "Free",
                    None,
                    "Your Pro plan ended on Dec 2, 2026.",
                    |ui| {
                        c::text_button_sized(
                            ui,
                            t,
                            ButtonKind::Primary,
                            ButtonSize::Sm,
                            "Subscribe again",
                        );
                    },
                );
            });
            settings_footnote(
                ui,
                t,
                "Payments go through Razorpay. Receipts are emailed to joel@tokito.dev.",
            );
        });
    });

    // The plan picker.
    render(&dir, "plans.png", true, vec2(W, 560.0), |ui, t| {
        settings_section_note(ui, t, "Plans", "Charged monthly in INR");
        let features_free = ["12 credits a week", "Local projects, no account needed"];
        let features_pro = [
            "635 credits a week, 50× Free",
            "Pay by card or UPI Autopay",
            "Cancel any time; Pro runs to the end of the paid month",
        ];
        plan_option_pair(
            ui,
            t,
            PlanOption {
                icon: PlanIcon::Bundled(Plan::Free),
                name: "Free",
                badge: Some("Current plan"),
                price: "₹0",
                unit: "forever",
                tax_line: None,
                features: &features_free,
                button: PlanButton {
                    kind: ButtonKind::Secondary,
                    label: "Current plan",
                    enabled: false,
                    busy: false,
                },
                hint: None,
                error: None,
                recommended: false,
            },
            PlanOption {
                icon: PlanIcon::Bundled(Plan::Pro),
                name: "Pro",
                badge: None,
                price: "₹2,100",
                unit: "a month + GST",
                tax_line: Some("₹2,478 a month with 18% GST · about $25"),
                features: &features_pro,
                button: PlanButton {
                    kind: ButtonKind::Primary,
                    label: "Upgrade to Pro · ₹2,478/mo incl. GST",
                    enabled: true,
                    busy: false,
                },
                hint: Some("Opens Razorpay checkout in your browser"),
                error: Some("Payments are unavailable right now. Try again in a few minutes."),
                recommended: true,
            },
        );
        ui.add_space(12.0);
        settings_card(ui, t, |ui| {
            settings_row(
                ui,
                t,
                SettingsRow {
                    label: "Team",
                    description: Some("Per seat, with one credit pool for the organization."),
                    leading: Some(Leading::Plan {
                        icon: PlanIcon::Bundled(Plan::Team),
                        size: 24.0,
                    }),
                    ..Default::default()
                },
                |ui| {
                    row_badge(
                        ui,
                        t,
                        RowBadge {
                            kind: BannerKind::Info,
                            text: "Coming soon",
                            spinner: false,
                        },
                    );
                },
            );
        });
    });

    // The credits card in its states.
    render(&dir, "credits.png", true, vec2(W, 900.0), |ui, t| {
        let meter =
            |ui: &mut egui::Ui, used: u8, left: &str, exhausted: bool, topup: bool, stale: bool| {
                let level = UsageLevel::from(used, exhausted, topup);
                let right = format!("{used}% used");
                usage_meter(
                    ui,
                    t,
                    UsageMeter {
                        label: "This week",
                        left,
                        total: "635",
                        used_percent: used,
                        level,
                        reset_text: "Resets Mon 5:30 AM",
                        right_text: if stale { "Updating…" } else { &right },
                        right_spinner: stale,
                        stale,
                    },
                );
            };
        settings_section_first(ui, t, "Credits");
        settings_card(ui, t, |ui| {
            meter(ui, 35, "412", false, false, false);
            meter(ui, 62, "241", false, false, false);
            meter(ui, 91, "58", false, false, false);
        });
        settings_footnote(ui, t, "AI runs, live part prices and BOM pricing use credits. An AI run costs 1 to 14, depending on its size.");
        ui.add_space(16.0);
        settings_card(ui, t, |ui| {
            meter(ui, 100, "0", false, true, false);
            settings_row(
                ui,
                t,
                SettingsRow {
                    label: "Top-up credits",
                    description_lead: Some("120 expire on Wed, Dec 16."),
                    description: Some("The other 252 expire on Mar 2, 2027. Your runs use these until the weekly credits reset."),
                    badge: Some(RowBadge { kind: BannerKind::Warning, text: "In use", spinner: false }),
                    ..Default::default()
                },
                |ui| { price_value(ui, t, "372", ""); },
            );
            settings_row(
                ui,
                t,
                SettingsRow {
                    label: "Carried over",
                    description: Some(
                        "Your last run went slightly over. This comes out of next week's credits.",
                    ),
                    ..Default::default()
                },
                |ui| {
                    settings_value(ui, t, "3 owed");
                },
            );
        });
        ui.add_space(16.0);
        settings_card(ui, t, |ui| {
            meter(ui, 100, "0", true, false, false);
            meter(ui, 35, "412", false, false, true);
        });
        settings_footnote(
            ui,
            t,
            "AI runs are paused until Mon 5:30 AM. Your projects and the editor work as usual.",
        );
        ui.add_space(16.0);
        settings_card(ui, t, |ui| {
            settings_row(
                ui,
                t,
                SettingsRow {
                    label: "No weekly credits",
                    description: Some("Acme Labs has no plan, so runs use top-up credits only."),
                    ..Default::default()
                },
                |ui| {
                    price_value(ui, t, "1,785", "top-up");
                },
            );
        });
    });

    // Header ring, popover body, composer notes and the out-of-credits gate.
    render(&dir, "ring-gate.png", true, vec2(W, 640.0), |ui, t| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for ring in [
                UsageRing::for_window(35, false, false),
                UsageRing::for_window(62, false, false),
                UsageRing {
                    label: Some("58 left"),
                    ..UsageRing::for_window(91, false, false)
                },
                UsageRing {
                    label: Some("372 top-up"),
                    ..UsageRing::for_window(100, false, true)
                },
                UsageRing {
                    label: Some("0 left"),
                    ..UsageRing::for_window(100, true, false)
                },
                UsageRing {
                    label: Some("1,785 top-up"),
                    ..UsageRing::for_window(0, false, false)
                },
            ] {
                usage_ring_button(ui, t, ring, false);
            }
        });
        ui.add_space(16.0);
        egui::Frame::new()
            .fill(t.card)
            .stroke(egui::Stroke::new(1.0, t.border))
            .corner_radius(t.rounding_md())
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.set_width(256.0 - 8.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                usage_summary(
                    ui,
                    t,
                    UsageSummary {
                        title: "Pro · credits this week",
                        left: "412",
                        of_total: "of 635 left",
                        used_percent: 35,
                        level: UsageLevel::Quiet,
                        reset_text: "Resets Mon 5:30 AM",
                        right_text: "35% used",
                        stale: false,
                        bar: true,
                    },
                );
                menu_separator(ui, t);
                menu_row(
                    ui,
                    t,
                    MenuRow {
                        icon: Some(crate::icons::ph::CREDIT_CARD),
                        label: "Plan & billing",
                        hint: "›",
                        ..Default::default()
                    },
                );
            });
        ui.add_space(16.0);
        usage_note(
            ui,
            t,
            UsageRing::for_window(91, false, false),
            "58 credits left this week",
            "· resets Mon 5:30 AM",
        );
        ui.add_space(8.0);
        usage_note(
            ui,
            t,
            UsageRing::for_window(100, false, true),
            "Using top-up credits: 372 left",
            "· until Mon 5:30 AM",
        );
        ui.add_space(12.0);
        c::inline_gate_with(
            ui,
            t,
            InlineGate {
                glyph: None,
                title: "You've used this week's 12 credits",
                body: "A run needs at least 1; you have 0. They come back tomorrow at 5:30 AM, or Pro gives you 635 a week. Your message is kept.",
                note: None,
                button: Some((ButtonKind::Primary, "Upgrade to Pro")),
                link: Some("See usage"),
            },
        );
    });

    // Menu plan line, pills, nav dot, chip dot.
    render(&dir, "menu-pills.png", true, vec2(W, 420.0), |ui, t| {
        egui::Frame::new()
            .fill(t.card)
            .stroke(egui::Stroke::new(1.0, t.border))
            .corner_radius(t.rounding_md())
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.set_width(256.0 - 8.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                menu_row(
                    ui,
                    t,
                    MenuRow {
                        mark: Some("Personal"),
                        label: "Personal",
                        checked: true,
                        interactive: false,
                        ..Default::default()
                    },
                );
                menu_row(
                    ui,
                    t,
                    MenuRow {
                        plan: Some(PlanIcon::Bundled(Plan::Pro)),
                        label: "Pro plan",
                        hint: "412 credits left",
                        hint_ink: Some(t.text_2),
                        ..Default::default()
                    },
                );
                menu_row(
                    ui,
                    t,
                    MenuRow {
                        plan: Some(PlanIcon::Bundled(Plan::Pro)),
                        label: "Pro plan",
                        hint: "Activating…",
                        hint_ink: Some(t.text_2),
                        hint_spinner: true,
                        ..Default::default()
                    },
                );
                menu_row(
                    ui,
                    t,
                    MenuRow {
                        plan: Some(PlanIcon::Bundled(Plan::Pro)),
                        label: "Pro plan",
                        hint: "Payment failed",
                        hint_ink: Some(t.danger),
                        ..Default::default()
                    },
                );
                menu_row(
                    ui,
                    t,
                    MenuRow {
                        plan: Some(PlanIcon::Bundled(Plan::Free)),
                        label: "Free plan",
                        hint: "1,785 top-up credits",
                        hint_ink: Some(t.text_2),
                        ..Default::default()
                    },
                );
            });
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            pill_link(
                ui,
                t,
                PillLink {
                    icon: Some(PlanIcon::Bundled(Plan::Pro)),
                    text: "Pro plan",
                    tone: PillTone::Neutral,
                },
            );
            pill_link(
                ui,
                t,
                PillLink {
                    icon: Some(PlanIcon::Bundled(Plan::Free)),
                    text: "Free plan",
                    tone: PillTone::Neutral,
                },
            );
            pill_link(
                ui,
                t,
                PillLink {
                    icon: Some(PlanIcon::Bundled(Plan::Pro)),
                    text: "Pro · ends Dec 28",
                    tone: PillTone::Warning,
                },
            );
            pill_link(
                ui,
                t,
                PillLink {
                    icon: Some(PlanIcon::Bundled(Plan::Pro)),
                    text: "Pro · payment failed",
                    tone: PillTone::Danger,
                },
            );
        });
        ui.add_space(16.0);
        ui.allocate_ui(vec2(200.0, 100.0), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            c::nav_item_icon(ui, t, crate::icons::ph::BUILDINGS, "General", false);
            c::nav_item_icon_dot(
                ui,
                t,
                crate::icons::ph::CREDIT_CARD,
                "Plan & billing",
                true,
                Some(t.danger),
            );
        });
        ui.add_space(12.0);
        let orgs = [crate::account::AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let info = crate::account::AccountInfo {
            name: "Joel Libni",
            email: "joel@tokito.dev",
            orgs: &orgs,
        };
        crate::account::account_chip_attention(ui, t, &info, 220.0, false, true);
    });

    // Plan icons at every size, dark and light, plus the mark fallback.
    for dark in [true, false] {
        render(
            &dir,
            if dark {
                "icons-dark.png"
            } else {
                "icons-light.png"
            },
            dark,
            vec2(W + 140.0, 160.0),
            |ui, t| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    for plan in [Plan::Free, Plan::Pro, Plan::Team] {
                        for size in [14.0, 16.0, 24.0, 28.0, 48.0] {
                            plan_icon(ui, t, PlanIcon::Bundled(plan), size);
                        }
                        ui.add_space(10.0);
                    }
                    plan_icon(ui, t, PlanIcon::Mark, 28.0);
                    plan_icon(
                        ui,
                        t,
                        PlanIcon::Svg {
                            sha256: Plan::Team.sha256(),
                            svg: b"<svg/>",
                        },
                        28.0,
                    );
                });
            },
        );
    }
}
