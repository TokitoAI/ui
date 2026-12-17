//! Behaviour fixes for `editable_title`, the free `breadcrumb()` and `Pagination` labels.

use egui::{vec2, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};

struct TitleState {
    title: String,
    editing: bool,
    committed: usize,
    cancelled: usize,
}

fn title_harness(t: tokito_ui::Tokens) -> egui_kittest::Harness<'static, TitleState> {
    testing::builder(t)
        .with_size(vec2(320.0, 80.0))
        .build_ui_state(
            move |ui, st: &mut TitleState| {
                let r = editable_title(
                    ui,
                    &t,
                    "doc_name",
                    &mut st.title,
                    &mut st.editing,
                    220.0,
                    "Document",
                );
                st.committed += usize::from(r.committed);
                st.cancelled += usize::from(r.cancelled);
            },
            TitleState {
                title: "Power rev A".to_owned(),
                editing: false,
                committed: 0,
                cancelled: 0,
            },
        )
}

#[test]
fn editable_title_blank_enter_restores_the_text_from_before_the_edit() {
    testing::steps(|case| {
        let mut h = title_harness(case.tokens);
        h.run_steps(2);
        h.get_by_label("Rename Document: Power rev A").click();
        h.run_steps(2);
        assert!(h.state().editing);

        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(1);
        h.key_press(Key::Backspace);
        h.run_steps(2);
        assert_eq!(h.state().title, "", "the editor is empty before Enter");
        h.key_press(Key::Enter);
        h.run_steps(3);

        assert!(!h.state().editing, "Enter ends editing");
        assert_eq!(h.state().committed, 0, "a blank title is not a commit");
        assert_eq!(h.state().title, "Power rev A", "the old title comes back");
        h.get_by_label("Rename Document: Power rev A");
        case.snapshot(&mut h, "layout/editable-title-blank-enter");

        // A second edit starts from the restored text, and a real change still commits.
        h.get_by_label("Rename Document: Power rev A").click();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(1);
        h.event(egui::Event::Text("  Buck rev C  ".to_owned()));
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().committed, 1);
        assert_eq!(h.state().title, "Buck rev C");
    });
}

#[test]
fn editable_title_escape_restores_the_text_from_before_the_edit() {
    testing::steps(|case| {
        let mut h = title_harness(case.tokens);
        h.run_steps(2);
        h.get_by_label("Rename Document: Power rev A").click();
        h.run_steps(2);
        assert!(h.state().editing);

        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(1);
        h.event(egui::Event::Text("Buck rev C".to_owned()));
        h.run_steps(2);
        assert_eq!(
            h.state().title,
            "Buck rev C",
            "the editor holds the typed text"
        );
        h.key_press(Key::Escape);
        h.run_steps(3);

        assert!(!h.state().editing, "Escape ends editing");
        assert_eq!(h.state().committed, 0, "a cancel is not a commit");
        assert_eq!(h.state().title, "Power rev A", "the old title comes back");
        h.get_by_label("Rename Document: Power rev A");
        case.snapshot(&mut h, "layout/editable-title-escape");
    });
}

#[test]
fn free_breadcrumb_last_segment_is_hover_only_like_the_builder() {
    struct CState {
        free: Vec<bool>,
        built: Vec<bool>,
    }
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 120.0))
            .build_ui_state(
                |ui, st: &mut CState| {
                    let names = ["Projects", "Hardware", "Power"];
                    let free = breadcrumb(ui, &t, "free", &names);
                    st.free = free.iter().map(|r| r.sense.senses_click()).collect();
                    let items = names.map(BreadcrumbItem::new);
                    let built = Breadcrumb::new(ui, "built").show(ui, &t, &items);
                    st.built = built
                        .segment_responses
                        .iter()
                        .map(|(_, r)| r.sense.senses_click())
                        .collect();
                },
                CState {
                    free: Vec::new(),
                    built: Vec::new(),
                },
            );
        h.run_steps(3);
        assert_eq!(h.state().built, [true, true, false]);
        assert_eq!(h.state().free, h.state().built, "one code path");
        for node in h.query_all_by_label("Power") {
            assert_eq!(
                node.accesskit_node().data().aria_current(),
                Some(egui::accesskit::AriaCurrent::Page)
            );
            assert!(
                !node
                    .accesskit_node()
                    .data()
                    .supports_action(egui::accesskit::Action::Click),
                "the current page has no click action"
            );
        }
        assert_eq!(h.query_all_by_label("Power").count(), 2);
        for node in h.query_all_by_label("Hardware") {
            assert_eq!(node.accesskit_node().data().aria_current(), None);
            assert!(node
                .accesskit_node()
                .data()
                .supports_action(egui::accesskit::Action::Click));
        }
        case.snapshot(&mut h, "layout/breadcrumb-free-and-builder");
    });
}

#[test]
fn pagination_labels_reach_accesskit_names() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut labels = PaginationLabels::english();
        labels.previous = "Précédent";
        labels.next = "Suivant";
        labels.first_page = "Première page";
        labels.previous_page = "Page précédente";
        labels.next_page = "Page suivante";
        labels.last_page = "Dernière page";
        labels.page = "Page n°{n}";
        labels.summary = "{page} sur {total}";

        struct PState {
            full: usize,
            compact: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(620.0, 130.0))
            .build_ui_state(
                |ui, st: &mut PState| {
                    let _ = Pagination::new(ui, "pg_full")
                        .accessible_label("Résultats")
                        .labels(labels)
                        .show_edges(true)
                        .show(ui, &t, &mut st.full, 8);
                    ui.add_space(t.spacing.s2);
                    let _ = Pagination::new(ui, "pg_compact")
                        .accessible_label("Compact")
                        .labels(labels)
                        .variant(PaginationVariant::Compact)
                        .show(ui, &t, &mut st.compact, 8);
                },
                PState {
                    full: 4,
                    compact: 2,
                },
            );
        h.run_steps(3);
        let full = h.get_by_label("Résultats");
        for name in [
            "Première page",
            "Page précédente",
            "Page suivante",
            "Dernière page",
            "Page n°1",
            "Page n°4",
        ] {
            full.get_by_label(name);
        }
        assert_eq!(
            full.get_by_label("Page n°4")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        assert_eq!(full.query_all_by_label("Page 4").count(), 0);
        assert_eq!(full.query_all_by_label("Next page").count(), 0);
        h.get_by_label("Compact").get_by_label("2 sur 8");
        assert!(testing::painted_text(&h)
            .iter()
            .any(|(text, ..)| text == "Suivant"));
        full_click(&mut h);
        assert_eq!(h.state().full, 5);
        case.snapshot(&mut h, "layout/pagination-localised");
    });
}

fn full_click<S>(h: &mut egui_kittest::Harness<'_, S>) {
    h.get_by_label("Résultats")
        .get_by_label("Page suivante")
        .click();
    h.run_steps(2);
}
