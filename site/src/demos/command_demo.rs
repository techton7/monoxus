use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use monoxus::Command;

const ITEM_CLASS: &str = "flex cursor-pointer select-none items-center justify-between rounded-button px-2.5 py-2 text-sm text-foreground transition-colors data-[selected]:bg-muted";

const NAV_ITEMS: [(&str, &[&str], &str); 3] = [
    ("Getting Started", &["docs", "install", "setup"], "G S"),
    ("Styling Guide", &["css", "tailwind", "tokens"], "G T"),
    ("Accessibility", &["aria", "keyboard", "focus"], "G A"),
];

const ACTION_ITEMS: [(&str, &[&str], &str); 2] = [
    ("Toggle Theme", &["dark", "light", "mode"], "⌘ J"),
    ("Copy Page Link", &["url", "share", "clipboard"], "⌘ C"),
];

#[component]
pub fn CommandDemo() -> Element {
    rsx! {
        Command::Root {
            label: "Command Menu",
            loop_focus: true,
            class: "w-full max-w-md overflow-hidden rounded-card-sm border border-border-card bg-background shadow-popover outline-none",

            div { class: "flex items-center gap-2 border-b border-border-card px-3 py-2.5",
                Search { class: "h-4 w-4 shrink-0 text-muted-foreground", "aria-hidden": "true" }
                Command::Input {
                    placeholder: "Type a command or search...",
                    class: "w-full bg-transparent text-sm text-foreground outline-none placeholder:text-muted-foreground",
                }
            }

            Command::List {
                class: "max-h-64 overflow-y-auto overscroll-contain p-1.5",
                Command::Viewport {
                    Command::Empty {
                        class: "py-6 text-center text-xs text-muted-foreground",
                        "No commands found."
                    }

                    Command::Group {
                        value: "navigation",
                        class: "space-y-0.5",
                        Command::GroupHeading {
                            class: "px-2.5 py-1.5 text-xs font-medium text-muted-foreground",
                            "Navigation"
                        }
                        Command::GroupItems {
                            class: "space-y-0.5",
                            for (label, keywords, shortcut) in NAV_ITEMS {
                                Command::Item {
                                    key: "{label}",
                                    value: label,
                                    keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                    class: ITEM_CLASS,
                                    span { "{label}" }
                                    span { class: "text-xs text-muted-foreground", "{shortcut}" }
                                }
                            }
                        }
                    }

                    Command::Separator { class: "my-1.5 h-px bg-border-card" }

                    Command::Group {
                        value: "actions",
                        class: "space-y-0.5",
                        Command::GroupHeading {
                            class: "px-2.5 py-1.5 text-xs font-medium text-muted-foreground",
                            "Actions"
                        }
                        Command::GroupItems {
                            class: "space-y-0.5",
                            for (label, keywords, shortcut) in ACTION_ITEMS {
                                Command::Item {
                                    key: "{label}",
                                    value: label,
                                    keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                    class: ITEM_CLASS,
                                    span { "{label}" }
                                    span { class: "text-xs text-muted-foreground", "{shortcut}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
