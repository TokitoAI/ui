use egui::{accesskit::Live, Id, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{a11y, components::*, icons::ph, testing};
#[test]
fn announcements_are_atomic_and_deduplicated() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([470.0, 160.0])
            .build_ui_state(
                move |ui, state: &mut (bool, usize)| {
                    let (live, kind, glyph, message) = if state.0 {
                        (
                            Live::Assertive,
                            BannerKind::Danger,
                            ph::WARNING,
                            "Upload failed",
                        )
                    } else {
                        (
                            Live::Polite,
                            BannerKind::Success,
                            ph::CHECK,
                            "Upload complete",
                        )
                    };
                    banner(ui, &t, kind, glyph, "Upload", message);
                    if a11y::announce(
                        ui.ctx(),
                        Id::unique("upload"),
                        live,
                        &format!("{glyph} {message}"),
                    ) {
                        state.1 += 1;
                    }
                },
                (false, 0),
            );
        h.run_steps(4);
        assert_eq!(h.state().1, 1);
        let id = h.get_by_role(Role::Status).accesskit_node().id();
        case.snapshot(&mut h, "feedback/polite");
        h.state_mut().0 = true;
        h.run_steps(4);
        assert_eq!(h.state().1, 2);
        let alert = h.get_by_role(Role::Alert);
        let node = alert.accesskit_node();
        assert_eq!(node.id(), id);
        assert_eq!(node.label().as_deref(), Some("Upload failed"));
        assert!(node.data().is_live_atomic());
        assert_eq!(node.live(), Live::Assertive);
        case.snapshot(&mut h, "feedback/assertive");
    });
}

#[path = "feedback/toast_overlay.rs"]
mod toast_overlay;

#[path = "feedback/action_banner.rs"]
mod action_banner;

#[path = "feedback/keyed_toast.rs"]
mod keyed_toast;

#[path = "feedback/notice_above_modal.rs"]
mod notice_above_modal;
#[path = "feedback/notifications.rs"]
mod notifications;
#[path = "feedback/surfaces.rs"]
mod surfaces;
#[path = "feedback/toast_stack.rs"]
mod toast_stack;
