use dioxus::prelude::*;
use monoxus::resizable::{ResizableOrientation, ResizableSize};
use monoxus::Resizable;

const CARD_STYLE: &str = "border-radius: 1rem; border: 1px solid #e2e8f0; background-color: #ffffff; padding: 1.5rem; box-shadow: 0 1px 3px rgba(15, 23, 42, 0.06); display: flex; flex-direction: column; gap: 1rem;";

#[component]
pub fn ResizablePlayground() -> Element {
    rsx! {
        div {
            class: "max-w-4xl mx-auto space-y-8",
            style: "max-width: 56rem; margin: 0 auto; display: flex; flex-direction: column; gap: 2rem;",

            div {
                style: "display: flex; flex-direction: column; gap: 0.375rem;",
                h2 {
                    style: "margin: 0; font-size: 1.5rem; font-weight: 700; color: #0f172a; letter-spacing: -0.025em;",
                    "Resizable"
                }
                p {
                    style: "margin: 0; font-size: 0.875rem; color: #64748b;",
                    "Accessible split-pane layout with pointer drag, WAI-ARIA window splitter keyboard navigation, collapsible constraints, and unit-aware sizing."
                }
            }

            HorizontalSplitScenario {}
            VerticalCollapsibleScenario {}
        }
    }
}

#[component]
fn HorizontalSplitScenario() -> Element {
    let mut layout = use_signal(|| vec![40.0_f64, 60.0_f64]);
    let layout_text = format!(
        "{:.1}% / {:.1}%",
        layout().first().copied().unwrap_or(40.0),
        layout().get(1).copied().unwrap_or(60.0)
    );

    rsx! {
        div {
            style: CARD_STYLE,
            div {
                style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                div {
                    style: "display: flex; flex-direction: column; gap: 0.25rem;",
                    h3 {
                        style: "margin: 0; font-size: 1rem; font-weight: 600; color: #0f172a;",
                        "1. Horizontal Split Pane"
                    }
                    p {
                        style: "margin: 0; font-size: 0.75rem; color: #64748b;",
                        "Drag the separator or focus it and use ArrowLeft / ArrowRight, Shift+Arrow, Home, End, and Enter."
                    }
                }
                span {
                    id: "resizable-layout-readout",
                    class: "sw1a-pill-purple",
                    "{layout_text}"
                }
            }

            div {
                style: "height: 220px; border-radius: 0.75rem; border: 1px solid #cbd5e1; overflow: hidden; background-color: #f8fafc;",
                Resizable::PanelGroup {
                    id: "resizable-group",
                    orientation: ResizableOrientation::Horizontal,
                    on_layout_change: move |next: Vec<f64>| layout.set(next),

                    Resizable::Panel {
                        id: "resizable-panel-a",
                        default_size: ResizableSize::Percent(40.0),
                        min_size: ResizableSize::Percent(20.0),
                        style: "display: flex; flex-direction: column; justify-content: center; align-items: center; gap: 0.25rem; background-color: #ffffff; padding: 1rem;",
                        strong { style: "font-size: 0.875rem; color: #0f172a;", "Panel A" }
                        span { style: "font-size: 0.75rem; color: #64748b;", "Min 20%" }
                    }

                    Resizable::Handle {
                        id: "resizable-handle-0",
                        style: "width: 8px; background-color: #e2e8f0; cursor: col-resize; display: flex; align-items: center; justify-content: center;",
                        div {
                            style: "width: 2px; height: 28px; border-radius: 9999px; background-color: #94a3b8;",
                        }
                    }

                    Resizable::Panel {
                        id: "resizable-panel-b",
                        default_size: ResizableSize::Percent(60.0),
                        min_size: ResizableSize::Percent(20.0),
                        style: "display: flex; flex-direction: column; justify-content: center; align-items: center; gap: 0.25rem; background-color: #f8fafc; padding: 1rem;",
                        strong { style: "font-size: 0.875rem; color: #0f172a;", "Panel B" }
                        span { style: "font-size: 0.75rem; color: #64748b;", "Min 20%" }
                    }
                }
            }
        }
    }
}

#[component]
fn VerticalCollapsibleScenario() -> Element {
    let mut collapsed = use_signal(|| false);

    rsx! {
        div {
            style: CARD_STYLE,
            div {
                style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                div {
                    style: "display: flex; flex-direction: column; gap: 0.25rem;",
                    h3 {
                        style: "margin: 0; font-size: 1rem; font-weight: 600; color: #0f172a;",
                        "2. Vertical Collapsible Split"
                    }
                    p {
                        style: "margin: 0; font-size: 0.75rem; color: #64748b;",
                        "Double-click the handle or press Enter while focused to collapse/expand the top pane."
                    }
                }
                span {
                    class: "sw1a-pill-slate",
                    if collapsed() { "top: collapsed" } else { "top: expanded" }
                }
            }

            div {
                style: "height: 240px; border-radius: 0.75rem; border: 1px solid #cbd5e1; overflow: hidden; background-color: #f8fafc;",
                Resizable::PanelGroup {
                    id: "resizable-vertical-group",
                    orientation: ResizableOrientation::Vertical,

                    Resizable::Panel {
                        id: "resizable-vertical-top",
                        default_size: ResizableSize::Percent(45.0),
                        min_size: ResizableSize::Percent(20.0),
                        collapsible: true,
                        collapsed_size: ResizableSize::Percent(0.0),
                        on_collapse: move |_| collapsed.set(true),
                        on_expand: move |_| collapsed.set(false),
                        style: "display: flex; align-items: center; justify-content: center; background-color: #ffffff; font-size: 0.875rem; font-weight: 600; color: #0f172a;",
                        "Editor Viewport"
                    }

                    Resizable::Handle {
                        id: "resizable-vertical-handle",
                        style: "height: 8px; background-color: #e2e8f0; cursor: row-resize; display: flex; align-items: center; justify-content: center;",
                        div {
                            style: "height: 2px; width: 28px; border-radius: 9999px; background-color: #94a3b8;",
                        }
                    }

                    Resizable::Panel {
                        id: "resizable-vertical-bottom",
                        default_size: ResizableSize::Percent(55.0),
                        min_size: ResizableSize::Percent(25.0),
                        style: "display: flex; align-items: center; justify-content: center; background-color: #f8fafc; font-size: 0.875rem; font-weight: 600; color: #334155;",
                        "Output Console"
                    }
                }
            }
        }
    }
}
