use super::icons::{BellIcon, SearchIcon, SettingsIcon};
use dioxus::prelude::*;
use monoxus::button::ButtonType;
use monoxus::{AccessibleIcon, Button};

const ICON_BTN_CLASS: &str = "inline-flex h-10 w-10 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted active:scale-[0.98]";

#[component]
pub fn AccessibleIconDemo() -> Element {
    let mut last_action = use_signal(|| "None".to_string());

    rsx! {
        div { class: "flex flex-col items-center gap-4",
            div { class: "flex items-center gap-2",
                Button {
                    r#type: ButtonType::Button,
                    class: ICON_BTN_CLASS,
                    on_click: move |_| last_action.set("Search triggered".to_string()),
                    AccessibleIcon {
                        label: "Search",
                        child: move |props: Vec<Attribute>| rsx! {
                            SearchIcon { class: "h-4 w-4", attributes: props }
                        },
                    }
                }
                Button {
                    r#type: ButtonType::Button,
                    class: ICON_BTN_CLASS,
                    on_click: move |_| last_action.set("Notifications opened".to_string()),
                    AccessibleIcon {
                        label: "Notifications",
                        child: move |props: Vec<Attribute>| rsx! {
                            BellIcon { class: "h-4 w-4", attributes: props }
                        },
                    }
                }
                Button {
                    r#type: ButtonType::Button,
                    class: ICON_BTN_CLASS,
                    on_click: move |_| last_action.set("Settings opened".to_string()),
                    AccessibleIcon {
                        label: "Settings",
                        child: move |props: Vec<Attribute>| rsx! {
                            SettingsIcon { class: "h-4 w-4", attributes: props }
                        },
                    }
                }
            }
            p { class: "text-xs text-muted-foreground",
                "Last action: "
                span { class: "font-medium text-foreground", "{last_action}" }
            }
        }
    }
}
