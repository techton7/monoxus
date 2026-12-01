use dioxus::prelude::*;
use monoxus::AlertDialog;

const FOCUS_RING: &str = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

#[component]
pub fn AlertDialogDemo() -> Element {
    rsx! {
        AlertDialog::Root {
            AlertDialog::Trigger {
                class: format!("inline-flex h-10 items-center justify-center rounded-button bg-dark px-4 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 active:scale-[0.98] {FOCUS_RING}"),
                "Delete Workspace"
            }

            AlertDialog::Portal {
                AlertDialog::Overlay {
                    class: "fixed inset-0 z-50 bg-black/50 backdrop-blur-[1px] transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
                }
                AlertDialog::Content {
                    class: "fixed left-1/2 top-1/2 z-50 w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-card-sm border border-border-card bg-background p-6 shadow-popover outline-none transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    div { class: "space-y-2",
                        AlertDialog::Title {
                            class: "text-base font-semibold tracking-tight text-foreground",
                            "Delete production workspace?"
                        }
                        AlertDialog::Description {
                            class: "text-sm text-muted-foreground",
                            "This permanently removes all deployments, tokens, and audit logs. Initial focus defaults to Cancel to prevent accidental confirmation."
                        }
                    }

                    div { class: "mt-6 flex items-center justify-end gap-2",
                        AlertDialog::Cancel {
                            class: format!("inline-flex h-9 items-center justify-center rounded-button border border-border-input bg-background px-3.5 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted {FOCUS_RING}"),
                            "Cancel"
                        }
                        AlertDialog::Action {
                            class: format!("inline-flex h-9 items-center justify-center rounded-button bg-dark px-3.5 text-sm font-medium text-background shadow-btn transition-colors hover:bg-dark/90 {FOCUS_RING}"),
                            "Delete permanently"
                        }
                    }
                }
            }
        }
    }
}
