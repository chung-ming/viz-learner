use leptos::prelude::*;
use leptos::text_prop::TextProp;
use leptos_router::components::A;

pub const BASE_PATH: &str = match option_env!("VIZ_BASE_PATH") {
    Some(value) => value,
    None => "",
};

/// Resolves an application-internal path against a router base path.
///
/// `leptos_router`'s `<A>` leaves root-relative paths (starting with `/`)
/// unprefixed, bypassing `<Router base="/viz-learner">` on subpath hosts.
/// Routing all links through `AppLink` keeps navigation consistent everywhere.
#[must_use]
pub fn resolve_app_href(base: &str, path: &str) -> String {
    let base_clean = base.trim_end_matches('/');
    let path_clean = path.trim_start_matches('/');
    if base_clean.is_empty() {
        if path_clean.is_empty() {
            "/".to_string()
        } else {
            format!("/{path_clean}")
        }
    } else if path_clean.is_empty() {
        format!("{base_clean}/")
    } else {
        format!("{base_clean}/{path_clean}")
    }
}

/// Resolves an internal path using the compile-time `VIZ_BASE_PATH`.
#[must_use]
pub fn app_href(path: &str) -> String {
    resolve_app_href(BASE_PATH, path)
}

/// Subpath-safe wrapper around `leptos_router::components::A`.
#[component]
pub fn AppLink(
    #[prop(into)] href: TextProp,
    #[prop(optional)] exact: bool,
    #[prop(optional, into)] class: TextProp,
    #[prop(optional)] current: bool,
    children: Children,
) -> impl IntoView {
    let resolved_href = move || app_href(&href.get());
    let resolved_class = move || class.get().to_string();

    if current {
        view! {
            <A href=resolved_href exact=exact attr:class=resolved_class attr:aria-current="page">
                {children()}
            </A>
        }
        .into_any()
    } else {
        view! {
            <A href=resolved_href exact=exact attr:class=resolved_class>
                {children()}
            </A>
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_app_href_handles_root_base() {
        assert_eq!(resolve_app_href("", "/"), "/");
        assert_eq!(resolve_app_href("", "/topics/sorting"), "/topics/sorting");
        assert_eq!(resolve_app_href("", "/docs"), "/docs");
        assert_eq!(
            resolve_app_href("", "/docs/architecture"),
            "/docs/architecture"
        );
        assert_eq!(
            resolve_app_href("", "/topics/sorting?algo=quick"),
            "/topics/sorting?algo=quick"
        );
    }

    #[test]
    fn resolve_app_href_handles_subpath_base() {
        assert_eq!(resolve_app_href("/viz-learner", "/"), "/viz-learner/");
        assert_eq!(resolve_app_href("/viz-learner/", "/"), "/viz-learner/");
        assert_eq!(
            resolve_app_href("/viz-learner", "/topics/sorting"),
            "/viz-learner/topics/sorting"
        );
        assert_eq!(
            resolve_app_href("/viz-learner", "/docs"),
            "/viz-learner/docs"
        );
        assert_eq!(
            resolve_app_href("/viz-learner", "/docs/architecture"),
            "/viz-learner/docs/architecture"
        );
        assert_eq!(
            resolve_app_href("/viz-learner", "/topics/sorting?algo=quick"),
            "/viz-learner/topics/sorting?algo=quick"
        );
    }
}
