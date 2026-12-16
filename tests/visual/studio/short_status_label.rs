use tokito_ui::testing;
use tokito_ui::testing::inspect::*;

/// Real labels: cut only at an explicit break; otherwise the full label
/// is the short form (a word cut must not change the meaning).
#[test]
fn only_an_explicit_break_shortens_a_label() {
    testing::steps(|case| {
        for full in [
            "Saved on this computer",
            "Not saving to your account",
            "A change wasn't added",
            "Saved",
        ] {
            assert_eq!(short_status_label(full), full, "{full}");
        }
        assert_eq!(short_status_label("Offline, your work is safe"), "Offline");
        assert_eq!(short_status_label("Sync paused: sign in"), "Sync paused");
        assert_eq!(short_status_label("Offline — your work is safe"), "Offline");
        assert_eq!(
            short_status_label(", odd"),
            ", odd",
            "an empty head is no short form"
        );
        case.render(
            "studio/only_an_explicit_break_shortens_a_label",
            [360.0, 100.0],
            |ui, t| {
                tokito_ui::studio::save_status(
                    ui,
                    t,
                    "status",
                    &tokito_ui::studio::SaveStatusView::new(
                        tokito_ui::icons::ph::CLOUD_CHECK,
                        Some(short_status_label("Offline, your work is safe")),
                        tokito_ui::studio::SaveTone::Neutral,
                        false,
                    ),
                );
            },
        );
    });
}
