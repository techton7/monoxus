pub use monoxus_site::api_schema;
pub use monoxus_site::docs_data;
mod components;
mod demos;
mod pages;
mod routes;
mod theme;

use dioxus::prelude::*;
use monoxus::tooltip::TooltipProvider;

use crate::routes::Route;
#[cfg(feature = "server")]
use crate::routes::all_static_routes;

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[cfg(feature = "server")]
fn main() {
    dioxus::server::serve(|| async move {
        use std::sync::Arc;

        use dioxus::server::{
            DioxusRouterExt, IncrementalRendererConfig, ServeConfig,
            axum::{
                Router,
                extract::Request,
                middleware::{self, Next},
                response::Response,
            },
        };

        let config = ServeConfig::builder().incremental(
            IncrementalRendererConfig::new()
                .static_dir(static_dir())
                .clear_cache(true),
        );

        // Serialize SSR route renders (1 permit) to avoid a dioxus-core 0.8.0-alpha.3
        // thread-local Runtime race when SsrRendererPool multiplexes multiple VirtualDoms
        // on the same LocalSet thread during concurrent `dx build --ssg` pre-rendering.
        let gate = Arc::new(tokio::sync::Semaphore::new(1));
        let router = Router::new()
            .serve_dioxus_application(config, App)
            .layer(middleware::from_fn(move |req: Request, next: Next| {
                let gate = gate.clone();
                async move {
                    let _permit = gate.acquire_owned().await.expect("ssr gate open");
                    let res: Response = next.run(req).await;
                    res
                }
            }));

        Ok(router)
    });
}

#[cfg(feature = "server")]
fn static_dir() -> std::path::PathBuf {
    std::env::current_exe()
        .expect("current_exe")
        .parent()
        .expect("current_exe parent")
        .join("public")
}

#[server(endpoint = "static_routes")]
async fn static_routes() -> ServerFnResult<Vec<String>> {
    Ok(all_static_routes())
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link {
            rel: "icon",
            href: asset!("/assets/favicon.svg"),
        }
        document::Stylesheet {
            href: asset!("/assets/tailwind.css"),
        }
        TooltipProvider {
            delay_duration: 250,
            skip_delay_duration: 150,
            crate::theme::ThemeProvider {
                Router::<Route> {}
            }
        }
    }
}
