use crate::components::icons::{IconCheck, IconCopy};
use leptos::prelude::*;

#[component]
pub fn CopyButton(get_text: Callback<(), String>, copied: RwSignal<bool>) -> impl IntoView {
    let on_copy = move |_| {
        let text = get_text.run(());
        if let Some(window) = web_sys::window()
            && window.is_secure_context()
        {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(&text);
            copied.set(true);
        }
    };

    view! {
        <button
            type="button"
            class=move || if copied.get() { "copy-btn copy-btn-done" } else { "copy-btn" }
            aria-label=move || if copied.get() { "Copied" } else { "Copy code" }
            on:click=on_copy
        >
            {move || {
                if copied.get() {
                    view! { <IconCheck /> }.into_any()
                } else {
                    view! { <IconCopy /> }.into_any()
                }
            }}
        </button>
    }
}
