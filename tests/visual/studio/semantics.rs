//! Roles and names the studio sets expose: headings, landmarks, a meter, a
//! description list, and named account controls.
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing};

#[test]
fn settings_page_has_headings_landmarks_and_a_description_list() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([640.0, 360.0])
            .build_ui(move |ui| {
                settings_shell(
                    ui,
                    &t,
                    160.0,
                    340.0,
                    "semantics",
                    |ui| {
                        nav_group_label(ui, &t, "Account", true);
                    },
                    |ui| {
                        settings_page(ui, &t, "Billing", |ui| {
                            settings_section_first(ui, &t, "Usage");
                            settings_card(ui, &t, |ui| {
                                let _ = usage_meter(
                                    ui,
                                    &t,
                                    UsageMeter::new("Credits", "40", "100", 60),
                                );
                            });
                            settings_section(ui, &t, "Identifiers");
                            settings_card(ui, &t, |ui| {
                                settings_facts(
                                    ui,
                                    &t,
                                    &[
                                        Fact::new("Plan", "Pro"),
                                        Fact::mono("Account id", "acct_123"),
                                    ],
                                );
                            });
                        });
                    },
                );
            });
        h.run_steps(4);
        assert_eq!(
            h.get_by_role_and_label(Role::Heading, "Billing")
                .accesskit_node()
                .data()
                .level(),
            Some(1)
        );
        assert_eq!(
            h.get_by_role_and_label(Role::Heading, "Usage")
                .accesskit_node()
                .data()
                .level(),
            Some(2)
        );
        assert_eq!(
            h.get_by_role_and_label(Role::Heading, "Account")
                .accesskit_node()
                .data()
                .level(),
            Some(3)
        );
        h.get_by_role_and_label(Role::Navigation, "Settings");
        h.get_by_role_and_label(Role::Main, "Settings");
        let meter = h.get_by_role(Role::Meter);
        assert_eq!(meter.accesskit_node().data().numeric_value(), Some(60.0));
        h.get_by_role_and_label(Role::Term, "Plan");
        h.get_by_role_and_label(Role::Definition, "Pro");
        case.snapshot(&mut h, "studio/semantics-settings");
    });
}

#[test]
fn account_controls_are_named_and_a_gate_is_a_group() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut code = String::from("1234");
        let mut h = testing::builder(t)
            .with_size([360.0, 320.0])
            .build_ui(move |ui| {
                let _ = provider_button(
                    ui,
                    &t,
                    ProviderMark::Google,
                    "Continue with Google",
                    240.0,
                    36.0,
                    true,
                );
                ui.add_space(t.spacing.s2);
                let _ = provider_button(
                    ui,
                    &t,
                    ProviderMark::Github,
                    "Continue with GitHub",
                    240.0,
                    36.0,
                    false,
                );
                ui.add_space(t.spacing.s2);
                let _ = code_input(ui, &t, "code", &mut code, 200.0);
                ui.add_space(t.spacing.s2);
                let _ = inline_gate(
                    ui,
                    &t,
                    tokito_ui::icons::ph::WARNING,
                    "Out of credits",
                    "Upgrade to continue.",
                    None,
                    "Upgrade",
                );
            });
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, "Continue with Google");
        assert!(h
            .get_by_role_and_label(Role::Button, "Continue with GitHub")
            .accesskit_node()
            .data()
            .is_disabled());
        let field = h.get_by_role_and_label(Role::TextInput, "Verification code");
        assert_eq!(
            field.accesskit_node().data().description(),
            Some("8 digits")
        );
        h.get_by_role_and_label(Role::Group, "Out of credits");
        testing::assert_all_visible(&h, &["Upgrade"]);
        case.snapshot(&mut h, "studio/semantics-account");
    });
}
