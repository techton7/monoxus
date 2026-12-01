use std::borrow::Cow;

use dioxus::core::{AttributeValue, Event, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ui_sdk::carousel::{
    CarouselChangeReason, CarouselKeyIntent, CarouselOptions, CarouselOrientation,
};

use crate::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    keyboard::{NavKey, is_ime_composing_key, translate_nav_key},
    shared::{Direction, ScopeHandle, use_direction_context, use_stable_id},
};

use super::runtime::{CarouselApi, use_carousel, use_carousel_runtime};

#[derive(Clone, Copy)]
struct CarouselViewportPresent;

fn nav_key_to_dom_str(key: NavKey) -> Option<&'static str> {
    match key {
        NavKey::ArrowLeft => Some("ArrowLeft"),
        NavKey::ArrowRight => Some("ArrowRight"),
        NavKey::ArrowUp => Some("ArrowUp"),
        NavKey::ArrowDown => Some("ArrowDown"),
        NavKey::Home => Some("Home"),
        NavKey::End => Some("End"),
        _ => None,
    }
}

fn build_viewport_base_attrs(api: CarouselApi, custom_id: Option<String>) -> Vec<Attribute> {
    let viewport_attrs = api.viewport_attrs();
    let viewport_id = custom_id.unwrap_or(viewport_attrs.id);

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new(
        "data-orientation",
        viewport_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-dragging", viewport_attrs.data_dragging);
    push_attr_opt(&mut base, "data-disabled", viewport_attrs.data_disabled);
    base.push(Attribute::new("style", "overflow: hidden;", None, false));
    base.push(Attribute::new(
        "onpointerdown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() || !api.options().drag {
                    return;
                }
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                if !ptr_evt.default_action_enabled() {
                    return;
                }
                if ptr_evt.pointer_type() == "mouse"
                    && ptr_evt
                        .trigger_button()
                        .is_some_and(|b| b != MouseButton::Primary)
                {
                    return;
                }
                let coords = ptr_evt.client_coordinates();
                api.begin_pointer_drag(coords.x, coords.y);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointerup",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                let ptr_evt: PointerEvent = evt.map(|d| PointerData::from(d));
                let coords = ptr_evt.client_coordinates();
                let _ = api.end_pointer_drag(coords.x, coords.y);
            })
            .erase(),
        ),
        None,
        false,
    ));
    base.push(Attribute::new(
        "onpointercancel",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |_: Event<PlatformEventData>| {
                api.cancel_pointer_drag();
            })
            .erase(),
        ),
        None,
        false,
    ));
    base
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub opts: Option<CarouselOptions>,
    #[props(default)]
    pub orientation: Option<CarouselOrientation>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub loop_slides: Option<bool>,
    #[props(default)]
    pub disabled: Option<bool>,
    #[props(default)]
    pub slide_count: Option<usize>,
    #[props(default)]
    pub set_api: Option<EventHandler<CarouselApi>>,
    #[props(default)]
    pub on_select: Option<EventHandler<usize>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselRoot(props: CarouselRootProps) -> Element {
    let CarouselRootProps {
        id,
        class,
        style,
        opts,
        orientation,
        dir,
        loop_slides,
        disabled,
        slide_count,
        set_api,
        on_select,
        on_key_down,
        child,
        attributes,
        children,
    } = props;

    let mut resolved_opts = opts.unwrap_or_default();
    if let Some(o) = orientation {
        resolved_opts.orientation = o;
    }
    let dir_override = dir.or_else(|| {
        opts.and_then(|o| (o.direction == Direction::Rtl).then_some(Direction::Rtl))
    });
    resolved_opts.direction = use_direction_context(dir_override);
    if let Some(loop_val) = loop_slides {
        resolved_opts.loop_slides = loop_val;
    }
    if let Some(disabled_val) = disabled {
        resolved_opts.disabled = disabled_val;
    }

    let scope_id = use_stable_id(id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("carousel").child(scope_id);

    let api = use_carousel_runtime(scope, resolved_opts, slide_count, on_select);
    use_context_provider(|| api);

    let mut api_emitted = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if !*api_emitted.peek() {
            api_emitted.set(true);
            if let Some(handler) = set_api {
                handler.call(api);
            }
        }
    });

    let root_attrs = api.root_attrs();
    let root_id = id.unwrap_or(root_attrs.id);

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", root_id, None, false));
    push_attr_opt(&mut base, "role", root_attrs.role);
    push_attr_opt(
        &mut base,
        "aria-roledescription",
        root_attrs.aria_roledescription,
    );
    base.push(Attribute::new("dir", root_attrs.dir, None, false));
    base.push(Attribute::new(
        "data-orientation",
        root_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-playing", root_attrs.data_playing);
    push_attr_opt(&mut base, "data-paused", root_attrs.data_paused);
    push_attr_opt(&mut base, "data-disabled", root_attrs.data_disabled);
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() || is_ime_composing_key(&kb_evt) {
                    return;
                }
                let Some(key_str) =
                    translate_nav_key(&kb_evt.key()).and_then(nav_key_to_dom_str)
                else {
                    return;
                };
                if let Some(intent) =
                    CarouselKeyIntent::from_key(key_str, api.orientation(), api.direction())
                {
                    kb_evt.prevent_default();
                    let _ = api.handle_key_intent(intent);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", on_key_down);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselViewportProps {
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
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselViewport(props: CarouselViewportProps) -> Element {
    let CarouselViewportProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    use_context_provider(|| CarouselViewportPresent);

    let base = build_viewport_base_attrs(api, id);
    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub viewport_class: Option<String>,
    #[props(default, into)]
    pub viewport_style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselContent(props: CarouselContentProps) -> Element {
    let CarouselContentProps {
        id,
        class,
        style,
        viewport_class,
        viewport_style,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let has_outer_viewport = try_consume_context::<CarouselViewportPresent>().is_some();

    let content_attrs = api.content_attrs();
    let content_id = id.unwrap_or(content_attrs.id);
    let (x, y) = api.track_translate_percent();
    let flex_dir = match api.orientation() {
        CarouselOrientation::Horizontal => "row",
        CarouselOrientation::Vertical => "column",
    };
    let transition = if api.is_jump_transition() {
        "none"
    } else {
        "transform 300ms ease"
    };
    let track_style = format!(
        "display: flex; flex-direction: {flex_dir}; transform: translate3d({x}%, {y}%, 0); transition: {transition};"
    );

    let mut track_base = Vec::with_capacity(5);
    track_base.push(Attribute::new("id", content_id, None, false));
    push_attr_opt(&mut track_base, "aria-live", content_attrs.aria_live);
    push_attr_opt(&mut track_base, "aria-atomic", content_attrs.aria_atomic);
    track_base.push(Attribute::new(
        "data-orientation",
        content_attrs.data_orientation,
        None,
        false,
    ));
    track_base.push(Attribute::new("style", track_style, None, false));

    let user = collect_user_attrs(class, style, attributes);
    let track_merged = merge_props(track_base, user);

    let track_el = if let Some(child) = child {
        child.call(track_merged)
    } else {
        rsx! {
            div {
                ..track_merged,
                {children}
            }
        }
    };

    if has_outer_viewport {
        return track_el;
    }

    let vp_base = build_viewport_base_attrs(api, None);
    let vp_user = collect_user_attrs(viewport_class, viewport_style, Vec::new());
    let vp_merged = merge_props(vp_base, vp_user);

    rsx! {
        div {
            ..vp_merged,
            {track_el}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    #[props(default)]
    pub index: Option<usize>,
    #[props(default)]
    pub in_view: Option<bool>,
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
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselItem(props: CarouselItemProps) -> Element {
    let CarouselItemProps {
        index,
        in_view,
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let slide_token = use_hook(|| api.register_slide());
    use_drop(move || {
        api.unregister_slide(slide_token);
    });

    let slide_index = index.unwrap_or_else(|| api.slide_index_for_token(slide_token).unwrap_or(0));
    let effective_in_view = in_view.unwrap_or_else(|| api.is_slide_active(slide_index));
    let item_attrs = api.item_attrs(slide_index, effective_in_view);
    let item_id = id.unwrap_or(item_attrs.id);

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", item_id, None, false));
    push_attr_opt(&mut base, "role", item_attrs.role);
    push_attr_opt(
        &mut base,
        "aria-roledescription",
        item_attrs.aria_roledescription,
    );
    base.push(Attribute::new("aria-label", item_attrs.aria_label, None, false));
    push_attr_opt(&mut base, "aria-hidden", item_attrs.aria_hidden);
    if item_attrs.inert {
        base.push(Attribute::new("inert", true, None, false));
    }
    base.push(Attribute::new(
        "data-orientation",
        item_attrs.data_orientation,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-active", item_attrs.data_active);
    push_attr_opt(&mut base, "data-in-view", item_attrs.data_in_view);

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselPreviousProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselPrevious(props: CarouselPreviousProps) -> Element {
    let CarouselPreviousProps {
        id,
        class,
        style,
        disabled,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let step_attrs = api.previous_attrs();
    let step_id = id.unwrap_or(step_attrs.id);
    let effective_disabled = step_attrs.disabled || disabled;

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", step_id, None, false));
    base.push(Attribute::new("type", step_attrs.button_type, None, false));
    base.push(Attribute::new(
        "aria-controls",
        step_attrs.aria_controls,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-label",
        step_attrs.aria_label,
        None,
        false,
    ));
    if effective_disabled {
        base.push(Attribute::new("disabled", true, None, false));
        base.push(Attribute::new("aria-disabled", "true", None, false));
        base.push(Attribute::new("data-disabled", "", None, false));
    }
    if step_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if disabled || !api.can_scroll_prev() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                api.scroll_prev();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselNextProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselNext(props: CarouselNextProps) -> Element {
    let CarouselNextProps {
        id,
        class,
        style,
        disabled,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let step_attrs = api.next_attrs();
    let step_id = id.unwrap_or(step_attrs.id);
    let effective_disabled = step_attrs.disabled || disabled;

    let mut base = Vec::with_capacity(9);
    base.push(Attribute::new("id", step_id, None, false));
    base.push(Attribute::new("type", step_attrs.button_type, None, false));
    base.push(Attribute::new(
        "aria-controls",
        step_attrs.aria_controls,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-label",
        step_attrs.aria_label,
        None,
        false,
    ));
    if effective_disabled {
        base.push(Attribute::new("disabled", true, None, false));
        base.push(Attribute::new("aria-disabled", "true", None, false));
        base.push(Attribute::new("data-disabled", "", None, false));
    }
    if step_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if disabled || !api.can_scroll_next() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                api.scroll_next();
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselIndicatorGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn CarouselIndicatorGroup(props: CarouselIndicatorGroupProps) -> Element {
    let CarouselIndicatorGroupProps {
        id,
        class,
        style,
        on_key_down,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let group_attrs = api.indicator_group_attrs();
    let group_id = id.unwrap_or(group_attrs.id);

    let mut base = Vec::with_capacity(6);
    base.push(Attribute::new("id", group_id, None, false));
    base.push(Attribute::new("role", group_attrs.role, None, false));
    base.push(Attribute::new(
        "aria-label",
        group_attrs.aria_label,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        group_attrs.data_orientation,
        None,
        false,
    ));
    if group_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onkeydown",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let kb_evt: KeyboardEvent = evt.map(|d| KeyboardData::from(d));
                if !kb_evt.default_action_enabled() || is_ime_composing_key(&kb_evt) {
                    return;
                }
                let Some(key_str) =
                    translate_nav_key(&kb_evt.key()).and_then(nav_key_to_dom_str)
                else {
                    return;
                };
                if let Some(intent) =
                    CarouselKeyIntent::from_indicator_key(key_str, api.direction())
                {
                    kb_evt.prevent_default();
                    kb_evt.stop_propagation();
                    let _ = api.handle_key_intent(intent);
                }
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<KeyboardData>(&mut user, "onkeydown", on_key_down);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CarouselIndicatorProps {
    pub index: usize,
    #[props(default = false)]
    pub jump: bool,
    #[props(default, into)]
    pub id: Option<String>,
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

#[component]
pub fn CarouselIndicator(props: CarouselIndicatorProps) -> Element {
    let CarouselIndicatorProps {
        index,
        jump,
        id,
        class,
        style,
        on_click,
        child,
        attributes,
        children,
    } = props;

    let api = use_carousel();
    let indicator_attrs = api.indicator_attrs(index);
    let indicator_id = id.unwrap_or(indicator_attrs.id);

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", indicator_id, None, false));
    base.push(Attribute::new("role", indicator_attrs.role, None, false));
    base.push(Attribute::new(
        "type",
        indicator_attrs.button_type,
        None,
        false,
    ));
    base.push(Attribute::new(
        "tabindex",
        indicator_attrs.tabindex.to_string(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-selected",
        indicator_attrs.aria_selected,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-controls",
        indicator_attrs.aria_controls,
        None,
        false,
    ));
    base.push(Attribute::new(
        "aria-label",
        indicator_attrs.aria_label,
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-selected", indicator_attrs.data_selected);
    if indicator_attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new(
        "onclick",
        AttributeValue::Listener(
            ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
                if api.is_disabled() {
                    return;
                }
                let mouse_evt: MouseEvent = evt.map(|d| MouseData::from(d));
                if !mouse_evt.default_action_enabled() {
                    return;
                }
                let _ = api.scroll_to_with_reason(index, jump, CarouselChangeReason::ItemPress);
            })
            .erase(),
        ),
        None,
        false,
    ));

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler::<MouseData>(&mut user, "onclick", on_click);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {children}
        }
    }
}
