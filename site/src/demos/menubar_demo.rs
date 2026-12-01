use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronRight, Circle};
use monoxus::menu::CheckedState;
use monoxus::Menubar;

const TRIGGER_CLASS: &str = "inline-flex h-8 cursor-default select-none items-center rounded-input px-3 text-sm font-medium text-foreground outline-none transition-colors hover:bg-muted data-[highlighted]:bg-muted data-[state=open]:bg-muted";
const CONTENT_CLASS: &str = "z-50 min-w-[185px] rounded-card-sm border border-border-card bg-background p-1 text-sm text-foreground shadow-popover outline-none origin-(--monoxus-menubar-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0";
const ITEM_CLASS: &str = "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted";
const CHOICE_CLASS: &str = "flex cursor-default select-none items-center gap-2 rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted";
const FILE_ITEMS: [(&str, &str); 2] = [("New Tab", "⌘T"), ("Save", "⌘S")];
const EDIT_ITEMS: [(&str, &str); 3] = [("Undo", "⌘Z"), ("Redo", "⇧⌘Z"), ("Find", "⌘F")];

#[component]
pub fn MenubarDemo() -> Element {
    let mut show_sidebar = use_signal(|| CheckedState::Checked);
    let mut zoom = use_signal(|| String::from("100%"));

    rsx! {
        Menubar::Root {
            class: "inline-flex items-center gap-1 rounded-button border border-border-input bg-background p-1 shadow-mini",

            Menubar::Menu { value: "file",
                Menubar::Trigger { class: TRIGGER_CLASS, "File" }
                Menubar::Portal {
                    Menubar::Content { side_offset: 6.0, class: CONTENT_CLASS,
                        for (label, shortcut) in FILE_ITEMS {
                            Menubar::Item { key: "{label}", class: ITEM_CLASS,
                                span { "{label}" }
                                span { class: "text-xs text-muted-foreground", "{shortcut}" }
                            }
                        }
                        Menubar::Separator { class: "my-1 h-px bg-border" }
                        Menubar::Sub {
                            Menubar::SubTrigger {
                                class: "flex cursor-default select-none items-center justify-between rounded-button px-2.5 py-1.5 text-sm outline-none data-[highlighted]:bg-muted data-[state=open]:bg-muted",
                                span { "Share" }
                                ChevronRight { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                            }
                            Menubar::Portal {
                                Menubar::SubContent { side_offset: 4.0, class: CONTENT_CLASS,
                                    for item in ["Email Link", "Copy Markdown"] {
                                        Menubar::Item { key: "{item}", class: ITEM_CLASS, "{item}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Menubar::Menu { value: "edit",
                Menubar::Trigger { class: TRIGGER_CLASS, "Edit" }
                Menubar::Portal {
                    Menubar::Content { side_offset: 6.0, class: CONTENT_CLASS,
                        for (label, shortcut) in EDIT_ITEMS {
                            Menubar::Item { key: "{label}", class: ITEM_CLASS,
                                span { "{label}" }
                                span { class: "text-xs text-muted-foreground", "{shortcut}" }
                            }
                        }
                    }
                }
            }

            Menubar::Menu { value: "view",
                Menubar::Trigger { class: TRIGGER_CLASS, "View" }
                Menubar::Portal {
                    Menubar::Content { side_offset: 6.0, class: CONTENT_CLASS,
                        Menubar::CheckboxItem {
                            checked: Some(show_sidebar()),
                            on_checked_change: move |next| show_sidebar.set(next),
                            close_on_select: false,
                            class: CHOICE_CLASS,
                            span { class: "inline-flex w-4 items-center justify-center",
                                Menubar::ItemIndicator { Check { class: "h-3.5 w-3.5", "aria-hidden": "true" } }
                            }
                            "Show Sidebar"
                        }
                        Menubar::Separator { class: "my-1 h-px bg-border" }
                        Menubar::RadioGroup {
                            value: Some(zoom()),
                            on_value_change: move |next| zoom.set(next),
                            for level in ["90%", "100%", "125%"] {
                                Menubar::RadioItem { key: "{level}", value: level, class: CHOICE_CLASS,
                                    span { class: "inline-flex w-4 items-center justify-center",
                                        Menubar::ItemIndicator { Circle { class: "h-2 w-2 fill-current", "aria-hidden": "true" } }
                                    }
                                    "{level} Zoom"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
