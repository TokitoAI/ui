#[path = "studio/account.rs"]
mod studio_account;
#[path = "studio/app.rs"]
mod studio_app;
#[path = "studio/billing.rs"]
mod studio_billing;
#[path = "studio/chat.rs"]
mod studio_chat;
#[path = "studio/history.rs"]
mod studio_history;
#[path = "studio/presence.rs"]
mod studio_presence;
#[path = "studio/settings.rs"]
mod studio_settings;
#[cfg(feature = "splash")]
#[path = "studio/splash.rs"]
mod studio_splash;
use super::super::*;
#[cfg(feature = "splash")]
pub(crate) use studio_splash::SplashDemo;

/// Run `f` on a value the page keeps in egui's memory under `key`, so the
/// studio demos need no fields on the gallery.
fn with_state<T, R>(ui: &mut egui::Ui, key: &str, f: impl FnOnce(&mut egui::Ui, &mut T) -> R) -> R
where
    T: Clone + Default + Send + Sync + 'static,
{
    let id = egui::Id::unique(("gallery_studio", key));
    let mut value: T = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let out = f(ui, &mut value);
    ui.data_mut(|d| d.insert_temp(id, value));
    out
}

/// Say what the person chose last in the demo `key`: `chosen` replaces it.
fn last_choice(ui: &mut egui::Ui, key: &str, chosen: Option<String>) {
    with_state(ui, key, |ui, last: &mut String| {
        if let Some(chosen) = chosen {
            *last = chosen;
        }
        let said = if last.is_empty() { "nothing yet" } else { last };
        ui.weak(format!("Last choice: {said}"));
    });
}

impl Gallery {
    pub(crate) fn studio(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        studio_chat::kit(ui, t);
        // ---- chat shell preview ----
        c::section_header(ui, t, "Chat shell", None);
        ui.add_space(t.spacing.s2_5);

        // App header.
        // Header save status: the app owns the state; the widget only draws it.
        // Click it for the popover; its buttons step through the states.
        let states = [
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_CHECK,
                Some("Saved"),
                tokito_ui::studio::SaveTone::Neutral,
                false,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_ARROW_UP,
                Some("Saving"),
                tokito_ui::studio::SaveTone::Neutral,
                true,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_SLASH,
                Some("Offline, your work is safe"),
                tokito_ui::studio::SaveTone::Neutral,
                false,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_WARNING,
                Some("A change wasn't added"),
                tokito_ui::studio::SaveTone::Attention,
                false,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_CHECK,
                None,
                tokito_ui::studio::SaveTone::Neutral,
                false,
            ),
        ];
        let view = states[self.save_state % states.len()];
        let header = tokito_ui::studio::studio_header(
            ui,
            t,
            &mut self.header_project_name,
            &mut self.header_editing,
            Some(&view),
            "gallery_account",
            &tokito_ui::studio::AccountSlot::SignedIn(tokito_ui::studio::AccountInfo::new(
                "Joel Libni",
                "joel@example.com",
                &[
                    tokito_ui::studio::AccountOrg::new("personal", "Personal", true)
                        .caption("Owner · Free"),
                    tokito_ui::studio::AccountOrg::new("acme", "Acme Robotics", false)
                        .caption("Admin · Pro"),
                    tokito_ui::studio::AccountOrg::new("lab", "Lab bench", false)
                        .caption("Member · Team"),
                ],
            )),
        );
        if let Some(trigger) = &header.status_response {
            c::popover(trigger, "gallery_save_status", 220.0, |ui| {
                if c::text_button(
                    ui,
                    t,
                    c::ButtonKind::Secondary,
                    "Next state",
                    t.sizes.control_sm,
                )
                .clicked()
                {
                    self.save_state += 1;
                }
            });
        }
        ui.add_space(t.spacing.half);

        // Top tab bar.
        let tabs = [
            c::TabItem::Tab {
                icon: icons::ph::CHAT_CIRCLE,
                label: "Chat",
            },
            c::TabItem::Tab {
                icon: icons::ph::FILE_TEXT,
                label: "Plan",
            },
            c::TabItem::Tab {
                icon: icons::ph::FOLDER,
                label: "Artifacts",
            },
            c::TabItem::Divider,
            c::TabItem::Tab {
                icon: icons::ph::TREE_STRUCTURE,
                label: "Schematic",
            },
            c::TabItem::Tab {
                icon: icons::ph::CPU,
                label: "PCB",
            },
            c::TabItem::Tab {
                icon: icons::ph::SHOPPING_CART,
                label: "BOM",
            },
            c::TabItem::Tab {
                icon: icons::ph::DATABASE,
                label: "Research",
            },
            c::TabItem::Tab {
                icon: icons::ph::DOWNLOAD_SIMPLE,
                label: "Export",
            },
        ];
        if let Some(i) = c::tab_bar(ui, t, "Workspace", &tabs, self.top_tab_selected) {
            self.top_tab_selected = i;
        }
        ui.add_space(t.spacing.s3_5);

