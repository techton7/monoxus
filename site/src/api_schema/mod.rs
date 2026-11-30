mod shared_menu;
mod types_ref;

#[allow(unused_imports)]
pub use types_ref::lookup_type_definition;

mod accessible_icon;
mod accordion;
mod alert_dialog;
mod aspect_ratio;
mod avatar;
mod button;
mod calendar;
mod checkbox;
mod collapsible;
mod combobox;
mod command;
mod context_menu;
mod date_field;
mod date_picker;
mod date_range_field;
mod date_range_picker;
mod dialog;
mod dropdown_menu;
mod field;
mod hover_card;
mod label;
mod menubar;
mod meter;
mod navigation_menu;
mod pagination;
mod pin_input;
mod popover;
mod progress;
mod radio_group;
mod range_calendar;
mod rating_group;
mod scroll_area;
mod select;
mod separator;
mod slider;
mod switch;
mod tabs;
mod time_field;
mod time_range_field;
mod toast;
mod toggle;
mod toggle_group;
mod toolbar;
mod tooltip;
mod visually_hidden;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropDoc {
    pub name: &'static str,
    pub type_simple: &'static str,
    pub type_full: &'static str,
    pub default: Option<&'static str>,
    pub required: bool,
    pub description: &'static str,
}

pub(super) const PROP_FLOATING_CHILD: PropDoc = PropDoc {
    name: "child",
    type_simple: "Callback<FloatingContentChildProps, Element>",
    type_full: "Option<Callback<FloatingContentChildProps, Element>>",
    default: None,
    required: false,
    description: "Custom render callback receiving `FloatingContentChildProps { wrapper_props, props }` for composing both the floating positioning wrapper and inner content element.",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataAttrDoc {
    pub name: &'static str,
    pub values: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CssVarDoc {
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyboardDoc {
    pub key: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartDoc {
    pub name: &'static str,
    pub description: &'static str,
    pub props: &'static [PropDoc],
    pub data_attrs: &'static [DataAttrDoc],
    pub css_vars: &'static [CssVarDoc],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentDoc {
    pub slug: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub keywords: &'static str,
    pub features: &'static [&'static str],
    pub anatomy: &'static str,
    pub source_path: &'static str,
    pub aria_url: &'static str,
    pub aria_label: &'static str,
    pub parts: &'static [PartDoc],
    pub keyboard: &'static [KeyboardDoc],
}

static ALL_COMPONENT_DOCS: &[ComponentDoc] = &[
    accessible_icon::ACCESSIBLE_ICON_DOC,
    accordion::ACCORDION_DOC,
    alert_dialog::ALERT_DIALOG_DOC,
    aspect_ratio::ASPECT_RATIO_DOC,
    avatar::AVATAR_DOC,
    button::BUTTON_DOC,
    calendar::CALENDAR_DOC,
    checkbox::CHECKBOX_DOC,
    collapsible::COLLAPSIBLE_DOC,
    combobox::COMBOBOX_DOC,
    command::COMMAND_DOC,
    context_menu::CONTEXT_MENU_DOC,
    date_field::DATE_FIELD_DOC,
    date_picker::DATE_PICKER_DOC,
    date_range_field::DATE_RANGE_FIELD_DOC,
    date_range_picker::DATE_RANGE_PICKER_DOC,
    dialog::DIALOG_DOC,
    dropdown_menu::DROPDOWN_MENU_DOC,
    field::FIELD_DOC,
    hover_card::HOVER_CARD_DOC,
    label::LABEL_DOC,
    menubar::MENUBAR_DOC,
    meter::METER_DOC,
    navigation_menu::NAVIGATION_MENU_DOC,
    pagination::PAGINATION_DOC,
    pin_input::PIN_INPUT_DOC,
    popover::POPOVER_DOC,
    progress::PROGRESS_DOC,
    radio_group::RADIO_GROUP_DOC,
    range_calendar::RANGE_CALENDAR_DOC,
    rating_group::RATING_GROUP_DOC,
    scroll_area::SCROLL_AREA_DOC,
    select::SELECT_DOC,
    separator::SEPARATOR_DOC,
    slider::SLIDER_DOC,
    switch::SWITCH_DOC,
    tabs::TABS_DOC,
    time_field::TIME_FIELD_DOC,
    time_range_field::TIME_RANGE_FIELD_DOC,
    toast::TOAST_DOC,
    toggle::TOGGLE_DOC,
    toggle_group::TOGGLE_GROUP_DOC,
    toolbar::TOOLBAR_DOC,
    tooltip::TOOLTIP_DOC,
    visually_hidden::VISUALLY_HIDDEN_DOC,
];

pub fn all_component_docs() -> &'static [ComponentDoc] {
    ALL_COMPONENT_DOCS
}

pub fn find_component_doc(slug: &str) -> Option<&'static ComponentDoc> {
    ALL_COMPONENT_DOCS.iter().find(|doc| doc.slug == slug)
}

pub fn is_fragment_part(part_name: &str) -> bool {
    matches!(
        part_name,
        "DialogRoot"
            | "AlertDialogRoot"
            | "PopoverRoot"
            | "TooltipRoot"
            | "TooltipProvider"
            | "HoverCardRoot"
            | "SelectRoot"
            | "ComboboxRoot"
            | "DropdownMenuRoot"
            | "ContextMenuRoot"
            | "DatePickerRoot"
            | "DateRangePickerRoot"
            | "ToastProvider"
    ) || part_name.ends_with("Portal")
        || part_name.ends_with("Sub")
}

pub fn part_display_name(doc: &ComponentDoc, part: &PartDoc) -> String {
    match doc.slug {
        "accessible-icon" | "aspect-ratio" | "button" | "label" | "meter" | "separator"
        | "toggle" | "visually-hidden" => {
            if part.name == "MeterRoot" {
                "Meter".to_string()
            } else {
                part.name.to_string()
            }
        }
        _ => {
            let namespace: String = doc
                .slug
                .split('-')
                .filter(|seg| !seg.is_empty())
                .map(|seg| {
                    let mut chars = seg.chars();
                    match chars.next() {
                        Some(first) => {
                            let mut s = first.to_ascii_uppercase().to_string();
                            s.push_str(chars.as_str());
                            s
                        }
                        None => String::new(),
                    }
                })
                .collect();
            if let Some(suffix) = part.name.strip_prefix(&namespace) {
                if !suffix.is_empty() {
                    return format!("{namespace}::{suffix}");
                }
            }
            let reexport_prefixes: &[&str] = match doc.slug {
                "alert-dialog" => &["Dialog"],
                "range-calendar" => &["Calendar"],
                "date-picker" => &["Popover", "DateField", "Calendar"],
                "date-range-picker" => &[
                    "Popover",
                    "DateRangeField",
                    "DateField",
                    "RangeCalendar",
                    "Calendar",
                ],
                _ => &[],
            };
            for prefix in reexport_prefixes {
                if let Some(suffix) = part.name.strip_prefix(prefix) {
                    if !suffix.is_empty() {
                        return format!("{namespace}::{suffix}");
                    }
                }
            }
            part.name.to_string()
        }
    }
}

pub fn component_to_markdown(
    doc: &ComponentDoc,
    demo_source: &str,
    icons_source: Option<&str>,
) -> String {
    let mut md = String::new();
    md.push_str(&format!("# {}\n\n", doc.title));
    md.push_str(&format!("{}\n\n", doc.description));
    md.push_str(&format!(
        "- Source: `{}`\n- Accessibility: [{}]({})\n\n",
        doc.source_path, doc.aria_label, doc.aria_url
    ));

    if !doc.features.is_empty() {
        md.push_str("## Features\n\n");
        for feat in doc.features {
            md.push_str(&format!("- {feat}\n"));
        }
        md.push('\n');
    }

    if !demo_source.trim().is_empty() {
        md.push_str("## Example\n\n```rust\n");
        md.push_str(demo_source.trim());
        md.push_str("\n```\n\n");
    }

    if let Some(icons) = icons_source {
        if !icons.trim().is_empty() {
            md.push_str("### icons.rs\n\n```rust\n");
            md.push_str(icons.trim());
            md.push_str("\n```\n\n");
        }
    }

    md.push_str("## Anatomy\n\n```rust\n");
    md.push_str(doc.anatomy.trim());
    md.push_str("\n```\n\n");

    md.push_str("## API Reference\n\n");
    for part in doc.parts {
        let display_name = part_display_name(doc, part);
        md.push_str(&format!("### {}\n\n{}\n\n", display_name, part.description));
        if !part.props.is_empty() {
            md.push_str("| Prop | Type | Default | Description |\n|---|---|---|---|\n");
            for prop in part.props {
                let def = if prop.required {
                    "Required".to_string()
                } else {
                    prop.default.unwrap_or("—").to_string()
                };
                md.push_str(&format!(
                    "| `{}` | `{}` | `{}` | {} |\n",
                    prop.name, prop.type_simple, def, prop.description
                ));
            }
            md.push('\n');
        }
        if is_fragment_part(part.name) {
            md.push_str("*Non-DOM context provider. Accepts `id`, `agent`, and `children`.*\n\n");
        } else {
            md.push_str("*Accepts standard HTML/ARIA `attributes`, `class`, `style`, `id`, `child`, `on_mounted`, and `agent`. See [Common Props](/docs/guides/composition#common-props).*\n\n");
        }
        if !part.data_attrs.is_empty() {
            md.push_str("| Data Attribute | Values | Description |\n|---|---|---|\n");
            for attr in part.data_attrs {
                md.push_str(&format!(
                    "| `{}` | `{}` | {} |\n",
                    attr.name, attr.values, attr.description
                ));
            }
            md.push('\n');
        }
        if !part.css_vars.is_empty() {
            md.push_str("| CSS Custom Property | Description |\n|---|---|\n");
            for var in part.css_vars {
                md.push_str(&format!("| `{}` | {} |\n", var.name, var.description));
            }
            md.push('\n');
        }
    }

    if !doc.keyboard.is_empty() {
        md.push_str("## Keyboard Interactions\n\n| Key | Description |\n|---|---|\n");
        for kb in doc.keyboard {
            md.push_str(&format!("| `{}` | {} |\n", kb.key, kb.description));
        }
    }

    md
}
