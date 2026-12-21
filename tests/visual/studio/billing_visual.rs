use tokito_ui::studio::*;
use tokito_ui::testing;
// Billing baselines at two pixels per point.
use tokito_ui::brand::{plan_icon, Plan, PlanIcon};
use tokito_ui::components::{BannerKind, ButtonKind, ButtonSize};
use tokito_ui::studio::InlineGate;
mod c {
    pub use tokito_ui::components::*;
    pub use tokito_ui::studio::*;
}
use egui::{vec2, Vec2};
use tokito_ui::menu::{menu_row, menu_separator, MenuRow};
use tokito_ui::Tokens;

fn render(name: &str, size: Vec2, mut f: impl FnMut(&mut egui::Ui, &Tokens)) {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(size)
            .with_pixels_per_point(2.0)
            .build_ui(|ui| {
                let r = ui.max_rect();
                ui.painter().rect_filled(r, 0.0, t.colors.popover);
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(r.shrink(t.spacing.s5)));
                child.spacing_mut().item_spacing.y = 0.0;
                f(&mut child, &t);
            });
        h.run_steps(10);
        case.snapshot(&mut h, &format!("studio/billing-{name}"));
    });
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
        {
            let mut options = SettingsRow::new(name);
            options.description = Some(desc);
            options.prominent = true;
            options.leading = Some(Leading::Plan {
                icon: PlanIcon::Bundled(plan),
                size: 28.0,
            });
            options.badge = badge;
            options
        },
        right,
    );
}

