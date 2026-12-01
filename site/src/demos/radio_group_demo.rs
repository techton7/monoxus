use dioxus::prelude::*;
use monoxus::radio_group::RadioGroupOrientation;
use monoxus::RadioGroup;

const OPTIONS: &[(&str, &str, &str)] = &[
    ("hobby", "Hobby", "Personal projects and previews"),
    ("pro", "Pro", "Production deployments with team seats"),
    ("enterprise", "Enterprise", "Dedicated SLA and SSO governance"),
];

#[component]
pub fn RadioGroupDemo() -> Element {
    rsx! {
        RadioGroup::Root {
            default_value: Some(String::from("pro")),
            orientation: Some(RadioGroupOrientation::Vertical),
            class: "flex w-full max-w-sm flex-col gap-2",

            for (value, title, subtitle) in OPTIONS {
                label {
                    key: "{value}",
                    class: "flex cursor-pointer items-center gap-3 rounded-card-sm border border-border-card bg-background-alt px-3.5 py-2.5",
                    RadioGroup::Item {
                        value: *value,
                        class: "inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-border-input bg-background shadow-mini transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground data-[state=checked]:border-dark",
                        RadioGroup::Indicator { class: "h-2.5 w-2.5 rounded-full bg-dark" }
                    }
                    div { class: "flex flex-col",
                        span { class: "text-sm font-medium text-foreground", "{title}" }
                        span { class: "text-xs text-muted-foreground", "{subtitle}" }
                    }
                }
            }
        }
    }
}
