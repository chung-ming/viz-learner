use crate::components::navbar::Navbar;
use crate::components::theme::provide_theme;
use crate::pages::docs::DocsPage;
use crate::pages::home::HomePage;
use crate::topics::sorting::SortingStudioPage;
use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;

const BASE_PATH: &str = match option_env!("VIZ_BASE_PATH") {
    Some(value) => value,
    None => "",
};

#[component]
pub fn App() -> impl IntoView {
    provide_theme();

    view! {
        <Router base=BASE_PATH>
            <div class="app-shell">
                <Navbar />
                <main class="app-main">
                    <Routes fallback=NotFoundPage>
                        <Route path=path!("/") view=HomePage />
                        <Route path=path!("/topics/sorting") view=SortingStudioPage />
                        <Route path=path!("/docs") view=DocsPage />
                        <Route path=path!("/docs/:slug") view=DocsPage />
                    </Routes>
                </main>
            </div>
        </Router>
    }
}

#[component]
fn NotFoundPage() -> impl IntoView {
    view! {
        <section class="empty-state container">
            <h1>"Page not found"</h1>
            <A href="/" attr:class="btn btn-primary">"Topics"</A>
        </section>
    }
}
