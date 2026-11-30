use dioxus::prelude::*;

const SITE_ORIGIN: &str = "https://monoxus.com";

fn canonical_url(path: &str) -> String {
    if path.is_empty() || path == "/" {
        format!("{SITE_ORIGIN}/")
    } else if path.starts_with('/') {
        format!("{SITE_ORIGIN}{path}")
    } else {
        format!("{SITE_ORIGIN}/{path}")
    }
}

/// Server-only head `<meta>` emitter that bypasses `create_head_component()` to avoid
/// hydration-slot skew, while remaining structurally identical (`VNode::empty()`) on client.
#[component]
fn HeadMeta(props: dioxus::document::MetaProps) -> Element {
    #[cfg(feature = "server")]
    {
        use_hook(|| {
            dioxus::document::document().create_meta(props);
        });
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = props;
    }
    VNode::empty()
}

/// Server-only head `<link>` emitter that bypasses `create_head_component()` to avoid
/// hydration-slot skew, while remaining structurally identical (`VNode::empty()`) on client.
#[component]
fn HeadLink(props: dioxus::document::LinkProps) -> Element {
    #[cfg(feature = "server")]
    {
        use_hook(|| {
            dioxus::document::document().create_link(props);
        });
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = props;
    }
    VNode::empty()
}

/// Manages per-route document `<title>`, `<meta>`, Open Graph, Twitter Card, and `<link rel="canonical">`.
///
/// - Renders `document::Title` unconditionally.
/// - Under `feature = "server"`, emits `<meta>` and `<link>` directly via `dioxus::document::document()`
///   inside `use_hook` without consuming hydration slots.
/// - Under `target_arch = "wasm32"`, upserts single head elements in-place inside a reactive `use_effect`
///   so SPA route transitions never accumulate duplicate or stale head tags.
#[component]
pub fn PageHead(
    title: String,
    description: String,
    #[props(default)] canonical_path: Option<String>,
    #[props(default)] robots: Option<String>,
) -> Element {
    let canonical = canonical_path.as_deref().map(canonical_url);

    #[cfg(target_arch = "wasm32")]
    {
        let title_wasm = title.clone();
        let description_wasm = description.clone();
        let canonical_wasm = canonical.clone();
        let robots_wasm = robots.clone();
        use_effect(use_reactive!(
            |(title_wasm, description_wasm, canonical_wasm, robots_wasm)| {
                sync_head_wasm(
                    &title_wasm,
                    &description_wasm,
                    canonical_wasm.as_deref(),
                    robots_wasm.as_deref(),
                );
            }
        ));
    }

    rsx! {
        document::Title { "{title}" }
        HeadMeta { name: "description", content: description.clone() }
        HeadMeta { property: "og:site_name", content: "Monoxus" }
        HeadMeta { property: "og:type", content: "website" }
        HeadMeta { property: "og:title", content: title.clone() }
        HeadMeta { property: "og:description", content: description.clone() }
        if let Some(url) = canonical.clone() {
            HeadMeta { property: "og:url", content: url }
        }
        HeadMeta { name: "twitter:card", content: "summary" }
        HeadMeta { name: "twitter:title", content: title.clone() }
        HeadMeta { name: "twitter:description", content: description.clone() }
        if let Some(robots_val) = robots.clone() {
            HeadMeta { name: "robots", content: robots_val }
        }
        if let Some(url) = canonical {
            HeadLink { rel: "canonical", href: url }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_head_wasm(
    title: &str,
    description: &str,
    canonical: Option<&str>,
    robots: Option<&str>,
) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(doc) = window.document() else {
        return;
    };
    let Some(head) = doc.head() else {
        return;
    };

    upsert_meta(&doc, &head, "name", "description", description);
    upsert_meta(&doc, &head, "property", "og:site_name", "Monoxus");
    upsert_meta(&doc, &head, "property", "og:type", "website");
    upsert_meta(&doc, &head, "property", "og:title", title);
    upsert_meta(&doc, &head, "property", "og:description", description);
    match canonical {
        Some(url) => {
            upsert_meta(&doc, &head, "property", "og:url", url);
            upsert_canonical_link(&doc, &head, url);
        }
        None => {
            remove_head_element(&head, r#"meta[property="og:url"]"#);
            remove_head_element(&head, r#"link[rel="canonical"]"#);
        }
    }
    upsert_meta(&doc, &head, "name", "twitter:card", "summary");
    upsert_meta(&doc, &head, "name", "twitter:title", title);
    upsert_meta(&doc, &head, "name", "twitter:description", description);
    match robots {
        Some(val) => upsert_meta(&doc, &head, "name", "robots", val),
        None => remove_head_element(&head, r#"meta[name="robots"]"#),
    }
}

#[cfg(target_arch = "wasm32")]
fn upsert_meta(
    doc: &web_sys::Document,
    head: &web_sys::HtmlHeadElement,
    key_attr: &str,
    key_val: &str,
    content: &str,
) {
    let selector = format!(r#"meta[{key_attr}="{key_val}"]"#);
    if let Ok(Some(el)) = head.query_selector(&selector) {
        let _ = el.set_attribute("content", content);
        return;
    }
    if let Ok(el) = doc.create_element("meta") {
        let _ = el.set_attribute(key_attr, key_val);
        let _ = el.set_attribute("content", content);
        let _ = head.append_child(&el);
    }
}

#[cfg(target_arch = "wasm32")]
fn upsert_canonical_link(
    doc: &web_sys::Document,
    head: &web_sys::HtmlHeadElement,
    href: &str,
) {
    if let Ok(Some(el)) = head.query_selector(r#"link[rel="canonical"]"#) {
        let _ = el.set_attribute("href", href);
        return;
    }
    if let Ok(el) = doc.create_element("link") {
        let _ = el.set_attribute("rel", "canonical");
        let _ = el.set_attribute("href", href);
        let _ = head.append_child(&el);
    }
}

#[cfg(target_arch = "wasm32")]
fn remove_head_element(head: &web_sys::HtmlHeadElement, selector: &str) {
    if let Ok(Some(el)) = head.query_selector(selector) {
        el.remove();
    }
}

#[cfg(test)]
mod tests {
    use super::canonical_url;

    #[test]
    fn canonical_url_formats_root_and_nested_paths() {
        assert_eq!(canonical_url("/"), "https://monoxus.com/");
        assert_eq!(canonical_url(""), "https://monoxus.com/");
        assert_eq!(
            canonical_url("/docs/components/button"),
            "https://monoxus.com/docs/components/button"
        );
    }
}
