use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use monoxus::NavigationMenu;

const TRIGGER_CLASS: &str = "inline-flex items-center gap-1.5 rounded-button px-3 py-1.5 text-sm font-medium text-foreground transition-colors hover:bg-muted data-[state=open]:bg-muted";
const LINK_CLASS: &str = "block rounded-button p-2.5 transition-colors hover:bg-muted data-[active]:bg-muted";

const MENUS: &[(&str, &str, &[(&str, &str, &str)])] = &[
    (
        "primitives",
        "Primitives",
        &[
            ("#dialog", "Dialog", "Modal overlays with focus trap and scroll lock."),
            ("#combobox", "Combobox", "Filterable single and multi-select input."),
        ],
    ),
    (
        "guides",
        "Guides",
        &[
            ("#styling", "Styling", "Style via data-* states and CSS custom properties."),
            ("#accessibility", "Accessibility", "WAI-ARIA roles, roving focus, and keyboard support."),
        ],
    ),
];

#[component]
pub fn NavigationMenuDemo() -> Element {
    rsx! {
        NavigationMenu::Root {
            class: "relative z-20 flex flex-col items-center",

            NavigationMenu::List {
                class: "flex list-none items-center gap-1 rounded-card-sm border border-border-card bg-background p-1 shadow-mini",

                for (value, label, links) in MENUS {
                    NavigationMenu::Item {
                        key: "{value}",
                        value: *value,
                        NavigationMenu::Trigger {
                            class: TRIGGER_CLASS,
                            span { "{label}" }
                            ChevronDown { class: "h-3.5 w-3.5 text-muted-foreground", "aria-hidden": "true" }
                        }
                        NavigationMenu::Content {
                            class: "w-72 p-2 transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
                            ul { class: "grid list-none gap-1",
                                for (href, title, desc) in *links {
                                    li { key: "{href}",
                                        NavigationMenu::Link {
                                            href: *href,
                                            on_click: move |evt: MouseEvent| evt.prevent_default(),
                                            class: LINK_CLASS,
                                            div { class: "text-sm font-medium text-foreground", "{title}" }
                                            p { class: "text-xs text-muted-foreground", "{desc}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                NavigationMenu::Item {
                    value: "overview",
                    NavigationMenu::Link {
                        href: "#overview",
                        on_click: move |evt: MouseEvent| evt.prevent_default(),
                        class: "inline-flex items-center rounded-button px-3 py-1.5 text-sm font-medium text-foreground transition-colors hover:bg-muted data-[active]:bg-muted",
                        "Overview"
                    }
                }

                NavigationMenu::Indicator {
                    class: "top-full z-10 flex h-2 items-end justify-center overflow-hidden",
                    div { class: "relative top-[60%] h-2 w-2 rotate-45 rounded-tl-sm border-l border-t border-border-card bg-background" }
                }
            }

            div { class: "absolute left-0 top-full flex w-full justify-center pt-2",
                NavigationMenu::Viewport {
                    class: "relative overflow-hidden rounded-card-sm border border-border-card bg-background shadow-popover origin-top transition-[width,height,scale,opacity] duration-200 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",
                }
            }
        }
    }
}
