use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use monoxus::carousel::CarouselOptions;
use monoxus::Carousel;

const FOCUS_RING: &str = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";

#[component]
pub fn CarouselDemo() -> Element {
    let mut active = use_signal(|| 0usize);
    let slides = [
        ("01", "Composable Parts", "Root, Viewport, Content, Item, controls, and indicator tablist."),
        ("02", "Accessible Navigation", "Arrow keys, Home/End, inert off-screen slides, and ARIA live states."),
        ("03", "Controlled Autoplay", "PlayToggle pauses automatically on hover, focus, or hidden tabs."),
    ];

    rsx! {
        div { class: "w-full max-w-md",
            Carousel::Root {
                opts: CarouselOptions {
                    loop_slides: false,
                    autoplay: false,
                    interval_ms: 4000,
                    ..CarouselOptions::default()
                },
                on_select: move |idx| active.set(idx),
                class: "space-y-3",

                Carousel::Viewport {
                    class: "rounded-card-sm border border-border-card bg-background-alt",

                    Carousel::Content {
                        for (idx, (num, title, desc)) in slides.iter().enumerate() {
                            Carousel::Item {
                                key: "{idx}",
                                index: idx,
                                class: "min-w-full p-6 text-center",
                                span { class: "font-mono text-xs font-semibold text-muted-foreground", "Slide {num}" }
                                h4 { class: "mt-1 text-base font-semibold tracking-tight text-foreground", "{title}" }
                                p { class: "mt-1.5 text-xs leading-relaxed text-muted-foreground", "{desc}" }
                            }
                        }
                    }
                }

                div { class: "flex items-center justify-between gap-2",
                    div { class: "flex items-center gap-1.5",
                        Carousel::Previous {
                            class: format!("inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted data-[disabled]:opacity-40 data-[disabled]:pointer-events-none {FOCUS_RING}"),
                            ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                        }
                        Carousel::Next {
                            class: format!("inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted data-[disabled]:opacity-40 data-[disabled]:pointer-events-none {FOCUS_RING}"),
                            ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                        }
                        Carousel::PlayToggle {
                            class: format!("inline-flex h-8 items-center justify-center rounded-button border border-border-input bg-background px-2.5 text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[playing]:bg-dark data-[playing]:text-background {FOCUS_RING}"),
                            "Autoplay"
                        }
                    }

                    Carousel::IndicatorGroup {
                        class: "flex items-center gap-1.5",
                        for idx in 0..slides.len() {
                            Carousel::Indicator {
                                key: "{idx}",
                                index: idx,
                                class: format!("h-2 rounded-full transition-all {} {FOCUS_RING}", if active() == idx { "w-6 bg-dark" } else { "w-2 bg-muted-foreground/30 hover:bg-muted-foreground/50" }),
                            }
                        }
                    }
                }
            }
        }
    }
}
