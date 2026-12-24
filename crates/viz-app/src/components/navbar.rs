use crate::components::theme::{ThemeController, ThemeMode};
use crate::routes::AppLink;
use leptos::prelude::*;

#[component]
pub fn Navbar() -> impl IntoView {
    let theme = use_context::<ThemeController>();

    view! {
        <header class="navbar">
            <div class="navbar-inner container">
                <AppLink href="/" class="brand">
                    <span class="brand-mark" aria-hidden="true">
                        <svg viewBox="0 0 24 24" width="22" height="22" fill="none">
                            <rect x="2" y="13" width="4" height="9" rx="1.5" fill="currentColor" opacity="0.45" />
                            <rect x="9.5" y="7" width="4.5" height="15" rx="1.5" fill="currentColor" opacity="0.8" />
                            <rect x="17" y="2" width="4.5" height="20" rx="1.5" fill="currentColor" />
                        </svg>
                    </span>
                    <span class="brand-text">"Viz Learner"</span>
                </AppLink>

                <nav class="nav-links" aria-label="Primary">
                    <AppLink href="/" exact=true class="nav-link">"Topics"</AppLink>
                    <AppLink href="/docs" class="nav-link">"Docs"</AppLink>
                    {move || {
                        theme.map(|ctrl| {
                            let is_dark = move || ctrl.mode.get() == ThemeMode::Dark;
                            view! {
                                <button
                                    type="button"
                                    class="icon-btn theme-toggle"
                                    aria-label=move || {
                                        if is_dark() { "Switch to light mode" } else { "Switch to dark mode" }
                                    }
                                    on:click=move |_| ctrl.toggle()
                                >
                                    {move || {
                                        if is_dark() {
                                            view! {
                                                <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                    <circle cx="12" cy="12" r="4" />
                                                    <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
                                                </svg>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                    <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
                                                </svg>
                                            }.into_any()
                                        }
                                    }}
                                </button>
                            }
                        })
                    }}
                </nav>
            </div>
        </header>
    }
}
