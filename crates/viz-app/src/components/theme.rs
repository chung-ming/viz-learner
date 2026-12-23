use leptos::prelude::*;
use wasm_bindgen::JsCast;

const STORAGE_KEY: &str = "viz-learner-theme";
const LIGHT_CHROME: &str = "#f8f9fa";
const DARK_CHROME: &str = "#0b0e14";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeController {
    pub mode: RwSignal<ThemeMode>,
}

impl ThemeController {
    pub fn toggle(&self) {
        self.mode.update(|current| {
            *current = current.toggled();
        });
    }
}

pub fn provide_theme() {
    let initial = detect_initial_theme();
    let mode = RwSignal::new(initial);

    Effect::new(move |_| {
        apply_theme(mode.get());
    });

    provide_context(ThemeController { mode });
}

fn detect_initial_theme() -> ThemeMode {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage()
            && let Ok(Some(saved)) = storage.get_item(STORAGE_KEY)
        {
            return if saved == "dark" {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
        }
        if let Ok(Some(query)) = window.match_media("(prefers-color-scheme: dark)")
            && query.matches()
        {
            return ThemeMode::Dark;
        }
    }
    ThemeMode::Light
}

fn apply_theme(mode: ThemeMode) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Some(document) = window.document() {
        if let Some(root) = document.document_element() {
            let _ = root.set_attribute("data-theme", mode.as_str());
        }
        if let Some(meta_el) = document.get_element_by_id("theme-color-meta")
            && let Ok(meta) = meta_el.dyn_into::<web_sys::HtmlMetaElement>()
        {
            meta.set_content(match mode {
                ThemeMode::Light => LIGHT_CHROME,
                ThemeMode::Dark => DARK_CHROME,
            });
        }
    }
    if let Ok(Some(storage)) = window.local_storage() {
        let _ = storage.set_item(STORAGE_KEY, mode.as_str());
    }
}