#[test]
fn billing_visual() {
    // Plan card in every billing state.
    render("plan-states", vec2(W, 1040.0), |ui, t| {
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
                    Some({let mut options=RowBadge::new(BannerKind::Accent, "Activating"); options.spinner=true; options}),
                    "Finish paying in your browser. This page updates by itself when Razorpay confirms, usually within seconds.",
                    |ui| {
                        c::icon_text_button_sized(ui, t, ButtonKind::Secondary, ButtonSize::Sm, tokito_ui::icons::ph::ARROW_SQUARE_OUT, "Reopen checkout");
                    },
                );
                plan_row(
                    ui,
                    t,
                    Plan::Pro,
                    "Pro",
                    Some({
                        let mut options = RowBadge::new(BannerKind::Info, "Waiting for payment");
                        options.spinner = false;
                        options
                    }),
                    "If you've paid, confirmation can take a minute. Checked 2 min ago.",
                    |ui| {
                        c::icon_text_button_sized(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            ButtonSize::Sm,
                            tokito_ui::icons::ph::ARROW_CLOCKWISE,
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
                    {
                        let mut options = SettingsRow::new("Cancel plan");
                        options.description =
                            Some("You keep Pro until Jan 13, 2027, then move to Free.");
                        options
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
                    {
                        let mut options = SettingsRow::new("Cancel Pro?");
                        options.description=Some("Your plan stays active until Jan 13, 2027. Then you move to Free (12 a week). Your projects aren't affected. This can't be undone.");
                        options
                    },
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        c::text_button_sized(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            ButtonSize::Sm,
                            "Keep Pro",
                        );
                        c::text_button_sized(
                            ui,
                            t,
                            ButtonKind::Danger,
                            ButtonSize::Sm,
                            "Cancel plan",
                        );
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
                    Some({
                        let mut options = RowBadge::new(BannerKind::Warning, "Cancelling");
                        options.spinner = false;
                        options
                    }),
                    "Ends on Jan 13, 2027. Then you move to Free.",
                    |ui| {
                        price_value(ui, t, "₹2,478", "a month · incl. GST");
                    },
                );
                plan_row(
                    ui, t, Plan::Pro, "Pro",
                    Some({let mut options=RowBadge::new(BannerKind::Danger, "Payment failed"); options.spinner=false; options}),
                    "Your Dec 13 payment didn't go through. Razorpay will retry and has emailed you a link to pay. Pro stays on until Jan 20.",
                    |ui| { price_value(ui, t, "₹2,478", "a month · incl. GST"); },
                );
                plan_row(
                    ui, t, Plan::Pro, "Pro",
                    Some({let mut options=RowBadge::new(BannerKind::Info, "Paused"); options.spinner=false; options}),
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
    render("plans", vec2(W, 560.0), |ui, t| {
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
            {
                let mut options =
                    PlanOption::new(PlanIcon::Bundled(Plan::Free), "Free", "₹0", "forever", {
                        let mut options = PlanButton::new(ButtonKind::Secondary, "Current plan");
                        options.enabled = false;
                        options.busy = false;
                        options
                    });
                options.badge = Some("Current plan");
                options.tax_line = None;
                options.features = &features_free;
                options.hint = None;
                options.error = None;
                options.recommended = false;
                options
            },
            {
                let mut options = PlanOption::new(
                    PlanIcon::Bundled(Plan::Pro),
                    "Pro",
                    "₹2,100",
                    "a month + GST",
                    {
                        let mut options = PlanButton::new(
                            ButtonKind::Primary,
                            "Upgrade to Pro · ₹2,478/mo incl. GST",
                        );
                        options.enabled = true;
                        options.busy = false;
                        options
                    },
                );
                options.badge = None;
                options.tax_line = Some("₹2,478 a month with 18% GST · about $25");
                options.features = &features_pro;
                options.hint = Some("Opens Razorpay checkout in your browser");
                options.error =
                    Some("Payments are unavailable right now. Try again in a few minutes.");
                options.recommended = true;
                options
            },
        );
        ui.add_space(12.0);
        settings_card(ui, t, |ui| {
            settings_row(
                ui,
                t,
                {
                    let mut options = SettingsRow::new("Team");
                    options.description =
                        Some("Per seat, with one credit pool for the organization.");
                    options.leading = Some(Leading::Plan {
                        icon: PlanIcon::Bundled(Plan::Team),
                        size: 24.0,
                    });
                    options
                },
                |ui| {
                    row_badge(ui, t, {
                        let mut options = RowBadge::new(BannerKind::Info, "Coming soon");
                        options.spinner = false;
                        options
                    });
                },
            );
        });
    });

    // The credits card in its states.
    render("credits", vec2(W, 900.0), |ui, t| {
        let meter =
            |ui: &mut egui::Ui, used: u8, left: &str, exhausted: bool, topup: bool, stale: bool| {
                let level = UsageLevel::from(used, exhausted, topup);
                let right = format!("{used}% used");
                usage_meter(ui, t, {
                    let mut options = UsageMeter::new("This week", left, "635", used);
                    options.level = level;
                    options.reset_text = "Resets Mon 5:30 AM";
                    options.right_text = if stale { "Updating…" } else { &right };
                    options.right_spinner = stale;
                    options.stale = stale;
                    options
                });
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
                {
                    let mut options = SettingsRow::new("Top-up credits");
                    options.description_lead = Some("120 expire on Wed, Dec 16.");
                    options.description=Some("The other 252 expire on Mar 2, 2027. Your runs use these until the weekly credits reset.");
                    options.badge = Some({
                        let mut options = RowBadge::new(BannerKind::Warning, "In use");
                        options.spinner = false;
                        options
                    });
                    options
                },
                |ui| {
                    price_value(ui, t, "372", "");
                },
            );
            settings_row(
                ui,
                t,
                {
                    let mut options = SettingsRow::new("Carried over");
                    options.description = Some(
                        "Your last run went slightly over. This comes out of next week's credits.",
                    );
                    options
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
                {
                    let mut options = SettingsRow::new("No weekly credits");
                    options.description =
                        Some("Acme Labs has no plan, so runs use top-up credits only.");
                    options
                },
                |ui| {
                    price_value(ui, t, "1,785", "top-up");
                },
            );
        });
    });

    // Header ring, popover body, composer notes and the out-of-credits gate.
    render("ring-gate", vec2(W, 640.0), |ui, t| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for ring in [
                UsageRing::for_window(35, false, false),
                UsageRing::for_window(62, false, false),
                {
                    let mut options = UsageRing::for_window(91, false, false);
                    options.label = Some("58 left");
                    options
                },
                {
                    let mut options = UsageRing::for_window(100, false, true);
                    options.label = Some("372 top-up");
                    options
                },
                {
                    let mut options = UsageRing::for_window(100, true, false);
                    options.label = Some("0 left");
                    options
                },
                {
                    let mut options = UsageRing::for_window(0, false, false);
                    options.label = Some("1,785 top-up");
                    options
                },
            ] {
                usage_ring_button(ui, t, ring, false);
            }
        });
        ui.add_space(16.0);
        egui::Frame::new()
            .fill(t.colors.card)
            .stroke(egui::Stroke::new(1.0, t.colors.border))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.set_width(256.0 - 8.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                usage_summary(ui, t, {
                    let mut options =
                        UsageSummary::new("Pro · credits this week", "412", "of 635 left", 35);
                    options.level = UsageLevel::Quiet;
                    options.reset_text = "Resets Mon 5:30 AM";
                    options.right_text = "35% used";
                    options.stale = false;
                    options.bar = true;
                    options
                });
                menu_separator(ui, t);
                menu_row(ui, t, {
                    let mut options = MenuRow::default();
                    options.icon = Some(tokito_ui::icons::ph::CREDIT_CARD);
                    options.label = "Plan & billing";
                    options.hint = "›";
                    options
                });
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
        let _ = c::inline_gate_with(ui, t, {
            let mut options=InlineGate::new("You've used this week's 12 credits", "A run needs at least 1; you have 0. They come back tomorrow at 5:30 AM, or Pro gives you 635 a week. Your message is kept.");
            options.glyph = None;
            options.note = None;
            options.button = Some((ButtonKind::Primary, "Upgrade to Pro"));
            options.link = Some("See usage");
            options
        });
    });

    // Menu plan line, pills, nav dot, chip dot.
    render("menu-pills", vec2(W, 420.0), |ui, t| {
        egui::Frame::new()
            .fill(t.colors.card)
            .stroke(egui::Stroke::new(1.0, t.colors.border))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.set_width(256.0 - 8.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                menu_row(ui, t, {
                    let mut options = MenuRow::default();
                    options.mark = Some("Personal");
                    options.label = "Personal";
                    options.checked = true;
                    options.interactive = false;
                    options
                });
                menu_row(ui, t, {
                    let mut options = MenuRow::default();
                    options.plan = Some(PlanIcon::Bundled(Plan::Pro));
                    options.label = "Pro plan";
                    options.hint = "412 credits left";
                    options.hint_ink = Some(t.colors.subtle_foreground);
                    options
                });
                menu_row(ui, t, {
                    let mut options = MenuRow::default();
                    options.plan = Some(PlanIcon::Bundled(Plan::Pro));
                    options.label = "Pro plan";
                    options.hint = "Activating…";
                    options.hint_ink = Some(t.colors.subtle_foreground);
                    options.hint_spinner = true;
                    options
                });
                menu_row(ui, t, {
                    let mut options = MenuRow::default();
                    options.plan = Some(PlanIcon::Bundled(Plan::Pro));
                    options.label = "Pro plan";
                    options.hint = "Payment failed";
                    options.hint_ink = Some(t.colors.destructive);
                    options
                });
                menu_row(ui, t, {
                    let mut options = MenuRow::default();
                    options.plan = Some(PlanIcon::Bundled(Plan::Free));
                    options.label = "Free plan";
                    options.hint = "1,785 top-up credits";
                    options.hint_ink = Some(t.colors.subtle_foreground);
                    options
                });
            });
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            pill_link(ui, t, {
                let mut options = PillLink::new("Pro plan", PillTone::Neutral);
                options.icon = Some(PlanIcon::Bundled(Plan::Pro));
                options
            });
            pill_link(ui, t, {
                let mut options = PillLink::new("Free plan", PillTone::Neutral);
                options.icon = Some(PlanIcon::Bundled(Plan::Free));
                options
            });
            pill_link(ui, t, {
                let mut options = PillLink::new("Pro · ends Dec 28", PillTone::Warning);
                options.icon = Some(PlanIcon::Bundled(Plan::Pro));
                options
            });
            pill_link(ui, t, {
                let mut options = PillLink::new("Pro · payment failed", PillTone::Danger);
                options.icon = Some(PlanIcon::Bundled(Plan::Pro));
                options
            });
        });
        ui.add_space(16.0);
        ui.allocate_ui(vec2(200.0, 100.0), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            c::nav_item_icon(ui, t, tokito_ui::icons::ph::BUILDINGS, "General", false);
            c::nav_item_icon_dot(
                ui,
                t,
                tokito_ui::icons::ph::CREDIT_CARD,
                "Plan & billing",
                true,
                Some(t.colors.destructive),
            );
        });
        ui.add_space(12.0);
        let orgs = [tokito_ui::studio::account::AccountOrg::new(
            "o", "Personal", true,
        )];
        let info =
            tokito_ui::studio::account::AccountInfo::new("Joel Libni", "joel@tokito.dev", &orgs);
        tokito_ui::studio::account::account_chip_attention(ui, t, &info, 220.0, false, true);
    });

    // Plan icons at every size, dark and light, plus the mark fallback.
    render("icons", vec2(W + 140.0, 160.0), |ui, t| {
        // One fixed-height row, centred, so the 14 pt icons share a centre
        // line with the 48 pt ones instead of hanging from the top.
        let row = vec2(ui.available_width(), 48.0);
        let layout = tokito_ui::theme::horizontal(ui.ctx(), egui::Align::Center);
        ui.allocate_ui_with_layout(row, layout, |ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            for plan in [Plan::Free, Plan::Pro, Plan::Team] {
                for size in [14.0, 16.0, 24.0, 28.0, 48.0] {
                    plan_icon(ui, t, PlanIcon::Bundled(plan), size);
                }
                ui.add_space(10.0);
            }
            plan_icon(ui, t, PlanIcon::Mark, 28.0);
        });
    });
}

