use dioxus::prelude::*;
use monoxus::Meter;

#[component]
pub fn MeterDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2.5",
            div { class: "flex items-center justify-between text-xs",
                span { class: "font-medium text-foreground", "Storage used" }
                span { class: "text-muted-foreground", "64 / 100 GB" }
            }

            Meter {
                value: 64.0,
                class: "h-2.5 w-full overflow-hidden rounded-full bg-muted",
                div {
                    class: "h-full rounded-full bg-dark",
                    style: "width: 64%",
                }
            }
        }
    }
}
