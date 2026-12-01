use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronRight, Circle, Mouse};
use monoxus::menu::CheckedState;
use monoxus::ContextMenu;

const ITEM_CLASS: &str = "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40";
const CHOICE_CLASS: &str = "flex cursor-default select-none items-center gap-2 rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted";
const ACTIONS: [(&str, &str); 2] = [("Duplicate", "⌘D"), ("Copy tokens", "⇧⌘C")];
const DENSITIES: [(&str, &str); 2] = [("compact", "Compact"), ("comfortable", "Comfortable")];

#[component]
pub fn ContextMenuDemo() -> Element {
    let mut show_grid = use_signal(|| CheckedState::Checked);
    let mut density = use_signal(|| String::from("comfortable"));

    rsx! {
        ContextMenu::Root {
            ContextMenu::Trigger {
                class: "flex h-36 w-full max-w-md select-none flex-col items-center justify-center rounded-card-sm border border-dashed border-border-input bg-background-alt text-center transition-colors hover:border-foreground/40",
                Mouse { class: "mb-2 h-7 w-7 text-muted-foreground", "aria-hidden": "true" }
                p { class: "text-sm font-medium text-foreground", "Right-click anywhere here" }
                p { class: "mt-1 text-xs text-muted-foreground", "Or long-press on touch devices (700ms)" }
            }

            ContextMenu::Portal {
                ContextMenu::Content {
                    class: "z-50 min-w-[210px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--monoxus-context-menu-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    for (label, shortcut) in ACTIONS {
                        ContextMenu::Item {
                            key: "{label}",
                            class: ITEM_CLASS,
                            span { "{label}" }
                            span { class: "text-xs text-muted-foreground", "{shortcut}" }
                        }
                    }

                    ContextMenu::Sub {
                        ContextMenu::SubTrigger {
                            class: "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[state=open]:bg-muted",
                            span { "Export as" }
                            ChevronRight { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                        }
                        ContextMenu::Portal {
                            ContextMenu::SubContent {
                                side_offset: 4.0,
                                class: "z-50 min-w-[160px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--monoxus-context-menu-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",
                                for format in ["SVG Vector", "PNG @2x"] {
                                    ContextMenu::Item { key: "{format}", class: ITEM_CLASS, "{format}" }
                                }
                            }
                        }
                    }

                    ContextMenu::Separator { class: "my-1 h-px bg-border" }

                    ContextMenu::CheckboxItem {
                        checked: Some(show_grid()),
                        on_checked_change: move |next| show_grid.set(next),
                        close_on_select: false,
                        class: CHOICE_CLASS,
                        span { class: "inline-flex w-4 items-center justify-center",
                            ContextMenu::ItemIndicator {
                                Check { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                            }
                        }
                        "Show pixel grid"
                    }

                    ContextMenu::Separator { class: "my-1 h-px bg-border" }

                    ContextMenu::RadioGroup {
                        value: Some(density()),
                        on_value_change: move |next| density.set(next),
                        for (val, label) in DENSITIES {
                            ContextMenu::RadioItem {
                                key: "{val}",
                                value: val,
                                class: CHOICE_CLASS,
                                span { class: "inline-flex w-4 items-center justify-center",
                                    ContextMenu::ItemIndicator {
                                        Circle { class: "h-2 w-2 fill-current", "aria-hidden": "true" }
                                    }
                                }
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