fn price_harness(t: Tokens, large: bool) -> egui_kittest::Harness<'static> {
    let mut h = testing::builder(t)
        .with_size(vec2(400.0, 120.0))
        .build_ui(move |ui| {
            if large {
                price_value_large(ui, &t, "₹1,785", "for 1,500 credits");
            } else {
                price_value(ui, &t, "₹1,785", "for 1,500 credits");
            }
        });
    h.run_steps(4);
    h
}

const PRICE_SAID: &str = "₹1,785 for 1,500 credits";

#[test]
fn the_large_price_is_taller_than_the_row_price() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for t in [Tokens::dark(), Tokens::light()] {
        let small = price_harness(t, false)
            .get_by_role_and_label(Role::Label, PRICE_SAID)
            .rect()
            .height();
        let large = price_harness(t, true)
            .get_by_role_and_label(Role::Label, PRICE_SAID)
            .rect()
            .height();
        assert!(
            large >= small + t.typography.title - t.typography.label - 1.0,
            "large {large} vs row {small}"
        );
    }
}

#[test]
fn the_large_price_reads_as_one_label() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for t in [Tokens::dark(), Tokens::light()] {
        let h = price_harness(t, true);
        assert!(h.query_by_role_and_label(Role::Label, PRICE_SAID).is_some());
    }
}
