use dioxus::prelude::*;
use dioxus_icons::lucide::Star;
use monoxus::rating_group::{RatingGroupItemData, RatingGroupItemState};
use monoxus::RatingGroup;

#[component]
pub fn RatingGroupDemo() -> Element {
    let mut rating = use_signal(|| 3.5_f64);

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            RatingGroup::Root {
                value: Some(rating()),
                on_value_change: move |next| rating.set(next),
                max: 5,
                allow_half: true,
                class: "inline-flex items-center gap-1 rounded-button border border-border-card bg-background-alt px-3 py-2 outline-none focus-visible:ring-2 focus-visible:ring-foreground",
                render_items: move |items: Vec<RatingGroupItemData>| rsx! {
                    for item in items {
                        RatingGroup::Item {
                            key: "{item.index}",
                            index: item.index,
                            class: "relative inline-flex h-7 w-7 cursor-pointer items-center justify-center text-xl leading-none select-none transition-transform hover:scale-105",
                            match item.state {
                                RatingGroupItemState::Active => rsx! {
                                    Star { class: "h-5 w-5 text-foreground", fill: "currentColor", "aria-hidden": "true" }
                                },
                                RatingGroupItemState::Partial => rsx! {
                                    span { class: "relative inline-flex h-5 w-5 text-muted-foreground/35",
                                        Star { class: "h-5 w-5", fill: "currentColor", "aria-hidden": "true" }
                                        span {
                                            class: "absolute inset-0 overflow-hidden text-foreground",
                                            style: "width: 50%;",
                                            Star { class: "h-5 w-5 shrink-0", fill: "currentColor", "aria-hidden": "true" }
                                        }
                                    }
                                },
                                RatingGroupItemState::Inactive => rsx! {
                                    Star { class: "h-5 w-5 text-muted-foreground/35", fill: "currentColor", "aria-hidden": "true" }
                                },
                            }
                        }
                    }
                },
            }

            p { class: "text-xs text-muted-foreground",
                "Rating: "
                span { class: "font-medium text-foreground", "{rating():.1} / 5.0" }
            }
        }
    }
}
