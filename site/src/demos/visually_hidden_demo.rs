use dioxus::prelude::*;
use dioxus_icons::lucide::Star;
use monoxus::VisuallyHidden;

#[component]
pub fn VisuallyHiddenDemo() -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "inline-flex h-10 w-10 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted",
            Star { class: "h-4 w-4", "aria-hidden": "true" }
            VisuallyHidden { "Add to bookmarks" }
        }
    }
}