        // Three-column chat surface mock — sidebar | history | rail.
        ui.horizontal_top(|ui| {
            // Sidebar.
            ui.allocate_ui_with_layout(
                egui::vec2(220.0, 260.0),
                egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
                |ui| {
                    tokito_ui::studio::conversation_sidebar(ui, t, |ui| {
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "Power supply",
                            "Let's switch the LDO to AMS1117…",
                            "2m",
                            true,
                            false,
                        );
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "USB-C subsystem",
                            "Add CC pull-downs and the…",
                            "3h",
                            false,
                            false,
                        );
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "Bootstrap caps",
                            "What size for the buck stage?",
                            "yesterday",
                            false,
                            false,
                        );
                        c::sidebar_divider(ui, t);
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "Workshop",
                            "Cross-design notes & one-offs",
                            "",
                            false,
                            true,
                        );
                    });
                },
            );
            ui.add_space(t.spacing.s3);

            // History column.
            ui.allocate_ui_with_layout(
                egui::vec2(380.0, 260.0),
                egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
                |ui| {
                    egui::Frame::new()
                        .fill(t.colors.background)
                        .inner_margin(egui::Margin::same((t.spacing.s2) as i8))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("gallery_chat_history")
                                .auto_shrink([false, false])
                                .max_height(180.0)
                                .show_themed(ui, t, |ui| {
                                    tokito_ui::studio::chat_bubble(ui, t, tokito_ui::studio::BubbleKind::Assistant, |ui| {
                                        ui.label(
                                            egui::RichText::new(
                                                "Your Arduino shield design is ready! I've created a motor driver \
                                                 board with sensors and USB-C power. What would you like to adjust?",
                                            )
                                            .color(t.colors.foreground),
                                        );
                                    });
                                    ui.add_space(t.spacing.s2_5);
                                    tokito_ui::studio::chat_bubble(ui, t, tokito_ui::studio::BubbleKind::User, |ui| {
                                        ui.label(
                                            egui::RichText::new("Replace the buzzer with a louder one.")
                                                .color(t.colors.foreground),
                                        );
                                    });
                                    ui.add_space(t.spacing.s2_5);
                                    tokito_ui::studio::chat_bubble(ui, t, tokito_ui::studio::BubbleKind::Assistant, |ui| {
                                        ui.label(
                                            egui::RichText::new("Searching catalog… one moment.")
                                                .color(t.colors.foreground),
                                        );
                                    });
                                });
                            ui.add_space(t.spacing.s2);
                            tokito_ui::studio::chat_composer(
                                ui,
                                t,
                                &mut self.composer,
                                "Ask Tokito to modify your design…",
                            );
                        });
                },
            );
            ui.add_space(t.spacing.s3);

            // Rail.
            let rail_w = match self.rail_state {
                tokito_ui::studio::AiHelperRailState::Hidden => 0.0,
                tokito_ui::studio::AiHelperRailState::CollapsedGlyph => 44.0,
                tokito_ui::studio::AiHelperRailState::Expanded => 240.0,
                _ => 0.0,
            };
            if rail_w > 0.0 {
                ui.allocate_ui_with_layout(
                    egui::vec2(rail_w, 260.0),
                    egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
                    |ui| {
                        let suggestions = [
                            "Make the buzzer louder",
                            "Add a power LED indicator",
                            "Replace with lower cost parts",
                        ];
                        if let Some(action) = tokito_ui::studio::ai_helper_rail(
                            ui,
                            t,
                            self.rail_state,
                            &suggestions,
                            &mut self.rail_composer,
                        ) {
                            match action {
                                tokito_ui::studio::AiHelperRailAction::Collapse => {
                                    self.rail_state = tokito_ui::studio::AiHelperRailState::CollapsedGlyph;
                                }
                                tokito_ui::studio::AiHelperRailAction::Expand => {
                                    self.rail_state = tokito_ui::studio::AiHelperRailState::Expanded;
                                }
                                tokito_ui::studio::AiHelperRailAction::Close => {
                                    self.rail_state = tokito_ui::studio::AiHelperRailState::Hidden;
                                }
                                _ => {}
                            }
                        }
                    },
                );
            }
        });

        // Help button (floating bottom-right of the example window).
        let area_pos =
            ui.ctx().content_rect().right_bottom() - egui::vec2(t.spacing.s5, t.spacing.s5);
        egui::Area::new(egui::Id::unique("gallery_help"))
            .order(egui::Order::Foreground)
            .fixed_pos(area_pos - egui::vec2(t.spacing.s6, t.spacing.s6))
            .show(ui.ctx(), |ui| {
                tokito_ui::studio::floating_help_button(ui, t);
            });

        studio_chat::more(ui, t);
        studio_account::show(ui, t);
        studio_billing::show(ui, t);
        studio_settings::show(ui, t);
        studio_app::show(ui, t);
        studio_presence::show(ui, t);
        studio_history::show(ui, t);
        #[cfg(feature = "splash")]
        studio_splash::show(ui, t, &mut self.splash);
    }
}
