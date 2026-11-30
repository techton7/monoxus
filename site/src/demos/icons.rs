use dioxus::prelude::*;

#[component]
pub fn ChevronDownIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "m6 9 6 6 6-6" }
        }
    }
}

#[component]
pub fn ChevronLeftIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "m15 18-6-6 6-6" }
        }
    }
}

#[component]
pub fn ChevronRightIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "m9 18 6-6-6-6" }
        }
    }
}

#[component]
pub fn CheckIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "M20 6 9 17l-5-5" }
        }
    }
}

#[component]
pub fn MinusIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "M5 12h14" }
        }
    }
}

#[component]
pub fn CloseIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "M18 6 6 18" }
            path { d: "m6 6 12 12" }
        }
    }
}

#[component]
pub fn DotIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "currentColor",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            circle { cx: "12", cy: "12", r: "4" }
        }
    }
}

#[component]
pub fn ExternalLinkIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "M15 3h6v6" }
            path { d: "M10 14 21 3" }
            path { d: "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" }
        }
    }
}

#[component]
pub fn EllipsisIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "currentColor",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            circle { cx: "5", cy: "12", r: "1.5" }
            circle { cx: "12", cy: "12", r: "1.5" }
            circle { cx: "19", cy: "12", r: "1.5" }
        }
    }
}

#[component]
pub fn StarIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default = true)] filled: bool,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: if filled { "currentColor" } else { "none" },
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z" }
        }
    }
}

#[component]
pub fn SearchIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            circle { cx: "11", cy: "11", r: "8" }
            path { d: "m21 21-4.3-4.3" }
        }
    }
}

#[component]
pub fn BellIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            path { d: "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" }
            path { d: "M10.3 21a1.94 1.94 0 0 0 3.4 0" }
        }
    }
}

#[component]
pub fn SettingsIcon(
    #[props(default = "h-4 w-4".to_string(), into)] class: String,
    #[props(default)] attributes: Vec<Attribute>,
) -> Element {
    let has_aria_hidden = attributes.iter().any(|a| a.name == "aria-hidden");
    rsx! {
        svg {
            class: "{class}",
            width: "16",
            height: "16",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": (!has_aria_hidden).then_some("true"),
            ..attributes,
            circle { cx: "12", cy: "12", r: "3" }
            path { d: "M12 2v2" }
            path { d: "M12 20v2" }
            path { d: "m4.93 4.93 1.41 1.41" }
            path { d: "m17.66 17.66 1.41 1.41" }
            path { d: "M2 12h2" }
            path { d: "M20 12h2" }
            path { d: "m6.34 17.66-1.41 1.41" }
            path { d: "m19.07 4.93-1.41 1.41" }
        }
    }
}
