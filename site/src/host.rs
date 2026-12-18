//! What the page needs from its surroundings: the date, the saved theme, the address bar and the
//! way out of the canvas. On the web these reach the browser; natively they only record what was asked,
//! so the tests can read it.
use egui::Context;
use tokito_ui::components::CivilDate;

/// The key under which the theme choice is saved in `localStorage`. `boot.js` reads the same key.
pub const THEME_KEY: &str = "tokito-ui-site-theme";

/// The theme choices as `boot.js` and `localStorage` name them, in the order of `content::THEME_CHOICES`.
pub const THEME_NAMES: [&str; 5] = [
    "system",
    "dark",
    "light",
    "high-contrast-dark",
    "high-contrast-light",
];

/// The index of `name` in [`THEME_NAMES`], or 0 (System) when it is not one of them.
pub fn theme_index(name: &str) -> usize {
    THEME_NAMES.iter().position(|n| *n == name).unwrap_or(0)
}

fn left_id() -> egui::Id {
    egui::Id::unique("tokito-ui-site-left-canvas")
}

/// Today's date from the clock of the machine.
pub fn today() -> CivilDate {
    #[cfg(target_arch = "wasm32")]
    let millis = js_sys::Date::now() as i64;
    #[cfg(not(target_arch = "wasm32"))]
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    CivilDate::from_days_since_epoch(millis.div_euclid(86_400_000))
}

/// Hands keyboard focus to the "Text version" link after the canvas (`at_end`) or before it.
pub fn leave_canvas(ctx: &Context, at_end: bool) {
    ctx.data_mut(|d| d.insert_temp(left_id(), at_end));
    #[cfg(target_arch = "wasm32")]
    web::focus_link(if at_end {
        "to-text-end"
    } else {
        "to-text-start"
    });
}

/// The end of the page the last [`leave_canvas`] went out of, once. Used by the tests.
pub fn take_left(ctx: &Context) -> Option<bool> {
    ctx.data_mut(|d| d.remove_temp::<bool>(left_id()))
}

/// Tells the page around the canvas that the app has drawn its first frames, so it may show the canvas.
pub fn ready() {
    #[cfg(target_arch = "wasm32")]
    web::dispatch_ready();
}

/// Saves the theme choice (an index into [`THEME_NAMES`]).
pub fn save_theme(choice: usize) {
    #[cfg(target_arch = "wasm32")]
    web::store(THEME_KEY, THEME_NAMES[choice.min(THEME_NAMES.len() - 1)]);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = choice;
}

/// Puts `#section` in the address bar without adding a history entry.
pub fn set_hash(section: &str) {
    #[cfg(target_arch = "wasm32")]
    web::replace_hash(section);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = section;
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsValue;

    fn window() -> Option<web_sys::Window> {
        web_sys::window()
    }

    pub fn focus_link(id: &str) {
        use wasm_bindgen::JsCast;
        let element = window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(id));
        if let Some(element) = element.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = element.focus();
        }
    }

    pub fn store(key: &str, value: &str) {
        if let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.set_item(key, value);
        }
    }

    pub fn dispatch_ready() {
        use wasm_bindgen::JsCast;
        let Some(window) = window() else { return };
        let Ok(event) = web_sys::CustomEvent::new("tokito-ui-site:ready") else {
            return;
        };
        let _ = window.dispatch_event(&event.unchecked_into::<web_sys::Event>());
    }

    pub fn replace_hash(section: &str) {
        if let Some(history) = window().and_then(|w| w.history().ok()) {
            let url = format!("#{section}");
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_names_round_trip() {
        for (i, name) in THEME_NAMES.iter().enumerate() {
            assert_eq!(theme_index(name), i);
        }
        assert_eq!(theme_index("nonsense"), 0);
    }

    #[test]
    fn today_is_a_plausible_date() {
        assert!(today().year() >= 2026);
    }
}
