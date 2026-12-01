use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use monoxus::Dialog;

const FOCUS_RING: &str = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

#[component]
pub fn DialogDemo() -> Element {
    rsx! {
        Dialog::Root {
            Dialog::Trigger {
                class: format!("inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:scale-[0.98] {FOCUS_RING}"),
                "Create API Key"
            }

            Dialog::Portal {
                Dialog::Overlay {
                    class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[1px] transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
                }
                Dialog::Content {
                    class: "fixed left-1/2 top-1/2 z-50 w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-card-sm border border-border-card bg-background p-6 shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    div { class: "space-y-1 pr-8",
                        Dialog::Title {
                            class: "text-base font-semibold tracking-tight text-foreground",
                            "Create API key"
                        }
                        Dialog::Description {
                            class: "text-sm text-muted-foreground",
                            "Generate a scoped token for CI deployments. Press Escape or click outside to dismiss."
                        }
                    }

                    div { class: "mt-5 space-y-2",
                        label {
                            r#for: "api-key-name",
                            class: "block text-xs font-medium text-foreground-alt",
                            "Key label"
                        }
                        input {
                            id: "api-key-name",
                            r#type: "text",
                            placeholder: "Production Read-Only",
                            class: "h-10 w-full rounded-input border border-border-input bg-background-alt px-3 text-sm text-foreground focus:outline-none focus:ring-2 focus:ring-foreground focus:ring-offset-2 focus:ring-offset-background",
                        }
                    }

                    div { class: "mt-6 flex items-center justify-end gap-2",
                        Dialog::Close {
                            class: format!("inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted {FOCUS_RING}"),
                            "Cancel"
                        }
                        Dialog::Close {
                            class: format!("inline-flex h-9 items-center justify-center rounded-button bg-dark px-3.5 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 {FOCUS_RING}"),
                            "Generate key"
                        }
                    }

                    Dialog::Close {
                        class: format!("absolute top-4 right-4 inline-flex h-7 w-7 items-center justify-center rounded-button text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground {FOCUS_RING}"),
                        X { class: "h-4 w-4", "aria-hidden": "true" }
                        span { class: "sr-only", "Close" }
                    }
                }
            }
        }
    }
}
