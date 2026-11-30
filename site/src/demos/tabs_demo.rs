use dioxus::prelude::*;
use monoxus::Tabs;

const TRIGGER_CLASS: &str = "rounded-button px-3 py-1.5 text-muted-foreground transition-colors hover:text-foreground data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-mini";

const TABS: &[(&str, &str, &str, &str, &str)] = &[
    ("account", "Account", "Profile", "Manage your public handle and workspace email.", "handle: @monoxus-dev"),
    ("password", "Password", "Security", "Rotate your password or configure passkeys.", "Last rotated 14 days ago"),
    ("notifications", "Notifications", "Digest", "Choose how release and security alerts are delivered.", "Weekly summary enabled"),
];

#[component]
pub fn TabsDemo() -> Element {
    rsx! {
        Tabs::Root {
            default_value: "account".to_string(),
            class: "w-full max-w-md rounded-card-sm border border-border-card bg-background p-2 shadow-mini",

            Tabs::List {
                class: "grid w-full grid-cols-3 gap-1 rounded-input bg-muted p-1 text-sm font-medium",
                for (value, label, _, _, _) in TABS {
                    Tabs::Trigger {
                        key: "{value}",
                        value: value.to_string(),
                        class: TRIGGER_CLASS,
                        "{label}"
                    }
                }
            }

            for (value, _, heading, desc, detail) in TABS {
                Tabs::Content {
                    key: "{value}",
                    value: value.to_string(),
                    class: "space-y-3 p-3 pt-4 outline-none",
                    div { class: "space-y-1",
                        h4 { class: "text-sm font-medium text-foreground", "{heading}" }
                        p { class: "text-xs text-muted-foreground", "{desc}" }
                    }
                    div { class: "rounded-input border border-border-input bg-background-alt px-3 py-2 text-xs text-foreground-alt",
                        "{detail}"
                    }
                }
            }
        }
    }
}
