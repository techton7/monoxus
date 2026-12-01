use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use ui_sdk::message_scroller::{
    ButtonDirection, DEFAULT_SCROLL_EDGE_THRESHOLD, DEFAULT_SCROLL_MARGIN,
    DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK, DefaultScrollPosition, MessageScrollerVisibilityState,
    ScrollBehavior, ScrollOptions,
};

use crate::foundation::{
    browser::{ResizeObserverBox, WatcherGuard, start_element_scroll_monitor, start_resize_monitor},
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    shared::use_stable_id,
};

use super::runtime::{
    MessageScrollerConfig, MessageScrollerContext, try_use_message_scroller_context,
    use_message_scroller_context, use_message_scroller_runtime,
};

fn keyboard_event_to_scroll_key(key: &Key) -> Option<&'static str> {
    match key {
        Key::Named(NamedKey::ArrowUp) => Some("ArrowUp"),
        Key::Named(NamedKey::ArrowDown) => Some("ArrowDown"),
        Key::Named(NamedKey::Home) => Some("Home"),
        Key::Named(NamedKey::End) => Some("End"),
        Key::Named(NamedKey::PageUp) => Some("PageUp"),
        Key::Named(NamedKey::PageDown) => Some("PageDown"),
        Key::Character(s) if s == " " => Some(" "),
        _ => None,
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerProviderProps {
    pub children: Element,
}

/// Optional provider that shares a [`super::MessageScrollerRuntime`] across a
/// sibling [`MessageScrollerRoot`] and external controls (e.g., buttons or
/// transcript indicators).
#[component]
pub fn MessageScrollerProvider(props: MessageScrollerProviderProps) -> Element {
    let runtime = use_message_scroller_runtime();
    use_context_provider(|| MessageScrollerContext { runtime });
    props.children
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub auto_scroll: bool,
    #[props(default = Some(DefaultScrollPosition::End))]
    pub default_scroll_position: Option<DefaultScrollPosition>,
    #[props(default)]
    pub scroll_edge_threshold: Option<f64>,
    #[props(default)]
    pub scroll_previous_item_peek: Option<f64>,
    #[props(default)]
    pub scroll_margin: Option<f64>,
    #[props(default = true)]
    pub preserve_scroll_on_prepend: bool,
    #[props(default)]
    pub on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Root container for a message scroller. Reuses an enclosing
/// [`MessageScrollerProvider`] context if present, or creates its own.
#[component]
pub fn MessageScrollerRoot(props: MessageScrollerRootProps) -> Element {
    let inherited = use_hook(try_use_message_scroller_context);
    let own_runtime = use_message_scroller_runtime();
    let runtime = inherited.map(|ctx| ctx.runtime).unwrap_or(own_runtime);
    use_context_provider(|| MessageScrollerContext { runtime });

    runtime.configure(
        MessageScrollerConfig {
            auto_scroll: props.auto_scroll,
            default_scroll_position: props.default_scroll_position,
            scroll_edge_threshold: props
                .scroll_edge_threshold
                .unwrap_or(DEFAULT_SCROLL_EDGE_THRESHOLD),
            scroll_previous_item_peek: props
                .scroll_previous_item_peek
                .unwrap_or(DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK),
            scroll_margin: props.scroll_margin.unwrap_or(DEFAULT_SCROLL_MARGIN),
            preserve_scroll_on_prepend: props.preserve_scroll_on_prepend,
        },
        props.on_visibility_change,
    );

    let attrs = runtime.state.read().root_attrs();
    let mut base = Vec::with_capacity(5);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_attr_opt(&mut base, "data-scrollable", attrs.data_scrollable());
    push_attr_opt(&mut base, "data-autoscrolling", attrs.data_autoscrolling());
    push_attr_opt(&mut base, "data-pending-scroll", attrs.data_pending_scroll());

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_scroll: Option<EventHandler<ScrollEvent>>,
    #[props(default)]
    pub on_wheel: Option<EventHandler<WheelEvent>>,
    #[props(default)]
    pub on_pointer_down: Option<EventHandler<PointerEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Scrollable region that owns viewport measurement, user scroll intent
/// detection, and imperative scroll command execution.
#[component]
pub fn MessageScrollerViewport(props: MessageScrollerViewportProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let viewport_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-viewport-{}", stable_id));

    runtime.register_viewport(viewport_id.clone());

    let mut mounted_rev = use_signal(|| 0_u64);
    let scroll_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let resize_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    use_effect(use_reactive((&viewport_id, &mounted_rev()), {
        let scroll_guard_cell = Rc::clone(&scroll_guard_cell);
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move |(vid, _rev)| {
            runtime.handle_content_change();

            let rt_scroll = runtime;
            let next_scroll = start_element_scroll_monitor(&vid, move || {
                rt_scroll.handle_viewport_scroll();
            });
            let prev_scroll = std::mem::replace(&mut *scroll_guard_cell.borrow_mut(), next_scroll);
            prev_scroll.stop();

            let rt_resize = runtime;
            let next_resize = start_resize_monitor(
                &vid,
                ResizeObserverBox::BorderBox,
                move |_size| {
                    rt_resize.handle_resize();
                },
            );
            let prev_resize = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_resize);
            prev_resize.stop();
        }
    }));

    use_drop({
        let scroll_guard_cell = Rc::clone(&scroll_guard_cell);
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move || {
            std::mem::replace(&mut *scroll_guard_cell.borrow_mut(), WatcherGuard::noop()).stop();
            std::mem::replace(&mut *resize_guard_cell.borrow_mut(), WatcherGuard::noop()).stop();
        }
    });

    let attrs = runtime.state.read().viewport_attrs();
    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("aria-label", attrs.aria_label(), None, false));
    base.push(Attribute::new(
        "tabindex",
        attrs.tabindex().to_string(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-scrollable", attrs.data_scrollable());
    push_attr_opt(&mut base, "data-autoscrolling", attrs.data_autoscrolling());
    push_attr_opt(&mut base, "data-pending-scroll", attrs.data_pending_scroll());

    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            runtime.set_viewport_mounted(evt.data());
            mounted_rev += 1;
        })),
    );
    push_event_handler(
        &mut base,
        "onscroll",
        Some(EventHandler::new(move |_evt: ScrollEvent| {
            runtime.handle_viewport_scroll();
        })),
    );
    push_event_handler(
        &mut base,
        "onwheel",
        Some(EventHandler::new(move |_evt: WheelEvent| {
            runtime.handle_user_scroll_intent();
        })),
    );
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            runtime.handle_user_scroll_intent();
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if let Some(key_str) = keyboard_event_to_scroll_key(&evt.key()) {
                runtime.handle_viewport_keydown(key_str);
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onscroll", props.on_scroll);
    push_event_handler(&mut user, "onwheel", props.on_wheel);
    push_event_handler(&mut user, "onpointerdown", props.on_pointer_down);
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Live transcript log container (`role="log"`, `aria-relevant="additions"`)
/// that renders children followed by the internal tail spacer.
#[component]
pub fn MessageScrollerContent(props: MessageScrollerContentProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let content_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-content-{}", stable_id));

    runtime.register_content(content_id.clone());

    let resize_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    use_effect(use_reactive((&content_id,), {
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move |(cid,)| {
            let rt_resize = runtime;
            let next_guard = start_resize_monitor(
                &cid,
                ResizeObserverBox::BorderBox,
                move |_size| {
                    rt_resize.handle_resize();
                },
            );
            let prev = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_guard);
            prev.stop();
        }
    }));

    use_drop({
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move || {
            std::mem::replace(&mut *resize_guard_cell.borrow_mut(), WatcherGuard::noop()).stop();
        }
    });

    let attrs = runtime.state.read().content_attrs();
    let spacer_height = runtime.state.read().spacer_height();
    let spacer_hidden = spacer_height <= 0.0;
    let spacer_style = format!("height: {spacer_height}px; flex-shrink: 0; pointer-events: none;");

    let mut base = Vec::with_capacity(4);
    base.push(Attribute::new("id", content_id, None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new(
        "aria-relevant",
        attrs.aria_relevant(),
        None,
        false,
    ));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
            div {
                aria_hidden: "true",
                "data-message-scroller-spacer": "",
                hidden: spacer_hidden,
                style: "{spacer_style}",
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub message_id: Option<String>,
    #[props(default = false)]
    pub scroll_anchor: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Individual transcript item row that registers `message_id` and
/// `scroll_anchor` metadata with the scroller runtime.
#[component]
pub fn MessageScrollerItem(props: MessageScrollerItemProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let dom_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-item-{}", stable_id));

    runtime.register_item(dom_id.clone(), props.message_id.clone(), props.scroll_anchor);

    let dom_id_for_drop = dom_id.clone();
    use_drop(move || {
        runtime.unregister_item(&dom_id_for_drop);
    });

    let attrs = runtime
        .state
        .read()
        .item_attrs(props.message_id.clone(), props.scroll_anchor);

    let mut base = Vec::with_capacity(4);
    base.push(Attribute::new("id", dom_id, None, false));
    push_attr_opt(
        &mut base,
        "data-message-id",
        attrs.data_message_id().map(str::to_string),
    );
    base.push(Attribute::new(
        "data-scroll-anchor",
        attrs.data_scroll_anchor(),
        None,
        false,
    ));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = ButtonDirection::End)]
    pub direction: ButtonDirection,
    #[props(default = ScrollBehavior::Smooth)]
    pub behavior: ScrollBehavior,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Jump button targeting either the start or end edge of the transcript.
#[component]
pub fn MessageScrollerButton(props: MessageScrollerButtonProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let direction = props.direction;
    let behavior = props.behavior;

    let attrs = runtime.state.read().button_attrs(direction);

    let mut base = Vec::with_capacity(8);
    push_attr_opt(&mut base, "id", props.id.clone());
    base.push(Attribute::new("type", attrs.button_type(), None, false));
    base.push(Attribute::new(
        "data-active",
        attrs.data_active(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-direction",
        attrs.data_direction(),
        None,
        false,
    ));
    if let Some(tabindex) = attrs.tabindex() {
        base.push(Attribute::new("tabindex", tabindex.to_string(), None, false));
    }
    if attrs.is_inert() {
        base.push(Attribute::new("inert", true, None, false));
    }

    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |_evt: MouseEvent| {
            let options = ScrollOptions::new().with_behavior(behavior);
            match direction {
                ButtonDirection::Start => runtime.scroll_to_start(options),
                ButtonDirection::End => runtime.scroll_to_end(options),
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onclick", props.on_click);

    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {props.children}
        }
    }
}
