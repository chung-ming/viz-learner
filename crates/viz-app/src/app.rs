use crate::components::navbar::Navbar;
use crate::components::theme::provide_theme;
use crate::pages::docs::DocsPage;
use crate::pages::home::HomePage;
use crate::routes::{AppLink, BASE_PATH};
use crate::topics::backtracking::BacktrackingPage;
use crate::topics::binary_search::BinarySearchPage;
use crate::topics::dynamic_programming::DynamicProgrammingPage;
use crate::topics::graphs::GraphsPage;
use crate::topics::heaps::HeapsPage;
use crate::topics::intervals::IntervalsPage;
use crate::topics::linked_lists::LinkedListsPage;
use crate::topics::monotonic_stack::MonotonicStackPage;
use crate::topics::sorting::SortingStudioPage;
use crate::topics::two_pointers::TwoPointersPage;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use viz_core::code_examples::CodeLanguage;

#[component]
pub fn App() -> impl IntoView {
    provide_theme();
    provide_context(RwSignal::new(CodeLanguage::Rust));

    view! {
        <Router base=BASE_PATH>
            <div class="app-shell">
                <Navbar />
                <main class="app-main">
                    <ErrorBoundary fallback=|errors| {
                        let summary = move || {
                            errors
                                .get()
                                .into_iter()
                                .map(|(_, err)| err.to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        };
                        view! {
                            <section class="empty-state container" role="alert">
                                <h1>"Something went wrong"</h1>
                                <p class="lead">{summary}</p>
                                <AppLink href="/" class="btn btn-primary">"Topics"</AppLink>
                            </section>
                        }
                    }>
                        <Routes fallback=NotFoundPage>
                            <Route path=path!("/") view=HomePage />
                            <Route path=path!("/topics/sorting") view=SortingStudioPage />
                            <Route path=path!("/topics/two-pointers") view=TwoPointersPage />
                            <Route path=path!("/topics/graphs-trees") view=GraphsPage />
                            <Route path=path!("/topics/dynamic-programming") view=DynamicProgrammingPage />
                            <Route path=path!("/topics/binary-search") view=BinarySearchPage />
                            <Route path=path!("/topics/heaps") view=HeapsPage />
                            <Route path=path!("/topics/monotonic-stack") view=MonotonicStackPage />
                            <Route path=path!("/topics/backtracking") view=BacktrackingPage />
                            <Route path=path!("/topics/intervals") view=IntervalsPage />
                            <Route path=path!("/topics/linked-lists") view=LinkedListsPage />
                            <Route path=path!("/docs") view=DocsPage />
                            <Route path=path!("/docs/:slug") view=DocsPage />
                        </Routes>
                    </ErrorBoundary>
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
            <AppLink href="/" class="btn btn-primary">"Topics"</AppLink>
        </section>
    }
}
