use super::icons::CloseIcon;
use dioxus::prelude::*;
use monoxus::foundation::overlay::PlacementSide;
use monoxus::Popover;

const FIELDS: &[(&str, &str, &str)] = &[
    ("popover-width", "Width", "320px"),
    ("popover-height", "Height", "180px"),
];

#[component]
pub fn PopoverDemo() -> Element {
    rsx! {
        Popover::Root {
            Popover::Trigger {
                class: "inline-flex h-10 items-center justify-center rounded-button border border-border-input bg-background px-4 text-sm font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[state=open]:bg-muted",
                "Dimensions"
            }

            Popover::Portal {
                Popover::Content {
                    side: PlacementSide::Bottom,
                    side_offset: 8.0,
                    class: "relative z-50 w-72 rounded-card-sm border border-border-card bg-background p-4 shadow-popover outline-none origin-(--monoxus-popover-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    div { class: "flex items-start justify-between gap-2",
                        div { class: "space-y-1",
                            Popover::Title { class: "text-sm font-semibold text-foreground", "Layer dimensions" }
                            Popover::Description {
                                class: "text-xs text-muted-foreground",
                                "Configure the frame size for the active surface."
                            }
                        }
                        Popover::Close {
                            class: "inline-flex h-6 w-6 items-center justify-center rounded-input text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
                            CloseIcon { class: "h-3.5 w-3.5" }
                        }
                    }

                    div { class: "mt-4 grid gap-2.5",
                        for (id, label_text, initial) in FIELDS {
                            div { key: "{id}", class: "grid grid-cols-3 items-center gap-2",
                                label { r#for: *id, class: "text-xs font-medium text-foreground-alt", "{label_text}" }
                                input {
                                    id: *id,
                                    r#type: "text",
                                    value: *initial,
                                    class: "col-span-2 h-8 rounded-input border border-border-input bg-background-alt px-2.5 text-xs text-foreground outline-none focus:border-foreground",
                                }
                            }
                        }
                    }

                    div { class: "mt-4 flex justify-end",
                        Popover::Close {
                            class: "inline-flex h-8 items-center justify-center rounded-button bg-dark px-3 text-xs font-medium text-background shadow-btn transition-colors hover:bg-dark/90",
                            "Done"
                        }
                    }

                    Popover::Arrow { class: "fill-background text-background" }
                }
            }
        }
    }
}
