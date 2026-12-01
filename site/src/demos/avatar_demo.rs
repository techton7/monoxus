use dioxus::prelude::*;
use monoxus::Avatar;
use std::time::Duration;

const MONOXUS_AVATAR: Asset = asset!("/assets/monoxus-avatar.svg");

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
                class: "relative inline-flex h-12 w-12 shrink-0 overflow-hidden rounded-full border border-border-card bg-muted shadow-mini",
                Avatar::Image {
                    src: loaded().then(|| MONOXUS_AVATAR.to_string()),
                    alt: "Monoxus",
                    class: "h-full w-full object-cover",
                }
                Avatar::Fallback {
                    class: "flex h-full w-full items-center justify-center bg-muted text-sm font-medium text-foreground",
                    "MX"
                }
            }
            button {
                r#type: "button",
                class: "inline-flex h-8 items-center justify-center rounded-button border border-border-input bg-background px-3 text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                onclick: move |_| {
                    loaded.set(false);
                    reload_count += 1;
                },
                "Reload"
            }
        }
    }
}
