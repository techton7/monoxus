use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use monoxus::accordion::AccordionMode;
use monoxus::Accordion;

const ITEMS: [(&str, &str, &str); 3] = [
    (
        "accessible",
        "Is it accessible?",
        "Yes. Every trigger follows WAI-ARIA Accordion semantics with roving arrow-key focus and aria-expanded/aria-controls wiring.",
    ),
    (
        "unstyled",
        "Is it unstyled?",
        "Yes. Primitives publish semantic data-state and data-orientation attributes so you can style them with Tailwind or plain CSS.",
    ),
    (
        "native",
        "Does it work on Blitz Native?",
        "Yes. State machines live in ui-sdk and DOM/focus bridges run through oxidase on both Web (WASM) and Blitz Native.",
    ),
];

#[component]
pub fn AccordionDemo() -> Element {
    rsx! {
        Accordion::Root {
            mode: AccordionMode::Single { collapsible: true },
            default_value: "accessible".to_string(),
            class: "w-full max-w-md divide-y divide-border-card rounded-card-sm border border-border-card bg-background shadow-mini",

            for (value, title, body) in ITEMS {
                Accordion::Item {
                    key: "{value}",
                    value: value.to_string(),
                    class: "group",

                    Accordion::Header {
                        level: 3,
                        class: "flex",
                        Accordion::Trigger {
                            class: "flex w-full items-center justify-between px-4 py-3 text-left text-sm font-medium text-foreground transition-colors hover:bg-muted/50",
                            span { "{title}" }
                            ChevronDown { class: "h-4 w-4 shrink-0 text-muted-foreground transition-transform duration-200 group-data-[state=open]:rotate-180", "aria-hidden": "true" }
                        }
                    }

                    Accordion::Content {
                        class: "overflow-hidden text-xs leading-relaxed text-muted-foreground data-[state=open]:animate-accordion-down data-[state=closed]:animate-accordion-up",
                        div { class: "px-4 pb-3.5", "{body}" }
                    }
                }
            }
        }
    }
}
