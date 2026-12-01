use dioxus::prelude::*;
use monoxus::Avatar;
use std::time::Duration;

const ROOT_CLASS: &str = "relative inline-flex h-12 w-12 shrink-0 overflow-hidden rounded-full border border-border-card bg-muted shadow-mini";
const AVATAR_SRC: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%2318181b'/%3E%3Ctext x='32' y='40' text-anchor='middle' fill='%23fafafa' font-family='sans-serif' font-size='22' font-weight='600'%3EMX%3C/text%3E%3C/svg%3E";

#[component]
pub fn AvatarDemo() -> Element {
    let mut loaded = use_signal(|| false);
    let mut reload_count = use_signal(|| 0u32);

    use_effect(move || {
        let current_gen = reload_count();
        spawn(async move {
            futures_timer::Delay::new(Duration::from_millis(800)).await;
            if *reload_count.peek() == current_gen {
                loaded.set(true);
            }
        });
    });

    rsx! {
        div { class: "flex items-center gap-4",
            Avatar::Root {
                class: ROOT_CLASS,
                Avatar::Image {
                    src: if loaded() { AVATAR_SRC } else { "" },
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
            button {
                r#type: "button",
                class: "inline-flex h-8 items-center justify-center rounded-button border border-border-input bg-background px-3 text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted",
                onclick: move |_| {
                    loaded.set(false);
                    reload_count += 1;
                },
                "Reload"
            }
        }
    }
}
