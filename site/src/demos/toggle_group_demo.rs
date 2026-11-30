use dioxus::prelude::*;
use monoxus::toggle_group::ToggleGroupMode;
use monoxus::ToggleGroup;

const ALIGNMENTS: &[(&str, &str)] = &[("left", "Left"), ("center", "Center"), ("right", "Right")];

#[component]
pub fn ToggleGroupDemo() -> Element {
    let mut alignment = use_signal(|| String::from("center"));

    rsx! {
        ToggleGroup::Root {
            r#type: ToggleGroupMode::Single,
            value: Some(alignment()),
            on_value_change: move |next: String| {
                if !next.is_empty() {
                    alignment.set(next);
                }
            },
            class: "inline-flex items-center gap-1 rounded-input border border-border-card bg-muted p-1 shadow-mini",

            for (val, label) in ALIGNMENTS {
                ToggleGroup::Item {
                    key: "{val}",
                    value: val.to_string(),
                    class: "rounded-button px-3 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground data-[state=on]:bg-background data-[state=on]:text-foreground data-[state=on]:shadow-mini",
                    "{label}"
                }
            }
        }
    }
}
