use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use monoxus::Command;

const ITEM_CLASS: &str = "flex cursor-pointer select-none items-center justify-between rounded-button px-2.5 py-2 text-sm text-foreground transition-colors data-[selected]:bg-muted";

const GROUPS: [(&str, &str, &[(&str, &[&str], &str)]); 2] = [
    (
        "navigation",
        "Navigation",
        &[
            ("Getting Started", &["docs", "install", "setup"], "G S"),
            ("Styling Guide", &["css", "tailwind", "tokens"], "G T"),
            ("Accessibility", &["aria", "keyboard", "focus"], "G A"),
        ],
    ),
    (
        "actions",
        "Actions",
        &[
            ("Toggle Theme", &["dark", "light", "mode"], "⌘ J"),
            ("Copy Page Link", &["url", "share", "clipboard"], "⌘ C"),
        ],
    ),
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
                class: "max-h-64 overflow-y-auto p-1.5",
                Command::Viewport {
                    Command::Empty {
                        class: "py-6 text-center text-xs text-muted-foreground",
                        "No commands found."
                    }

                    for (idx, (group_val, heading, items)) in GROUPS.iter().enumerate() {
                        Command::Group {
                            key: "{group_val}",
                            value: *group_val,
                            class: "space-y-0.5",
                            Command::GroupHeading {
                                class: "px-2.5 py-1.5 text-xs font-medium text-muted-foreground",
                                "{heading}"
                            }
                            Command::GroupItems {
                                class: "space-y-0.5",
                                for (label, keywords, shortcut) in *items {
                                    Command::Item {
                                        key: "{label}",
                                        value: *label,
                                        keywords: keywords.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
                                        class: ITEM_CLASS,
                                        span { "{label}" }
                                        span { class: "text-xs text-muted-foreground", "{shortcut}" }
                                    }
                                }
                            }
                        }
                        if idx + 1 < GROUPS.len() {
                            Command::Separator { class: "my-1.5 h-px bg-border-card" }
                        }
                    }
                }
            }
        }
    }
}
