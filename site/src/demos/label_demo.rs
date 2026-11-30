use dioxus::prelude::*;
use monoxus::Label;

#[component]
pub fn LabelDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label {
                r#for: "demo-username",
                required: true,
                class: "text-sm font-medium text-foreground select-none",
                "Workspace handle"
                span { class: "ml-1 text-muted-foreground", "*" }
            }
            input {
                id: "demo-username",
                r#type: "text",
                placeholder: "monoxus",
                class: "h-10 w-full rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini outline-none transition-colors placeholder:text-muted-foreground focus:border-foreground",
            }
        }
    }
}
