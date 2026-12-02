use dioxus::prelude::*;
use monoxus::carousel::CarouselOptions;
use monoxus::Carousel;

const CARD_STYLE: &str = "border-radius: 1rem; border: 1px solid #e2e8f0; background-color: #ffffff; padding: 1.5rem; box-shadow: 0 1px 3px rgba(15, 23, 42, 0.06); display: flex; flex-direction: column; gap: 1rem;";

#[component]
pub fn CarouselPlayground() -> Element {
    rsx! {
        div {
            class: "max-w-4xl mx-auto space-y-8",
            style: "max-width: 56rem; margin: 0 auto; display: flex; flex-direction: column; gap: 2rem;",

            div {
                style: "display: flex; flex-direction: column; gap: 0.375rem;",
                h2 {
                    style: "margin: 0; font-size: 1.5rem; font-weight: 700; color: #0f172a; letter-spacing: -0.025em;",
                    "Carousel"
                }
                p {
                    style: "margin: 0; font-size: 0.875rem; color: #64748b;",
                    "Accessible slide region with previous/next controls, indicator tablist, autoplay toggle with hover/focus pause, and keyboard navigation."
                }
            }

            PrimaryCarouselScenario {}
        }
    }
}

#[component]
fn PrimaryCarouselScenario() -> Element {
    let mut selected = use_signal(|| 0usize);
    let slides = [
        ("Slide 1", "Deterministic WAI-ARIA carousel attributes and inert off-screen slides."),
        ("Slide 2", "Pointer drag, previous/next controls, and roving indicator navigation."),
        ("Slide 3", "Autoplay timer loop with pause-on-hover, focus, and play toggle control."),
    ];

    rsx! {
        div {
            style: CARD_STYLE,
            div {
                style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                div {
                    style: "display: flex; flex-direction: column; gap: 0.25rem;",
                    h3 {
                        style: "margin: 0; font-size: 1rem; font-weight: 600; color: #0f172a;",
                        "1. Standard Carousel with Controls, Indicators & Play Toggle"
                    }
                    p {
                        style: "margin: 0; font-size: 0.75rem; color: #64748b;",
                        "Bounded horizontal carousel starting at slide 0 (previous disabled, next enabled) with indicator tabs and autoplay toggle."
                    }
                }
                span {
                    id: "carousel-selected-readout",
                    class: "sw1a-pill-purple",
                    "slide: {selected() + 1} / {slides.len()}"
                }
            }

            Carousel::Root {
                id: "carousel-root",
                opts: CarouselOptions {
                    loop_slides: false,
                    autoplay: false,
                    interval_ms: 4000,
                    ..CarouselOptions::default()
                },
                on_select: move |idx| selected.set(idx),
                style: "display: flex; flex-direction: column; gap: 1rem;",

                Carousel::Viewport {
                    id: "carousel-viewport",
                    style: "border-radius: 0.75rem; border: 1px solid #cbd5e1; background-color: #f8fafc;",

                    Carousel::Content {
                        id: "carousel-content",
                        for (idx, (title, body)) in slides.iter().enumerate() {
                            Carousel::Item {
                                key: "{idx}",
                                id: format!("carousel-slide-{idx}"),
                                index: idx,
                                style: "min-width: 100%; box-sizing: border-box; padding: 2.5rem 2rem; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; gap: 0.5rem;",
                                span {
                                    class: "sw1a-pill-slate",
                                    "Slide {idx + 1}"
                                }
                                h4 {
                                    style: "margin: 0; font-size: 1.25rem; font-weight: 700; color: #0f172a;",
                                    "{title}"
                                }
                                p {
                                    style: "margin: 0; max-width: 28rem; font-size: 0.875rem; color: #475569;",
                                    "{body}"
                                }
                            }
                        }
                    }
                }

                div {
                    style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",

                    div {
                        style: "display: flex; align-items: center; gap: 0.5rem;",
                        Carousel::Previous {
                            id: "carousel-prev",
                            class: "sw1a-btn-secondary",
                            "Previous"
                        }
                        Carousel::Next {
                            id: "carousel-next",
                            class: "sw1a-btn-primary",
                            "Next"
                        }
                        Carousel::PlayToggle {
                            id: "carousel-play-toggle",
                            class: "sw1a-btn-secondary",
                            "Toggle Autoplay"
                        }
                    }

                    Carousel::IndicatorGroup {
                        id: "carousel-indicators",
                        style: "display: flex; align-items: center; gap: 0.375rem;",
                        for idx in 0..slides.len() {
                            Carousel::Indicator {
                                key: "{idx}",
                                id: format!("carousel-indicator-{idx}"),
                                index: idx,
                                style: if selected() == idx {
                                    "width: 1.75rem; height: 0.625rem; border-radius: 9999px; border: 1px solid #6d28d9; background-color: #7c3aed; cursor: pointer; padding: 0;"
                                } else {
                                    "width: 0.625rem; height: 0.625rem; border-radius: 9999px; border: 1px solid #cbd5e1; background-color: #e2e8f0; cursor: pointer; padding: 0;"
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
