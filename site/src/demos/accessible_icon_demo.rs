use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use monoxus::{AccessibleIcon, Button};

#[component]
pub fn AccessibleIconDemo() -> Element {
    rsx! {
        Button {
            class: "inline-flex h-10 w-10 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted active:scale-[0.98]",
            AccessibleIcon {
                label: "Search",
                child: move |props: Vec<Attribute>| rsx! {
                    Search { class: "h-4 w-4", attributes: props }
                },
            }
        }
    }
}
