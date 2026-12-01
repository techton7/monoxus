use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown, ChevronRight, Circle};
use monoxus::foundation::overlay::{PlacementAlign, PlacementSide};
use monoxus::menu::CheckedState;
use monoxus::DropdownMenu;

const ITEM_CLASS: &str = "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40";
const CHOICE_CLASS: &str = "flex cursor-default select-none items-center gap-2 rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted";
const ACTIONS: [(&str, &str); 2] = [("New branch", "⌘B"), ("Settings", "⌘,")];
const SORTS: [(&str, &str); 2] = [("updated", "Last updated"), ("name", "Alphabetical")];

#[component]
pub fn DropdownMenuDemo() -> Element {
    let mut show_minimap = use_signal(|| CheckedState::Checked);
    let mut sort_by = use_signal(|| String::from("updated"));

    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
                class: "inline-flex h-10 items-center gap-2 rounded-button border border-border-input bg-background px-4 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[state=open]:bg-muted",
                span { "Workspace" }
                ChevronDown { class: "h-4 w-4 text-muted-foreground", "aria-hidden": "true" }
            }

            DropdownMenu::Portal {
                DropdownMenu::Content {
                    side: PlacementSide::Bottom,
                    align: PlacementAlign::Start,
                    side_offset: 6.0,
                    class: "z-50 min-w-[220px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--monoxus-dropdown-menu-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    DropdownMenu::Group {
                        DropdownMenu::GroupHeading {
                            class: "px-2.5 py-1 text-[11px] font-medium uppercase tracking-wider text-muted-foreground",
                            "Actions"
                        }
                        for (label, shortcut) in ACTIONS {
                            DropdownMenu::Item {
                                key: "{label}",
                                class: ITEM_CLASS,
                                span { "{label}" }
                                span { class: "text-xs text-muted-foreground", "{shortcut}" }
                            }
                        }
                        DropdownMenu::Item { disabled: true, class: ITEM_CLASS, "Archive workspace" }
                    }

                    DropdownMenu::Separator { class: "my-1 h-px bg-border" }

                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger {
                            class: "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[state=open]:bg-muted",
                            span { "Invite members" }
                            ChevronRight { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                        }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                side_offset: 4.0,
                                class: "z-50 min-w-[165px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--monoxus-dropdown-menu-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",
                                for item in ["Copy invite link", "Send via email"] {
                                    DropdownMenu::Item { key: "{item}", class: ITEM_CLASS, "{item}" }
                                }
                            }
                        }
                    }

                    DropdownMenu::Separator { class: "my-1 h-px bg-border" }

                    DropdownMenu::CheckboxItem {
                        checked: Some(show_minimap()),
                        on_checked_change: move |next| show_minimap.set(next),
                        close_on_select: false,
                        class: CHOICE_CLASS,
                        span { class: "inline-flex w-4 items-center justify-center",
                            DropdownMenu::ItemIndicator { Check { class: "h-3.5 w-3.5", "aria-hidden": "true" } }
                        }
                        "Show minimap"
                    }

                    DropdownMenu::Separator { class: "my-1 h-px bg-border" }

                    DropdownMenu::RadioGroup {
                        value: Some(sort_by()),
                        on_value_change: move |next| sort_by.set(next),
                        for (val, label) in SORTS {
                            DropdownMenu::RadioItem {
                                key: "{val}",
                                value: val,
                                class: CHOICE_CLASS,
                                span { class: "inline-flex w-4 items-center justify-center",
                                    DropdownMenu::ItemIndicator { Circle { class: "h-2 w-2 fill-current", "aria-hidden": "true" } }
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
