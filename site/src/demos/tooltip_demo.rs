use dioxus::prelude::*;
use monoxus::foundation::overlay::PlacementSide;
use monoxus::Tooltip;

const TRIGGER_CLASS: &str = "inline-flex h-10 items-center justify-center rounded-button border border-border-input bg-background text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted";
const CONTENT_CLASS: &str = "relative z-50 rounded-input border border-border-card bg-dark px-3 py-1.5 text-xs font-medium text-background shadow-popover origin-(--monoxus-tooltip-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const TOOLTIPS: &[(&str, &str, PlacementSide, &str)] = &[
    ("px-4", "Copy snippet", PlacementSide::Top, "Copy installation command"),
    ("w-10", "⌘", PlacementSide::Bottom, "Open command palette (⌘K)"),
];

#[component]
pub fn TooltipDemo() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-3",
            for (size, label, side, tip) in TOOLTIPS {
                Tooltip::Root {
                    key: "{label}",
                    Tooltip::Trigger { class: "{TRIGGER_CLASS} {size}", "{label}" }
                    Tooltip::Portal {
                        Tooltip::Content {
                            side: *side,
                            class: CONTENT_CLASS,
                            "{tip}"
                            Tooltip::Arrow { class: "fill-dark text-dark" }
                        }
                    }
                }
            }
        }
    }
}
