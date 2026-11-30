use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const NAVIGATION_MENU_DOC: ComponentDoc = ComponentDoc {
    slug: "navigation-menu",
    title: "Navigation Menu",
    description: "Accessible site navigation landmark with hover-delay and skip-delay coordination, shared animated viewport, sliding indicator, nested sub-menus, and roving keyboard navigation.",
    keywords: "navigation menu navbar mega menu dropdown viewport indicator roving focus",
    features: &[
        "Semantic <nav> root with hover open delay (200ms), skip-delay window (300ms), and automatic or manual activation modes",
        "Shared NavigationMenuViewport automatically measuring active panel dimensions into --monoxus-navigation-menu-viewport-* and --radix-navigation-menu-viewport-* CSS variables",
        "Sliding NavigationMenuIndicator tracking the active trigger's offset and size with ResizeObserver synchronization",
        "Directional motion attributes (data-motion=\"from-start\" | \"from-end\" | \"to-start\" | \"to-end\") and presence animation hooks",
        "Nested NavigationMenuSub support, focus proxy tab handoff between triggers and viewport panels, and roving arrow-key navigation",
    ],
    anatomy: "use monoxus::NavigationMenu;\n\nrsx! {\n    NavigationMenu::Root {\n        NavigationMenu::List {\n            NavigationMenu::Item { value: \"guides\",\n                NavigationMenu::Trigger { \"Guides\" }\n                NavigationMenu::Content {\n                    NavigationMenu::Link { href: \"/docs/overview/getting-started\", \"Getting Started\" }\n                }\n            }\n            NavigationMenu::Indicator {}\n        }\n        NavigationMenu::Viewport {}\n    }\n}",
    source_path: "src/navigation_menu/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/examples/disclosure-navigation/",
    aria_label: "WAI-ARIA Disclosure Navigation Pattern",
    parts: &[
        PartDoc {
            name: "NavigationMenuRoot",
            description: "Top-level <nav> landmark managing active item value, hover/skip delay timers, orientation, direction, and shared viewport/indicator state.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active item value (empty string when closed)." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active item value when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Called when the active menu item value changes." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Called when the active menu item value changes, providing a ChangeEvent with value and change provenance." },
                PropDoc { name: "delay_duration", type_simple: "u64", type_full: "u64", default: Some("200"), required: false, description: "Hover delay in milliseconds before opening a menu panel." },
                PropDoc { name: "skip_delay_duration", type_simple: "u64", type_full: "u64", default: Some("300"), required: false, description: "Window in milliseconds after closing during which hovering another trigger opens immediately." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<monoxus::foundation::shared::Direction>", default: None, required: false, description: "Reading direction override (Ltr or Rtl)." },
                PropDoc { name: "orientation", type_simple: "Orientation", type_full: "monoxus::foundation::shared::Orientation", default: Some("Orientation::Horizontal"), required: false, description: "Layout and keyboard navigation axis (Horizontal or Vertical)." },
                PropDoc { name: "activation_mode", type_simple: "NavigationMenuActivationMode", type_full: "monoxus::navigation_menu::NavigationMenuActivationMode (Automatic | Manual)", default: Some("NavigationMenuActivationMode::Automatic"), required: false, description: "Whether hovering triggers opens panels automatically or requires explicit activation." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Menu orientation." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-root", values: "\"\"", description: "Identifies the navigation menu root element." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuSub",
            description: "Nested sub-menu scope rendered inside a NavigationMenuContent panel with independent active value and orientation.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Controlled active sub-menu item value." },
                PropDoc { name: "default_value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Initial active sub-menu item value when uncontrolled." },
                PropDoc { name: "on_value_change", type_simple: "EventHandler<String>", type_full: "Option<EventHandler<String>>", default: None, required: false, description: "Called when the active sub-menu item changes." },
                PropDoc { name: "on_value_change_details", type_simple: "EventHandler<ChangeEvent<String>>", type_full: "Option<EventHandler<ChangeEvent<String>>>", default: None, required: false, description: "Called when the active sub-menu item changes, providing a ChangeEvent with value and change provenance." },
                PropDoc { name: "orientation", type_simple: "Orientation", type_full: "monoxus::foundation::shared::Orientation", default: Some("Orientation::Horizontal"), required: false, description: "Sub-menu orientation." },
                PropDoc { name: "activation_mode", type_simple: "NavigationMenuActivationMode", type_full: "Option<monoxus::navigation_menu::NavigationMenuActivationMode>", default: None, required: false, description: "Overrides parent activation_mode when set." },
                PropDoc { name: "disable_toggle", type_simple: "bool", type_full: "bool", default: Some("true"), required: false, description: "Prevents clicking the currently active sub-menu trigger from closing it." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Sub-menu orientation." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-sub", values: "\"\"", description: "Identifies the navigation sub-menu container." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuList",
            description: "Roving-focus <ul> container wrapped in a relative positioning track that hosts NavigationMenuItem children and the NavigationMenuIndicator slot.",
            props: &[],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Inherited menu orientation." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-list", values: "\"\"", description: "Identifies the navigation menu list element." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-track", values: "\"\"", description: "Identifies the outer relative track wrapper hosting the indicator." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuItem",
            description: "List item (<li>) scoping a NavigationMenuTrigger/NavigationMenuContent pair or a top-level NavigationMenuLink.",
            props: &[
                PropDoc { name: "value", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Unique item identifier matching NavigationMenuRoot value (auto-generated when omitted)." },
                PropDoc { name: "open_on_hover", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Per-item override for hover-to-open behavior." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-monoxus-navigation-menu-item", values: "\"\"", description: "Identifies a navigation menu item." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuTrigger",
            description: "Disclosure button that opens its sibling NavigationMenuContent on hover or click and manages focus-proxy handoff into the viewport.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables this trigger and excludes it from roving focus." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Whether this trigger's content panel is currently open." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled; omitted when enabled." },
                DataAttrDoc { name: "data-value", values: "<value>", description: "Resolved item value." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-trigger", values: "\"\"", description: "Identifies the navigation menu trigger button." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuContent",
            description: "Menu panel rendered either inline below its trigger or inside the shared NavigationMenuViewport, with directional motion attributes and dismiss handling.",
            props: &[
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the content panel mounted when closed." },
                PropDoc { name: "on_escape_key_down", type_simple: "EventHandler<EscapeKeyDownEvent>", type_full: "Option<EventHandler<EscapeKeyDownEvent>>", default: None, required: false, description: "Preventable callback fired when Escape is pressed." },
                PropDoc { name: "on_pointer_down_outside", type_simple: "EventHandler<PointerDownOutsideEvent>", type_full: "Option<EventHandler<PointerDownOutsideEvent>>", default: None, required: false, description: "Preventable callback fired on pointer down outside the menu." },
                PropDoc { name: "on_focus_outside", type_simple: "EventHandler<FocusOutsideEvent>", type_full: "Option<EventHandler<FocusOutsideEvent>>", default: None, required: false, description: "Preventable callback fired when focus moves outside the menu." },
                PropDoc { name: "on_interact_outside", type_simple: "EventHandler<InteractOutsideEvent>", type_full: "Option<EventHandler<InteractOutsideEvent>>", default: None, required: false, description: "Preventable callback fired on outside pointer or focus interaction." },
                PropDoc { name: "escape_keydown_behavior", type_simple: "NavigationMenuOutsideBehavior", type_full: "monoxus::navigation_menu::NavigationMenuOutsideBehavior (Close | Ignore)", default: Some("NavigationMenuOutsideBehavior::Close"), required: false, description: "Policy controlling whether Escape closes the menu." },
                PropDoc { name: "interact_outside_behavior", type_simple: "NavigationMenuOutsideBehavior", type_full: "monoxus::navigation_menu::NavigationMenuOutsideBehavior (Close | Ignore)", default: Some("NavigationMenuOutsideBehavior::Close"), required: false, description: "Policy controlling whether outside interaction closes the menu." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current panel open state." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Inherited menu orientation." },
                DataAttrDoc { name: "data-motion", values: "\"from-start\" | \"from-end\" | \"to-start\" | \"to-end\"", description: "Directional transition hint when switching between items." },
                DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
                DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while closing exit animations are active." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-content", values: "\"\"", description: "Identifies the navigation menu content panel." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuLink",
            description: "Navigational <a> link participating in roving focus at the top level or arrow/tab navigation inside NavigationMenuContent, with preventable on_select dismissal.",
            props: &[
                PropDoc { name: "active", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Marks this link as the current page (`aria-current=\"page\"` and `data-active`)." },
                PropDoc { name: "on_select", type_simple: "EventHandler<NavigationMenuLinkSelectEvent>", type_full: "Option<EventHandler<NavigationMenuLinkSelectEvent>>", default: None, required: false, description: "Preventable selection callback; call `prevent_default()` to keep the menu open." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-active", values: "\"\"", description: "Present when `active` is true; omitted otherwise." },
                DataAttrDoc { name: "data-focused", values: "\"\"", description: "Present while the link holds DOM focus." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-link", values: "\"\"", description: "Identifies a navigation menu link." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "NavigationMenuIndicator",
            description: "Optional visual pointer rendered in the NavigationMenuList track that measures and tracks the currently active trigger.",
            props: &[
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the indicator mounted when no item is open." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"visible\" | \"hidden\"", description: "Indicator visibility state." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Inherited menu orientation." },
                DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
                DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while closing exit animations are active." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-indicator", values: "\"\"", description: "Identifies the navigation menu indicator element." },
            ],
            css_vars: &[
                CssVarDoc { name: "--monoxus-navigation-menu-indicator-translate-x", description: "Active trigger horizontal offset in pixels (horizontal orientation)." },
                CssVarDoc { name: "--monoxus-navigation-menu-indicator-translate-y", description: "Active trigger vertical offset in pixels (vertical orientation)." },
                CssVarDoc { name: "--radix-navigation-menu-indicator-translate-x", description: "Radix-compatible active trigger horizontal offset in pixels." },
                CssVarDoc { name: "--radix-navigation-menu-indicator-translate-y", description: "Radix-compatible active trigger vertical offset in pixels." },
            ],
        },
        PartDoc {
            name: "NavigationMenuViewport",
            description: "Shared animated container that renders the active NavigationMenuContent panel and exposes its measured width and height via CSS custom properties.",
            props: &[
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the viewport mounted when closed." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"open\" | \"closed\"", description: "Current viewport open state." },
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Inherited menu orientation." },
                DataAttrDoc { name: "data-starting-style", values: "\"\"", description: "Present on the initial enter frame before settling to idle." },
                DataAttrDoc { name: "data-ending-style", values: "\"\"", description: "Present while closing exit animations are active." },
                DataAttrDoc { name: "data-monoxus-navigation-menu-viewport", values: "\"\"", description: "Identifies the navigation menu viewport element." },
            ],
            css_vars: &[
                CssVarDoc { name: "--monoxus-navigation-menu-viewport-width", description: "Measured active panel width in pixels." },
                CssVarDoc { name: "--monoxus-navigation-menu-viewport-height", description: "Measured active panel height in pixels." },
                CssVarDoc { name: "--radix-navigation-menu-viewport-width", description: "Radix-compatible measured active panel width in pixels." },
                CssVarDoc { name: "--radix-navigation-menu-viewport-height", description: "Radix-compatible measured active panel height in pixels." },
            ],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowLeft / ArrowRight", description: "Moves roving focus between top-level triggers and links in horizontal mode, or between focusable links inside NavigationMenuContent." },
        KeyboardDoc { key: "ArrowDown / ArrowUp", description: "Enters open NavigationMenuContent from a horizontal trigger (ArrowDown), moves roving focus in vertical mode, or moves between items inside content." },
        KeyboardDoc { key: "Home / End", description: "Moves roving focus to the first or last enabled trigger/link in NavigationMenuList." },
        KeyboardDoc { key: "Tab / Shift + Tab", description: "Moves focus from an open trigger into its NavigationMenuContent (via focus proxy when using a viewport) and out to the next/previous trigger." },
        KeyboardDoc { key: "Escape", description: "Closes the open NavigationMenuContent panel and restores focus to its NavigationMenuTrigger." },
    ],
};
