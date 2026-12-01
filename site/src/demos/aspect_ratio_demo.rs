use dioxus::prelude::*;
use monoxus::AspectRatio;

#[component]
pub fn AspectRatioDemo() -> Element {
    rsx! {
        div { class: "w-full max-w-sm overflow-hidden rounded-card-sm border border-border-card bg-background-alt shadow-mini",
            AspectRatio {
                ratio: 16.0 / 9.0,
                class: "flex items-center justify-center bg-muted/60",
                div { class: "flex flex-col items-center gap-1 text-center",
                    span { class: "text-lg font-semibold tracking-tight text-foreground", "16:9" }
                    span { class: "text-xs text-muted-foreground", "Fixed aspect ratio frame" }
                }
            }
        }
    }
}
