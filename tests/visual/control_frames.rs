//! Inspect every pass returned to the platform, including the first sizing frame.
use egui::accesskit::Role;
use tokito_ui::Tokens;

pub fn check_frames(mut render: impl FnMut(&mut egui::Ui, &Tokens, bool), role: Role) {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let t = Tokens::dark();
    tokito_ui::theme::apply(&ctx, &t);
    for frame in 0..12 {
        let open = matches!(frame, 1..=4 | 8..=11);
        let input = egui::RawInput {
            time: Some(frame as f64 * 0.25),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(500., 400.),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| render(ui, &t, open));
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.unwrap();
        let mut links = 0;
        for (source, node) in &tree.nodes {
            for target in node.controls() {
                let dest = tree
                    .nodes
                    .iter()
                    .find(|(id, _)| id == target)
                    .unwrap_or_else(|| {
                        panic!("frame {frame}: {source:?} controls missing {target:?}")
                    });
                assert_eq!(dest.1.role(), role);
                links += 1;
            }
        }
        if role == Role::TabPanel || matches!(frame, 4 | 11) {
            assert_eq!(links, 1, "visible {role:?} should have one controller");
        } else if matches!(frame, 0 | 7) {
            assert_eq!(links, 0, "closed {role:?} still has a controller");
        }
    }
}
