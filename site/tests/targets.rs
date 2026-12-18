//! Where the controls the browser audit clicks sit on a 1280 by 800 window.
//!
//! The page is a canvas, so the audit cannot find buttons by selector. It reads these points, which
//! come from the same code that draws the page. The file is checked like a snapshot: a change that
//! moves a control fails here until `just site-snapshots` rewrites it.
mod common;

use egui::vec2;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{json, Value};
use std::path::PathBuf;
use tokito_ui_site::catalog::BlockId;
use tokito_ui_site::content::FAMILIES;

use common::site;

const DESKTOP: egui::Vec2 = vec2(1280.0, 800.0);
const DARK: usize = 1;

fn point(node: &egui_kittest::Node<'_>) -> Value {
    let r = node.rect();
    let c = r.center();
    json!({ "x": c.x.round(), "y": c.y.round() })
}

fn targets() -> Value {
    let mut families = Vec::new();
    for family in FAMILIES {
        let mut h = site(DESKTOP, DARK, "components");
        let tab = h.get_by_role_and_label(egui::accesskit::Role::Tab, family.name);
        let tab_at = point(&tab);
        tab.click();
        h.run_steps(6);
        let toast = h.query_by_role_and_label(egui::accesskit::Role::Button, "Show a toast");
        families.push(json!({
            "name": family.name,
            "tab": tab_at,
            "toast": toast.as_ref().map(point),
        }));
    }
    let mut blocks = Vec::new();
    for block in BlockId::ALL {
        let h = site(DESKTOP, DARK, "blocks");
        // A block can have a button of the same name inside it, so take the picker's, which comes first.
        let button = h
            .query_all_by_role(egui::accesskit::Role::Button)
            .find(|n| n.accesskit_node().label().as_deref() == Some(block.title()))
            .expect("the picker has a button for each block");
        blocks.push(json!({ "name": block.title(), "at": point(&button) }));
    }
    json!({ "window": { "width": 1280, "height": 800 }, "families": families, "blocks": blocks })
}

#[test]
fn the_audit_targets_are_fresh() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("audit/targets.json");
    let text = serde_json::to_string_pretty(&targets()).unwrap() + "\n";
    let same = std::fs::read_to_string(&path).is_ok_and(|old| old == text);
    if same {
        return;
    }
    if matches!(
        std::env::var("UPDATE_SNAPSHOTS").as_deref(),
        Ok("1" | "true" | "yes" | "on" | "force")
    ) {
        std::fs::write(&path, text).unwrap();
        return;
    }
    panic!(
        "{} is out of date or missing. Run `just site-snapshots` and commit it.",
        path.display()
    );
}
