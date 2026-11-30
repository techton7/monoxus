use dioxus::prelude::*;
use monoxus::toolbar::ToolbarToggleGroupMode;
use monoxus::Toolbar;

const TOGGLE_CLASS: &str = "inline-flex h-8 items-center justify-center rounded-button text-xs text-foreground transition-colors hover:bg-muted data-[state=on]:bg-dark data-[state=on]:text-background";

const FORMATS: &[(&str, &str, &str)] = &[
    ("bold", "B", "w-8 font-bold"),
    ("italic", "I", "w-8 italic"),
    ("code", "</>", "px-2 font-mono"),
];
const ALIGNS: &[(&str, &str)] = &[("left", "Left"), ("center", "Center"), ("right", "Right")];

#[component]
pub fn ToolbarDemo() -> Element {
    let mut formats = use_signal(|| vec![String::from("bold")]);
    let mut align = use_signal(|| String::from("left"));

    rsx! {
        Toolbar::Root {
            class: "inline-flex flex-wrap items-center gap-1 rounded-card-sm border border-border-card bg-background-alt p-1.5 shadow-mini",

            Toolbar::ToggleGroup {
                r#type: ToolbarToggleGroupMode::Multiple,
                values: Some(formats()),
                on_values_change: move |next| formats.set(next),
                class: "inline-flex items-center gap-1",
                for (value, label, extra) in FORMATS {
                    Toolbar::ToggleItem {
                        key: "{value}",
                        value: *value,
                        class: format!("{TOGGLE_CLASS} {extra}"),
                        "{label}"
                    }
                }
            }

            Toolbar::Separator { class: "mx-1 h-5 w-px bg-border-card" }

            Toolbar::ToggleGroup {
                r#type: ToolbarToggleGroupMode::Single,
                value: Some(align()),
                on_value_change: move |next| align.set(next),
                class: "inline-flex items-center gap-1",
                for (value, label) in ALIGNS {
                    Toolbar::ToggleItem {
                        key: "{value}",
                        value: *value,
                        class: format!("{TOGGLE_CLASS} px-2.5 font-medium"),
                        "{label}"
                    }
                }
            }

            Toolbar::Separator { class: "mx-1 h-5 w-px bg-border-card" }

            Toolbar::Button {
                class: "inline-flex h-8 items-center justify-center rounded-button bg-dark px-3 text-xs font-medium text-background shadow-btn transition-colors hover:bg-dark/90",
                "Save"
            }

            Toolbar::Link {
                href: "#toolbar-api",
                class: "inline-flex h-8 items-center justify-center rounded-button px-2.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
                "Help"
            }
        }
    }
}
