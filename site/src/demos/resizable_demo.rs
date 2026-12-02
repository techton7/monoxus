use dioxus::prelude::*;
use monoxus::resizable::{ResizableOrientation, ResizableSize};
use monoxus::Resizable;

const FOCUS_RING: &str = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-inset";

#[component]
pub fn ResizableDemo() -> Element {
    let mut sizes = use_signal(|| vec![35.0_f64, 65.0_f64]);
    let left = sizes().first().copied().unwrap_or(35.0);
    let right = sizes().get(1).copied().unwrap_or(65.0);

    rsx! {
        div { class: "w-full max-w-lg space-y-3",
            div { class: "flex items-center justify-between text-xs",
                span { class: "font-medium text-foreground-alt", "Workspace split" }
                span { class: "font-mono font-medium text-foreground", "{left:.0}% / {right:.0}%" }
            }

            div { class: "h-48 w-full overflow-hidden rounded-card-sm border border-border-card bg-background",
                Resizable::PanelGroup {
                    orientation: ResizableOrientation::Horizontal,
                    on_layout_change: move |next: Vec<f64>| sizes.set(next),

                    Resizable::Panel {
                        default_size: ResizableSize::Percent(35.0),
                        min_size: ResizableSize::Percent(20.0),
                        collapsible: true,
                        collapsed_size: ResizableSize::Percent(0.0),
                        class: "flex flex-col items-center justify-center bg-muted/30 p-4 text-center",
                        span { class: "text-xs font-semibold text-foreground", "Sidebar" }
                        span { class: "mt-1 text-[11px] text-muted-foreground", "Double-click handle" }
                    }

                    Resizable::Handle {
                        class: format!("group flex w-2 cursor-col-resize items-center justify-center bg-border-card/60 transition-colors hover:bg-border-input-hover data-[dragging]:bg-dark {FOCUS_RING}"),
                        div { class: "h-8 w-0.5 rounded-full bg-muted-foreground/50 group-data-[dragging]:bg-background" }
                    }

                    Resizable::Panel {
                        default_size: ResizableSize::Percent(65.0),
                        min_size: ResizableSize::Percent(30.0),
                        class: "flex flex-col items-center justify-center bg-background p-4 text-center",
                        span { class: "text-xs font-semibold text-foreground", "Editor" }
                        span { class: "mt-1 text-[11px] text-muted-foreground", "Arrow keys or drag" }
                    }
                }
            }
        }
    }
}
