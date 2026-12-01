use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown};
use monoxus::combobox::ComboboxItemData;
use monoxus::Combobox;

const FRAMEWORKS: &[(&str, &str)] = &[
    ("dioxus", "Dioxus"),
    ("blitz", "Blitz Native"),
    ("oxidase", "Oxidase"),
    ("monoxus", "Monoxus"),
    ("taffy", "Taffy Layout"),
    ("stylo", "Stylo CSS"),
];

#[component]
pub fn ComboboxDemo() -> Element {
    let mut selected = use_signal(|| Some(String::from("monoxus")));
    let mut search_value = use_signal(String::new);

    let items: Vec<ComboboxItemData> = FRAMEWORKS
        .iter()
        .map(|(value, label)| ComboboxItemData::new(*value, *label, false))
        .collect();

    let search_term = search_value().trim().to_ascii_lowercase();
    let filtered: Vec<(&str, &str)> = if search_term.is_empty() {
        FRAMEWORKS.to_vec()
    } else {
        FRAMEWORKS
            .iter()
            .copied()
            .filter(|(_, label)| label.to_ascii_lowercase().contains(&search_term))
            .collect()
    };

    rsx! {
        Combobox::Root {
            value: Some(selected()),
            default_input_value: "Monoxus".to_string(),
            items,
            on_value_change: move |next: Option<String>| selected.set(next),
            on_open_change_complete: move |open: bool| {
                if !open {
                    search_value.set(String::new());
                }
            },

            div { class: "relative inline-flex w-64 items-center",
                Combobox::Input {
                    clear_on_deselect: true,
                    placeholder: "Search a crate...",
                    on_input: move |evt: FormEvent| search_value.set(evt.value()),
                    class: "h-10 w-full rounded-input border border-border-input bg-background pl-3.5 pr-9 text-sm text-foreground shadow-mini outline-none transition-colors placeholder:text-muted-foreground focus:border-foreground",
                }
                Combobox::Trigger {
                    class: "absolute right-1.5 inline-flex h-7 w-7 items-center justify-center rounded-button text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                    ChevronDown { class: "h-4 w-4", "aria-hidden": "true" }
                }
            }

            Combobox::Portal {
                Combobox::Content {
                    side_offset: 6.0,
                    same_width: true,
                    class: "z-50 overflow-hidden rounded-card-sm border border-border-card bg-background p-1 shadow-popover outline-none origin-(--monoxus-combobox-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    Combobox::Viewport {
                        class: "max-h-56 space-y-0.5 overscroll-contain",
                        if filtered.is_empty() {
                            div { class: "px-3 py-2 text-center text-xs text-muted-foreground",
                                "No matching crates."
                            }
                        } else {
                            for (value, label) in filtered {
                                Combobox::Item {
                                    key: "{value}",
                                    value: value,
                                    label: label,
                                    class: "flex cursor-pointer select-none items-center justify-between rounded-button px-3 py-2 text-sm text-foreground outline-none transition-colors data-[highlighted]:bg-muted data-[selected]:font-medium",
                                    span { "{label}" }
                                    if selected().as_deref() == Some(value) {
                                        Check { class: "h-3.5 w-3.5 text-foreground", "aria-hidden": "true" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
