use super::catalog::data_workspace::{count, show, Action, StockFilter, LOW_BELOW};
use super::catalog::BlockId;
use super::{harness, top_to_bottom};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

#[test]
fn filter_select_and_chip() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DataWorkspace, show);
        h.run_steps(3);
        assert!(h.query_by_label_contains("40 results").is_some());
        assert_eq!(count(StockFilter::All), 40);

        h.get_by_label("Search parts").focus();
        h.run_steps(2);
        h.event(Event::Text("10k".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "10k");
        assert!(h.query_by_label_contains("2 results").is_some());
        assert!(h.query_by_label("R3").is_some() && h.query_by_label("R7").is_some());
        case.snapshot(&mut h, "blocks/data-workspace-search");

        // Another search with as many results brings its own rows.
        h.get_by_label("Search parts").focus();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.event(Event::Text("r1".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "r1");
        assert_eq!(
            top_to_bottom(&h, &["R1", "R10", "R11", "R12"]),
            ["R1", "R10", "R11", "R12"]
        );
        let revision = h.state().revision;
        let first_row = h.get_by_label("R1").rect().top();
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.event(Event::Text("c1".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "c1");
        assert!(
            h.state().revision > revision,
            "a new search bumps the revision"
        );
        assert!(h.query_by_label_contains("4 results").is_some());
        assert!(h.query_by_label("R10").is_none(), "the R rows are gone");
        assert_eq!(
            top_to_bottom(&h, &["C1", "C10", "C11", "C12"]),
            ["C1", "C10", "C11", "C12"]
        );
        assert_eq!(
            h.get_by_label("C1").rect().top(),
            first_row,
            "the new search's first row takes the place of the old one's"
        );

        h.get_by_label("Search parts").focus();
        for _ in 0..3 {
            h.key_press(Key::Backspace);
        }
        h.run_steps(3);
        assert_eq!(h.state().query, "");
        assert!(h.query_by_label_contains("40 results").is_some());

        let out = count(StockFilter::Out);
        let low = count(StockFilter::Low);
        assert!(out > 0 && low > 0 && LOW_BELOW == 100);
        h.get_by_label_contains("Out").click();
        h.run_steps(4);
        assert_eq!(h.state().stock, StockFilter::Out);
        assert!(h
            .query_by_label_contains(&format!("{out} results"))
            .is_some());
        case.snapshot(&mut h, "blocks/data-workspace-out");

        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        h.key_press(Key::ArrowDown);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert_eq!(h.state().grid.selected.len(), 1);
        assert!(h
            .query_all_by_role(Role::Row)
            .any(|row| row.accesskit_node().is_selected() == Some(true)));
        case.snapshot(&mut h, "blocks/data-workspace-selected");

        h.get_by_label("Add part").click();
        h.run_steps(3);
        assert_eq!(h.state_mut().take(), [Action::AddPart]);
    });
}

#[test]
fn mirrors_in_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DataWorkspace, show);
        theme::set_direction(&h.ctx, Direction::Rtl);
        h.run_steps(4);
        let reference = h.get_by_label("R1").rect();
        let stock = h.get_by_label("4200").rect();
        assert!(
            reference.center().x > stock.center().x,
            "the first column is at the start edge, the last at the end"
        );
        let search = h.get_by_label("Search parts").rect();
        let add = h.get_by_label("Add part").rect();
        assert!(
            search.center().x > add.center().x,
            "the search comes before the button in reading order"
        );
        case.snapshot(&mut h, "blocks/data-workspace-rtl");
    });
}

#[test]
fn the_search_ring_is_not_clipped_by_the_toolbar() {
    for t in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let mut h = harness(t, BlockId::DataWorkspace, show);
        h.run_steps(3);
        h.get_by_label("Search parts").focus();
        h.run_steps(3);
        let rings = testing::ring_rects(&h);
        assert!(!rings.is_empty(), "the focused search field has a ring");
        for (ring, clip) in rings {
            assert!(
                clip.contains_rect(ring),
                "the ring {ring:?} spills out of its clip {clip:?}"
            );
        }
    }
}
