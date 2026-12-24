use super::super::*;
#[derive(Default, Clone)]
struct FeedbackDemo {
    stack: c::ToastStack,
    pending: Option<u64>,
    position: usize,
    hide_alert: bool,
    hide_banner: bool,
    hide_notice: bool,
    hide_status: bool,
    hide_title_card: bool,
    floating: bool,
    locked: bool,
    collapse: bool,
    keep_running: bool,
    rich: bool,
    rtl: bool,
    reduced: bool,
    narrow: bool,
    cooldown: bool,
}
impl Gallery {
    pub(crate) fn feedback(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let id = ui.make_persistent_id("feedback-gallery");
        let mut demo = ui
            .data_mut(|d| d.remove_temp::<FeedbackDemo>(id))
            .unwrap_or_else(|| FeedbackDemo {
                locked: true,
                ..Default::default()
            });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut demo.narrow, "Narrow");
            ui.checkbox(&mut demo.rtl, "RTL");
            ui.checkbox(&mut demo.reduced, "Reduce motion");
            if ui.button("Reset").clicked() {
                demo = FeedbackDemo {
                    locked: true,
                    ..Default::default()
                };
            }
        });
        let direction = tokito_ui::theme::direction(ui.ctx());
        if demo.rtl {
            tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
        }
        let mut local = *t;
        local.motion.reduced |= demo.reduced;
        if demo.reduced {
            tokito_ui::theme::apply(ui.ctx(), &local);
        }
        ui.scope(|ui| {
            if demo.narrow {
                ui.set_max_width(t.sizes.panel_width);
            }
            demo.show(ui, &local);
        });
        if demo.reduced {
            tokito_ui::theme::apply(ui.ctx(), t);
        }
        if demo.rtl {
            tokito_ui::theme::set_direction(ui.ctx(), direction);
        }
        ui.data_mut(|d| d.insert_temp(id, demo));
    }
}
impl FeedbackDemo {
    fn show(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        use c::ToastPosition::*;
        let title = "Offline";
        let message = "Changes will sync when you reconnect.";
        let glyph = icons::ph::WARNING;
        self.stack.set_durations(t);
        let mut retry = false;
        c::section_header(ui, t, "Notifications", None);
        if !self.hide_alert {
            let alert = c::alert(
                ui,
                t,
                "offline",
                c::Alert::new(message)
                    .title(title)
                    .icon(glyph)
                    .variant(c::AlertVariant::Destructive)
                    .action("Retry")
                    .dismissible(true)
                    .announce(c::Announce::Polite),
            );
            retry |= alert.action_clicked;
            self.hide_alert = alert.dismissed;
        }
        if !self.hide_banner {
            let mut actions = c::BannerActions::default();
            actions.primary = Some((icons::ph::CHECK, "Reconnect"));
            actions.secondary = Some("Later");
            actions.secondary_tooltip = Some("Remind me in an hour");
            actions.dismissible = true;
            let r = c::action_banner_with(
                ui,
                t,
                c::BannerKind::Warning,
                glyph,
                title,
                message,
                actions,
            );
            retry |= r.primary;
            self.hide_banner = r.dismissed || r.secondary;
        }
        ui.checkbox(&mut self.floating, "Float status card");
        if !self.hide_status {
            let content = |ui: &mut egui::Ui| ui.label(message);
            let r = if self.floating {
                c::status_overlay(
                    ui.ctx(),
                    t,
                    "sync",
                    egui::vec2(-t.spacing.s4, t.spacing.s4),
                    t.sizes.panel_width,
                    c::BannerKind::Warning,
                    glyph,
                    title,
                    Some("Retry"),
                    content,
                )
            } else {
                c::status_card(
                    ui,
                    t,
                    c::BannerKind::Warning,
                    glyph,
                    title,
                    Some("Retry"),
                    content,
                )
            };
            self.hide_status = r.dismissed;
            retry |= r.action_clicked;
        }
        if !self.hide_title_card {
            self.hide_title_card = c::status_card_title(
                ui,
                t,
                c::BannerKind::Info,
                icons::ph::INFO,
                "Title-only status card",
                None,
            )
            .dismissed;
        }
        if !self.hide_notice {
            self.hide_notice =
                c::inline_notice(ui, t, icons::ph::INFO, "Working from a local copy.", true);
        }
        ui.collapsing("Status cards that share a title", |ui| {
            for project in ["Project A", "Project B"] {
                let _ = c::status_card_with_id(
                    ui,
                    t,
                    project,
                    c::BannerKind::Info,
                    icons::ph::INFO,
                    "Local copy",
                    None,
                    |ui| ui.label(project),
                );
                let _ = c::status_card_title_with_id(
                    ui,
                    t,
                    ("title", project),
                    c::BannerKind::Info,
                    icons::ph::INFO,
                    "Local copy",
                    None,
                );
            }
        });
        ui.collapsing("Banner tones", |ui| {
            for (kind, label) in [
                (c::BannerKind::Success, "Saved"),
                (c::BannerKind::Info, "Local copy"),
                (c::BannerKind::Danger, "Sync failed"),
                (c::BannerKind::Warning, "Offline"),
                (c::BannerKind::Accent, "Ready"),
            ] {
                c::banner(
                    ui,
                    t,
                    kind,
                    icons::ph::INFO,
                    label,
                    "Your local changes are safe.",
                );
            }
            retry |= c::action_banner(
                ui,
                t,
                c::BannerKind::Accent,
                glyph,
                title,
                message,
                Some((icons::ph::CHECK, "Retry")),
            );
        });
        c::section_header(ui, t, "Toast stack", None);
        let positions = [
            TopLeft,
            TopCenter,
            TopRight,
            BottomLeft,
            BottomCenter,
            BottomRight,
        ];
        ui.horizontal_wrapped(|ui| {
            for (i, position) in positions.iter().enumerate() {
                ui.selectable_value(&mut self.position, i, format!("{position:?}"));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.rich, "Rich colors");
            ui.checkbox(&mut self.collapse, "Collapse");
            ui.checkbox(&mut self.keep_running, "Run while blurred");
            ui.checkbox(&mut self.cooldown, "Cooldown after dismissal");
        });
        ui.label("Hover to pause. Alt+T focuses notifications. Escape dismisses.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Notify").clicked() {
                self.stack.enqueue(
                    c::ToastOptions::new(title)
                        .description(message)
                        .tone(c::ToastTone::Warning)
                        .action("Retry", "retry")
                        .cancel("Later", "later"),
                );
            }
            if ui.button("Undo example").clicked() {
                self.stack.push_action_line(
                    "version",
                    "Version published",
                    c::ToastKind::Success,
                    "Undo",
                    "undo",
                );
            }
            retry |= ui.button("Start sync").clicked();
            if let Some(key) = self.pending {
                if ui.button("Succeed").clicked() {
                    self.stack.resolve(key, Ok("Changes saved".into()));
                    self.pending = None;
                }
                if ui.button("Fail").clicked() {
                    self.stack.resolve(key, Err("Sync failed".into()));
                    self.pending = None;
                }
            }
        });
        c::section_header(ui, t, "Restricted preview", None);
        ui.checkbox(&mut self.locked, "Lock preview");
        ui.allocate_ui(
            egui::vec2(ui.available_width(), t.sizes.panel_width),
            |ui| {
                if self.locked {
                    if c::gate_overlay_with(
                        ui,
                        t,
                        "preview",
                        c::Gate::new("Sign in", "Connect to see shared files.", "Connect")
                            .badge(icons::ph::INFO)
                            .icon(icons::ph::CHECK),
                    )
                    .clicked()
                    {
                        self.locked = false;
                    }
                } else {
                    ui.label("Shared files are available.");
                }
            },
        );
        let r = c::toaster(
            ui.ctx(),
            t,
            "gallery-toaster",
            &mut self.stack,
            c::Toaster::new("Updates")
                .position(positions[self.position])
                .expand(!self.collapse)
                .rich_colors(self.rich)
                .pause_on_blur(!self.keep_running),
        );
        for action in r.actions {
            match action.action_tag.as_str() {
                "undo" => self.stack.push_success("Version restored"),
                "retry" => retry = true,
                _ => {}
            }
        }
        if r.dismissed.iter().any(|id| Some(*id) == self.pending) {
            self.pending = None;
        }
        if retry {
            self.pending = if self.cooldown {
                self.stack.promise_with_cooldown(
                    "sync",
                    "Saving changes…",
                    t.feedback.toast_duration,
                )
            } else {
                Some(self.stack.promise("sync", "Saving changes…"))
            };
            if self.pending.is_none() {
                self.stack.push_info("Wait before retrying.");
            }
        }
        legacy(ui, t);
    }
}

fn legacy(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Gate", None);
    let size = egui::vec2(t.sizes.panel_width, t.sizes.menu_width);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        let _ = c::gate_overlay(
            ui,
            t,
            icons::ph::LOCK,
            "Sign in to continue",
            "This workspace needs an account.",
            icons::ph::SIGN_IN,
            "Sign in",
        );
    });

    c::section_header(ui, t, "Legacy toasts", None);
    let id = egui::Id::unique("gallery-feedback-legacy-toasts");
    let mut stack = ui
        .data(|d| d.get_temp::<c::ToastStack>(id))
        .unwrap_or_default();
    if c::Button::new("Show a toast").show(ui, t).clicked() {
        stack.push_success("Design saved");
    }
    let _ = c::toast_overlay(ui.ctx(), t, &mut stack);
    ui.data_mut(|d| d.insert_temp(id, stack));
}
