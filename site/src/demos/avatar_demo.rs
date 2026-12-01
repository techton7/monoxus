use dioxus::prelude::*;
use monoxus::Avatar;

const MONOXUS_AVATAR: Asset = asset!("/assets/monoxus-avatar.svg");
const ROOT_CLASS: &str = "relative inline-flex h-12 w-12 shrink-0 overflow-hidden rounded-full border border-border-card bg-muted shadow-mini";
const FALLBACK_CLASS: &str = "flex h-full w-full items-center justify-center bg-muted text-sm font-medium text-foreground";

#[component]
pub fn AvatarDemo() -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            Avatar::Root { class: ROOT_CLASS,
                Avatar::Image {
                    src: MONOXUS_AVATAR.to_string(),
                    alt: "Monoxus",
                    class: "h-full w-full object-cover",
                }
                Avatar::Fallback { class: FALLBACK_CLASS, "MX" }
            }
            Avatar::Root { class: ROOT_CLASS,
                Avatar::Fallback { class: FALLBACK_CLASS, "DU" }
            }
        }
    }
}
