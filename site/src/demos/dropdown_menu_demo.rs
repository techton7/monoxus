use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown, ChevronRight, Circle};
use monoxus::menu::CheckedState;
use monoxus::DropdownMenu;

const CONTENT_CLASS: &str = "z-50 min-w-[200px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--monoxus-dropdown-menu-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const ITEM_CLASS: &str = "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[state=open]:bg-muted data-[disabled]:pointer-events-none data-[disabled]:opacity-40";
const CHOICE_CLASS: &str = "flex cursor-default select-none items-center gap-2 rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted";
const ACTIONS: [(&str, &str); 2] = [("New branch", "⌘B"), ("Settings", "⌘,")];
const SORTS: [(&str, &str); 2] = [("updated", "Last updated"), ("name", "Alphabetical")];

#[component]
pub fn DropdownMenuDemo() -> Element {
    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
                class: "inline-flex h-10 items-center gap-2 rounded-button border border-border-input bg-background px-4 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[state=open]:bg-muted",
                span { "Workspace" }
                ChevronDown { class: "h-4 w-4 text-muted-foreground", "aria-hidden": "true" }
            }

            DropdownMenu::Portal {
                DropdownMenu::Content { side_offset: 6.0, class: CONTENT_CLASS,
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
                        DropdownMenu::SubTrigger { class: ITEM_CLASS,
                            span { "Invite members" }
                            ChevronRight { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                        }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent { side_offset: 4.0, class: CONTENT_CLASS,
                                for item in ["Copy invite link", "Send via email"] {
                                    DropdownMenu::Item { key: "{item}", class: ITEM_CLASS, "{item}" }
                                }
                            }
                        }
                    }

                    DropdownMenu::Separator { class: "my-1 h-px bg-border" }

                    DropdownMenu::CheckboxItem {
                        default_checked: CheckedState::Checked,
                        close_on_select: false,
                        class: CHOICE_CLASS,
                        span { class: "inline-flex w-4 items-center justify-center",
                            DropdownMenu::ItemIndicator { Check { class: "h-3.5 w-3.5", "aria-hidden": "true" } }
                        }
                        "Show minimap"
                    }

                    DropdownMenu::Separator { class: "my-1 h-px bg-border" }

                    DropdownMenu::RadioGroup {
                        default_value: "updated",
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
