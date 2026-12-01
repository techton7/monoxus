use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

#[derive(Clone)]
struct MonoxusMarkIdCounter(Rc<Cell<usize>>);

#[component]
pub fn MonoxusMark(#[props(default = "h-5 w-5".to_string())] class: String) -> Element {
    let counter = use_root_context(|| MonoxusMarkIdCounter(Rc::new(Cell::new(0))));
    let instance_id = use_hook(|| {
        let id = counter.0.get();
        counter.0.set(id + 1);
        id
    });
    let clip_id = format!("monoxus-mark-horizontal-cut-{instance_id}");
    let mask_id = format!("monoxus-mark-strand-cutout-{instance_id}");
    let mask_url = format!("url(#{mask_id})");
    let clip_url = format!("url(#{clip_id})");
    let strand_path = "M 184, 12 C 184, 55 135, 76 92, 106 C 66, 120 66, 136 92, 150 C 135, 180 184, 201 184, 244";

    rsx! {
        svg {
            class: "{class}",
            width: "20",
            height: "20",
            view_box: "0 0 256 256",
            "aria-hidden": "true",
            defs {
                clipPath {
                    id: "{clip_id}",
                    rect { x: "0", y: "24", width: "256", height: "208" }
                }
                mask {
                    id: "{mask_id}",
                    rect { width: "256", height: "256", fill: "white" }
                    path {
                        d: "{strand_path}",
                        fill: "none",
                        stroke: "black",
                        stroke_width: "42",
                        stroke_linecap: "butt",
                        stroke_linejoin: "round",
                    }
                }
            }
            g {
                class: "base-bars",
                "mask": "{mask_url}",
                stroke: "currentColor",
                stroke_width: "16",
                stroke_linecap: "butt",
                line { x1: "68", y1: "52", x2: "188", y2: "52" }
                line { x1: "68", y1: "84", x2: "188", y2: "84" }
                line { x1: "68", y1: "116", x2: "188", y2: "116" }
                line { x1: "68", y1: "148", x2: "188", y2: "148" }
                line { x1: "68", y1: "180", x2: "188", y2: "180" }
                line { x1: "68", y1: "212", x2: "188", y2: "212" }
            }
            g {
                "clip-path": "{clip_url}",
                path {
                    d: "{strand_path}",
                    fill: "none",
                    stroke: "#00a8d6",
                    stroke_width: "26",
                    stroke_linecap: "butt",
                    stroke_linejoin: "round",
                }
            }
        }
    }
}

#[component]
pub fn GithubIcon(#[props(default = "h-4 w-4".to_string())] class: String) -> Element {
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "currentColor",
            "aria-hidden": "true",
            path {
                d: "M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z",
            }
        }
    }
}
