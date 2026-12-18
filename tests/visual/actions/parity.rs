use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::components::*;
use tokito_ui::testing;

fn variants() -> [ActionVariant; 6] {
    [
        ActionVariant::Default,
        ActionVariant::Secondary,
        ActionVariant::Destructive,
        ActionVariant::Outline,
        ActionVariant::Ghost,
        ActionVariant::Link,
    ]
}

#[test]
fn button_variant_matrix() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = &palette;
        let mut h = testing::builder(*t)
            .with_size(egui::vec2(720.0, 160.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    for variant in variants() {
                        let _ = Button::new("Act").variant(variant).show(ui, t);
                    }
                });
                ui.horizontal(|ui| {
                    let _ = Button::new("Small").size(ActionSize::Sm).show(ui, t);
                    let _ = Button::new("Large").size(ActionSize::Lg).show(ui, t);
                    let _ = Button::icon(tokito_ui::icons::ph::PLUS).show(ui, t);
                    let _ = Button::new("Wait").busy(true).show(ui, t);
                    let _ = Button::new("Nope").disabled(true).show(ui, t);
                    let _ = Button::new("Bad").invalid(true).show(ui, t);
                });
            });
        h.run_steps(3);
        assert!(h.get_by_label("Wait").accesskit_node().is_busy());
        assert!(!h.get_by_label("Wait").accesskit_node().is_disabled());
        assert!(h.get_by_label("Nope").accesskit_node().is_disabled());
        assert_eq!(
            h.get_by_label("Large").accesskit_node().role(),
            egui::Role::Button
        );
        case.snapshot(&mut h, "actions/parity-buttons-rest");
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        case.snapshot(&mut h, "actions/parity-buttons-focus");
        let pos = h.get_by_label("Large").rect().center();
        h.hover_at(pos);
        h.run_steps(2);
        case.snapshot(&mut h, "actions/parity-buttons-hover");
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        case.snapshot(&mut h, "actions/parity-buttons-pressed");
    });
}

#[test]
fn toggle_group_keyboard() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = &palette;
        let mut selected = 0usize;
        let pressed = std::cell::RefCell::new([false, true]);
        let mut h = testing::builder(*t)
            .with_size(egui::vec2(420.0, 120.0))
            .build_ui(|ui| {
                let items = [
                    ToggleGroupItem::new("Day"),
                    ToggleGroupItem::new("Week").disabled(true),
                    ToggleGroupItem::new("Month"),
                ];
                let _ =
                    ToggleGroup::new("range", "Range", &items).show_single(ui, t, &mut selected);
                let flags = [ToggleGroupItem::new("Pins"), ToggleGroupItem::new("Nets")];
                let mut values = *pressed.borrow();
                let _ =
                    ToggleGroup::new("flags", "Flags", &flags).show_multiple(ui, t, &mut values);
                *pressed.borrow_mut() = values;
            });
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Range").accesskit_node().role(),
            egui::Role::RadioGroup
        );
        assert_eq!(
            h.get_by_label("Flags").accesskit_node().role(),
            egui::Role::Toolbar
        );
        case.snapshot(&mut h, "actions/parity-groups-rest");
        h.get_by_label("Day").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("Month").accesskit_node().data().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        case.snapshot(&mut h, "actions/parity-groups-arrow");
        h.key_press(egui::Key::Tab);
        h.run_steps(1);
        h.key_press(egui::Key::Space);
        h.run_steps(2);
        assert_ne!(*pressed.borrow(), [false, true]);
        case.snapshot(&mut h, "actions/parity-groups-space");
    });
}

#[test]
fn display_atoms() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = &palette;
        let mut h = testing::builder(*t)
            .with_size(egui::vec2(520.0, 560.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    for variant in [
                        BadgeVariant::Default,
                        BadgeVariant::Secondary,
                        BadgeVariant::Destructive,
                        BadgeVariant::Outline,
                        BadgeVariant::Ghost,
                        BadgeVariant::Link,
                    ] {
                        let _ = Badge::new("Badge").variant(variant).show(ui, t);
                    }
                });
                tokito_ui::theme::row(ui, |ui| {
                    let _ = Kbd::new("Esc").show(ui, t);
                    let _ = kbd_row(ui, t, &["Ctrl", "K"]);
                    let _ = ToggleButton::new("Bold").pressed(true).show(ui, t);
                    let _ = Link::new("Docs").show(ui, t);
                });
                let _ = Separator::new()
                    .decorative(false)
                    .label("Section")
                    .show(ui, t);
                let _ = TypeText::new(TypeStyle::H2, "Title").show(ui, t);
                let _ = TypeText::new(TypeStyle::InlineCode, "net").show(ui, t);
                let _ = Progress::determinate(0.4).label("Upload").show(ui, t);
                let _ = Progress::indeterminate("spin").label("Sync").show(ui, t);
                let _ = LoadingSpinner::new().label("Checking").show(ui, t);
                let _ = SkeletonView::new(egui::vec2(t.sizes.control_lg * 3.0, t.sizes.icon_md))
                    .shape(SkeletonShape::Rectangle)
                    .label("Price")
                    .show(ui, t);
                let _ =
                    AspectRatio::new(t.sizes.control_lg / t.sizes.control_sm).show(ui, t, |ui| {
                        ui.label("Frame");
                    });
            });
        h.run_steps(3);
        testing::assert_all_visible(&h, &["Docs", "Title", "Frame"]);
        assert_eq!(
            h.get_by_label("Docs").accesskit_node().role(),
            egui::Role::Link
        );
        assert_eq!(
            h.get_by_label("Section").accesskit_node().role(),
            egui::Role::Splitter
        );
        assert_eq!(
            h.get_by_label("Title").accesskit_node().data().level(),
            Some(2)
        );
        assert_eq!(
            h.get_by_label("Ctrl+K").accesskit_node().role(),
            egui::Role::Label
        );
        assert_eq!(
            h.get_by_label("Bold").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
        let uploaded = h
            .get_by_label("Upload")
            .accesskit_node()
            .numeric_value()
            .unwrap();
        assert!((uploaded - 0.4).abs() < 1.0e-6, "{uploaded}");
        assert!(h.get_by_label("Sync").accesskit_node().is_busy());
        case.snapshot(&mut h, "actions/parity-atoms-rest");
        h.get_by_label("Docs").focus();
        h.run_steps(1);
        h.key_press(egui::Key::Space);
        h.run_steps(1);
        case.snapshot(&mut h, "actions/parity-atoms-link-space");
    });
}
