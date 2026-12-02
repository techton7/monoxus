use dioxus::prelude::*;

use crate::components::DocsLayout;
use crate::pages::{ComponentDocPage, GuideDoc, Home, NotFound, OverviewDoc};
#[cfg(any(feature = "server", test))]
use crate::api_schema::all_component_docs;
#[cfg(any(feature = "server", test))]
use crate::docs_data::all_markdown_docs;

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    Home {},
    #[route("/docs")]
    DocsIndex {},
    #[layout(DocsLayout)]
        #[route("/docs/overview/:slug")]
        OverviewDoc { slug: String },
        #[route("/docs/guides/:slug")]
        GuideDoc { slug: String },
        #[route("/docs/components/:slug")]
        ComponentDocPage { slug: String },
    #[end_layout]
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// Returns all 55 canonical SSG routes (`/` + overview + guides + components + `/404`),
/// explicitly excluding `/docs` which is 308-redirected at the edge worker.
#[cfg(any(feature = "server", test))]
pub fn all_static_routes() -> Vec<String> {
    let mut routes = Vec::with_capacity(55);
    routes.push("/".to_string());
    for doc in all_markdown_docs() {
        routes.push(format!("/docs/{}/{}", doc.section, doc.slug));
    }
    for comp in all_component_docs() {
        routes.push(format!("/docs/components/{}", comp.slug));
    }
    routes.push("/404".to_string());
    routes
}

#[component]
pub fn DocsIndex() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        navigator.replace(Route::OverviewDoc {
            slug: "introduction".to_string(),
        });
    });

    rsx! {}
}

#[cfg(test)]
mod tests {
    use super::all_static_routes;

    #[test]
    fn static_routes_covers_all_55_ssg_routes_and_excludes_docs_index() {
        let routes = all_static_routes();
        assert_eq!(routes.len(), 55);
        assert_eq!(routes.first().map(String::as_str), Some("/"));
        assert_eq!(routes.last().map(String::as_str), Some("/404"));
        assert!(!routes.iter().any(|r| r == "/docs"));
        assert!(routes.iter().any(|r| r == "/docs/overview/introduction"));
        assert!(routes.iter().any(|r| r == "/docs/guides/styling"));
        assert!(routes.iter().any(|r| r == "/docs/components/popover"));
        assert!(routes.iter().any(|r| r == "/docs/components/drawer"));
        assert!(routes.iter().any(|r| r == "/docs/components/resizable"));
        assert!(routes.iter().any(|r| r == "/docs/components/carousel"));
    }
}
