use dioxus::prelude::*;
use dioxus_icons::lucide::Info;
use monoxus::Popover;
use monoxus::foundation::overlay::PlacementSide;

use crate::api_schema::{
    CssVarDoc, DataAttrDoc, KeyboardDoc, PropDoc, is_fragment_part, lookup_type_definition,
};

#[derive(Props, Clone, PartialEq)]
pub struct PropsTableProps {
    pub part_name: &'static str,
    pub props: &'static [PropDoc],
}

fn render_props_table(part_name: &'static str, rows: &'static [PropDoc]) -> Element {
    rsx! {
        table {
            class: "w-full border-collapse text-left text-sm",
            thead {
                class: "border-b border-border-card bg-muted/50",
                tr {
                    th { class: "w-[22%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Prop" }
                    th { class: "w-[28%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Type" }
                    th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                }
            }
            tbody {
                for prop in rows.iter() {
                    {
                        let row_id = format!("{}-{}", part_name, prop.name);
                        let type_def = lookup_type_definition(prop.type_simple, prop.type_full);
                        let show_type_popover =
                            prop.type_full != prop.type_simple || type_def.is_some();
                        rsx! {
                            tr {
                                key: "{prop.name}",
                                id: "{row_id}",
                                class: "scroll-mt-24 border-t border-border-card transition-colors hover:bg-muted/25",
                                td {
                                    class: "whitespace-nowrap px-4 py-3 align-top",
                                    code {
                                        class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs font-semibold text-foreground",
                                        "{prop.name}"
                                        if prop.required {
                                            span { class: "ml-0.5 text-destructive", "*" }
                                        }
                                    }
                                }
                                td {
                                    class: "px-4 py-3 align-top",
                                    div {
                                        class: "inline-flex items-center gap-1.5",
                                        code {
                                            class: "rounded border border-border-card bg-background-alt px-1.5 py-0.5 font-mono text-xs text-foreground-alt",
                                            "{prop.type_simple}"
                                        }
                                        if show_type_popover {
                                            Popover::Root {
                                                Popover::Trigger {
                                                    class: "inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
                                                    span { class: "sr-only", "Type definition for {prop.name}" }
                                                    Info { class: "h-3.5 w-3.5", "aria-hidden": "true" }
                                                }
                                                Popover::Portal {
                                                    Popover::Content {
                                                        side: PlacementSide::Top,
                                                        side_offset: 6.0,
                                                        class: "z-50 max-w-sm rounded-card-sm border border-border-card bg-background p-3.5 text-xs leading-relaxed text-foreground shadow-popover outline-hidden",
                                                        div {
                                                            class: "font-mono text-[11px] font-semibold text-foreground break-all",
                                                            "{prop.type_full}"
                                                        }
                                                        if let Some(def) = type_def {
                                                            pre {
                                                                class: "mt-2 overflow-x-auto overscroll-x-contain rounded border border-border-card bg-muted/60 p-2.5 font-mono text-[11px] leading-relaxed text-foreground-alt",
                                                                code { "{def}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        {()}
                                    }
                                }
                                td {
                                    class: "px-4 py-3 align-top text-xs leading-relaxed text-foreground-alt",
                                    p { "{prop.description}" }
                                    if prop.required {
                                        div {
                                            class: "mt-1.5",
                                            span {
                                                class: "inline-flex items-center rounded bg-destructive/10 px-1.5 py-0.5 font-mono text-[11px] font-medium text-destructive",
                                                "Required"
                                            }
                                        }
                                    } else if let Some(default_val) = prop.default {
                                        div {
                                            class: "mt-1.5 flex items-center gap-1.5 text-[11px] text-muted-foreground",
                                            span { "Default:" }
                                            code {
                                                class: "rounded bg-muted/60 px-1.5 py-0.5 font-mono text-[11px] text-foreground-alt",
                                                "{default_val}"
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
    }
}

/// Scannable 3-column Props reference table (`Prop` | `Type` | `Description`) with
/// expandable type-definition popovers and a concise Common Props note.
#[component]
pub fn PropsTable(props: PropsTableProps) -> Element {
    let part_name = props.part_name;
    let all_props = props.props;
    let is_fragment = is_fragment_part(part_name);

    rsx! {
        if !all_props.is_empty() {
            div {
                class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
                {render_props_table(part_name, all_props)}
            }
        }
        if is_fragment {
            p {
                class: "my-2.5 text-xs leading-relaxed text-muted-foreground",
                "Non-DOM context provider. Also accepts "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "id" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "agent" }
                ", and "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "children" }
                "."
            }
        } else {
            p {
                class: "my-2.5 text-xs leading-relaxed text-muted-foreground",
                "Also accepts "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "id" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "class" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "style" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "child" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "on_mounted" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "agent" }
                ", and standard HTML/ARIA attributes via "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "GlobalAttributes" }
                " — see "
                a {
                    href: "/docs/guides/composition#common-props",
                    class: "font-medium text-foreground underline underline-offset-4 hover:text-foreground/80",
                    "Common Props"
                }
                "."
            }
        }
    }
}

/// Data attributes exposed on rendered DOM elements for styling hooks.
#[component]
pub fn DataAttributesTable(attrs: &'static [DataAttrDoc]) -> Element {
    if attrs.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
            table {
                class: "w-full border-collapse text-left text-sm",
                thead {
                    class: "border-b border-border-card bg-muted/50",
                    tr {
                        th { class: "w-[34%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Data attribute" }
                        th { class: "w-[26%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Values" }
                        th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                    }
                }
                tbody {
                    for item in attrs.iter() {
                        tr {
                            key: "{item.name}",
                            class: "border-t border-border-card transition-colors hover:bg-muted/25",
                            td {
                                class: "px-4 py-2.5 align-top font-mono text-xs font-medium text-foreground",
                                "{item.name}"
                            }
                            td {
                                class: "px-4 py-2.5 align-top",
                                code {
                                    class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground-alt",
                                    "{item.values}"
                                }
                            }
                            td {
                                class: "px-4 py-2.5 align-top text-xs leading-relaxed text-foreground-alt",
                                "{item.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// CSS custom properties dynamically populated by a component part.
#[component]
pub fn CssVariablesTable(vars: &'static [CssVarDoc]) -> Element {
    if vars.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
            table {
                class: "w-full border-collapse text-left text-sm",
                thead {
                    class: "border-b border-border-card bg-muted/50",
                    tr {
                        th { class: "w-[42%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "CSS Variable" }
                        th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                    }
                }
                tbody {
                    for var in vars.iter() {
                        tr {
                            key: "{var.name}",
                            class: "border-t border-border-card transition-colors hover:bg-muted/25",
                            td {
                                class: "px-4 py-2.5 align-top font-mono text-xs font-medium text-foreground",
                                "{var.name}"
                            }
                            td {
                                class: "px-4 py-2.5 align-top text-xs leading-relaxed text-foreground-alt",
                                "{var.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// WAI-ARIA keyboard interactions table with `<kbd>` key chips.
#[component]
pub fn KeyboardTable(keys: &'static [KeyboardDoc]) -> Element {
    if keys.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
            table {
                class: "w-full border-collapse text-left text-sm",
                thead {
                    class: "border-b border-border-card bg-muted/50",
                    tr {
                        th { class: "w-[32%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Key" }
                        th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                    }
                }
                tbody {
                    for item in keys.iter() {
                        tr {
                            key: "{item.key}",
                            class: "border-t border-border-card transition-colors hover:bg-muted/25",
                            td {
                                class: "px-4 py-2.5 align-top",
                                kbd {
                                    class: "inline-flex items-center rounded border border-border-input bg-muted/70 px-2 py-0.5 font-mono text-xs font-medium text-foreground shadow-kbd",
                                    "{item.key}"
                                }
                            }
                            td {
                                class: "px-4 py-2.5 align-top text-xs leading-relaxed text-foreground-alt",
                                "{item.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}
