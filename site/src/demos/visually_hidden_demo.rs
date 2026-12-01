use dioxus::prelude::*;
use dioxus_icons::lucide::Star;
use monoxus::VisuallyHidden;

#[component]
pub fn VisuallyHiddenDemo() -> Element {
    let mut bookmarked = use_signal(|| false);
    let sr_label = if bookmarked() {
        "Remove from bookmarks"
    } else {
        "Add to bookmarks"
    };

    rsx! {
        div { class: "flex items-center gap-2",
            button {
                r#type: "button",
                class: "inline-flex h-10 w-10 items-center justify-center rounded-button border border-border-input bg-background text-base text-foreground shadow-mini transition-colors hover:bg-muted",
                onclick: move |_| bookmarked.toggle(),
                Star {
                    class: "h-4 w-4",
                    fill: if bookmarked() { "currentColor" } else { "none" },
                    "aria-hidden": "true",
                }
                VisuallyHidden { "{sr_label}" }
            }
            span { class: "text-xs text-muted-foreground", "Screen reader text: \"{sr_label}\"" }
        }
    }
}
