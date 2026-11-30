use dioxus::prelude::*;
use monoxus::Avatar;

const ROOT_CLASS: &str = "relative inline-flex h-12 w-12 shrink-0 overflow-hidden rounded-full border border-border-card bg-muted shadow-mini";

#[component]
pub fn AvatarDemo() -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            Avatar::Root {
                class: ROOT_CLASS,
                Avatar::Image {
                    src: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%2318181b'/%3E%3Ctext x='32' y='40' text-anchor='middle' fill='%23fafafa' font-family='sans-serif' font-size='22' font-weight='600'%3EMX%3C/text%3E%3C/svg%3E",
                    alt: "Monoxus",
                    class: "h-full w-full object-cover",
                }
                Avatar::Fallback {
                    class: "flex h-full w-full items-center justify-center bg-muted text-sm font-medium text-foreground",
                    "MX"
                }
            }
            Avatar::Root {
                class: ROOT_CLASS,
                Avatar::Image {
                    src: "",
                    alt: "Fallback example",
                    class: "h-full w-full object-cover",
                }
                Avatar::Fallback {
                    class: "flex h-full w-full items-center justify-center bg-background-alt text-sm font-medium text-foreground-alt",
                    "JD"
                }
            }
        }
    }
}
