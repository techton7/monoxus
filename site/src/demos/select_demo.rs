use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown};
use monoxus::select::SelectItemData;
use monoxus::Select;

const TARGETS: &[(&str, &str)] = &[
    ("web", "Dioxus Web"),
    ("blitz", "Blitz Native"),
    ("desktop", "Desktop"),
    ("fullstack", "Fullstack"),
];

#[component]
pub fn SelectDemo() -> Element {
    let mut selected = use_signal(|| Some(String::from("web")));
    let items: Vec<SelectItemData> = TARGETS
        .iter()
        .map(|(value, label)| SelectItemData::new(*value, *label, false))
        .collect();

    rsx! {
        Select::Root {
            value: selected(),
            items: Some(items),
            on_value_change: move |next| selected.set(next),

            Select::Trigger {
                class: "inline-flex h-10 w-60 items-center justify-between rounded-input border border-border-input bg-background px-3.5 text-sm text-foreground shadow-mini transition-colors hover:bg-background-alt focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                Select::Value { placeholder: "Select a runtime", class: "truncate" }
                Select::Icon {
                    class: "ml-2 text-xs text-muted-foreground",
                    ChevronDown { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                }
            }

            Select::Portal {
                Select::Content {
                    side_offset: 6.0,
                    same_width: true,
                    class: "z-50 overflow-hidden rounded-card-sm border border-border-card bg-background p-1 shadow-popover outline-none origin-(--monoxus-select-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    Select::Viewport {
                        class: "max-h-60 space-y-0.5 overscroll-contain",
                        for (value, label) in TARGETS {
                            Select::Item {
                                key: "{value}",
                                value: *value,
                                text: *label,
                                class: "relative flex cursor-pointer select-none items-center justify-between rounded-button px-3 py-2 text-sm text-foreground outline-none transition-colors data-[highlighted=true]:bg-muted data-[state=checked]:font-medium",
                                Select::ItemText { "{label}" }
                                Select::ItemIndicator {
                                    class: "text-xs text-foreground",
                                    Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
