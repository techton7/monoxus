use std::borrow::Cow;

use dioxus::prelude::*;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use ui_sdk::resizable::{
    PanelConstraints, ResizableDirection, ResizableKeyIntent, ResizableOrientation,
};

use crate::foundation::{
    browser::pointer::{try_release_pointer_capture, try_set_pointer_capture},
    compose::{
        MergePropsConfig, collect_user_attrs, merge_props, merge_props_with_config, push_attr_opt,
        push_event_handler,
    },
    keyboard::is_ime_composing_key,
    shared::{ScopeHandle, use_stable_id},
};

use super::runtime::{use_resizable_group_context, use_resizable_group_runtime};

#[derive(Clone, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub orientation: ResizableOrientation,
    #[props(default)]
    pub direction: ResizableDirection,
    #[props(default)]
    pub layout: Option<Vec<f64>>,
    #[props(default)]
    pub default_layout: Option<Vec<f64>>,
    #[props(default)]
    pub on_layout_change: Option<EventHandler<Vec<f64>>>,
    #[props(default)]
    pub on_layout_commit: Option<EventHandler<Vec<f64>>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = 1.0)]
    pub step: f64,
    #[props(default = 10.0)]
    pub large_step: f64,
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

#[component]
pub fn ResizablePanelGroup(props: ResizablePanelGroupProps) -> Element {
    let ResizablePanelGroupProps {
        id,
        orientation,
        direction,
        layout,
        default_layout,
        on_layout_change,
        on_layout_commit,
        disabled,
        step,
        large_step,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let stable_id = use_stable_id(id.clone().map(Cow::Owned));
    let scope = ScopeHandle::root("resizable").child(stable_id.clone());
    let group_id = id.unwrap_or_else(|| scope.token());

    let ctx = use_resizable_group_runtime(
        scope,
        group_id.clone(),
        orientation,
        direction,
        disabled,
        step,
        large_step,
        layout,
        default_layout,
        on_layout_change,
        on_layout_commit,
    );
    use_context_provider(|| ctx);

    let group_attrs = ctx.group_attrs();
    let flex_dir = match orientation {
        ResizableOrientation::Horizontal => "row",
        ResizableOrientation::Vertical => "column",
    };
    let base_style = format!(
        "display: flex; flex-direction: {flex_dir}; width: 100%; height: 100%; overflow: hidden;"
    );

    let mut base = Vec::with_capacity(14);
    base.push(Attribute::new("id", group_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("dir", direction.as_str(), None, false));
    base.push(Attribute::new(
        "aria-orientation",
        group_attrs.aria_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        group_attrs.data_orientation(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-panel-group-direction",
        group_attrs.data_panel_group_direction(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-disabled", group_attrs.data_disabled());
    push_attr_opt(&mut base, "data-dragging", group_attrs.data_dragging());

    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let mounted = evt.data();
            spawn(async move {
                if let Ok(rect) = mounted.get_client_rect().await {
                    let size = match orientation {
                        ResizableOrientation::Horizontal => rect.size.width,
                        ResizableOrientation::Vertical => rect.size.height,
                    };
                    if size > 0.0 {
                        ctx.set_container_size_px(size);
                    }
                }
            });
        })),
    );
    push_event_handler(
        &mut base,
        "onpointermove",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !ctx.is_dragging() {
                return;
            }
            let coords = evt.data().client_coordinates();
            ctx.update_drag(coords.x, coords.y, None);
        })),
    );
    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !ctx.is_dragging() {
                return;
            }
            try_release_pointer_capture(Some(&evt), None, None);
            ctx.end_drag(None);
        })),
    );
    push_event_handler(
        &mut base,
        "onpointercancel",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !ctx.is_dragging() {
                return;
            }
            try_release_pointer_capture(Some(&evt), None, None);
            ctx.cancel_drag();
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &["onpointermove", "onpointerup", "onpointercancel"],
        },
    );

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
pub struct ResizablePanelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub order: Option<usize>,
    #[props(default)]
    pub default_size: Option<f64>,
    #[props(default = 0.0)]
    pub min_size: f64,
    #[props(default = 100.0)]
    pub max_size: f64,
    #[props(default = false)]
    pub collapsible: bool,
    #[props(default = 0.0)]
    pub collapsed_size: f64,
    #[props(default)]
    pub on_collapse: Option<EventHandler<()>>,
    #[props(default)]
    pub on_expand: Option<EventHandler<()>>,
    #[props(default)]
    pub on_resize: Option<EventHandler<f64>>,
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

#[component]
pub fn ResizablePanel(props: ResizablePanelProps) -> Element {
    let ResizablePanelProps {
        id,
        order,
        default_size,
        min_size,
        max_size,
        collapsible,
        collapsed_size,
        on_collapse,
        on_expand,
        on_resize,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_resizable_group_context();
    let mount_seq = use_hook(|| ctx.allocate_mount_seq());
    let stable_id = use_stable_id(id.clone().map(Cow::Owned));
    let panel_id = id.unwrap_or_else(|| format!("{stable_id}-panel"));

    let mut constraints = PanelConstraints::new()
        .with_min(min_size)
        .with_max(max_size)
        .with_collapsible(collapsible)
        .with_collapsed(collapsed_size);
    if let Some(initial) = default_size {
        constraints = constraints.with_initial(initial);
    }

    ctx.register_panel(
        panel_id.clone(),
        order,
        mount_seq,
        constraints,
        on_collapse,
        on_expand,
        on_resize,
    );

    let panel_id_for_drop = panel_id.clone();
    use_drop(move || {
        ctx.unregister_panel(&panel_id_for_drop);
    });

    let panel_attrs = ctx.panel_attrs(&panel_id);
    let size = panel_attrs
        .as_ref()
        .map(|a| a.data_panel_size())
        .or(default_size)
        .unwrap_or(0.0);
    let orientation_str = panel_attrs
        .as_ref()
        .map(|a| a.data_orientation())
        .unwrap_or_else(|| ctx.orientation().as_str());
    let collapsed = panel_attrs.as_ref().and_then(|a| a.data_collapsed());
    let inert = panel_attrs.as_ref().is_some_and(|a| a.inert());

    let base_style = format!("flex: 0 0 {size}%; min-width: 0; min-height: 0;");

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", panel_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new(
        "data-orientation",
        orientation_str,
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-panel-size",
        format!("{size:.2}"),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-collapsed", collapsed);
    if inert {
        base.push(Attribute::new("inert", true, None, false));
    }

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
pub struct ResizableHandleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_dragging: Option<EventHandler<bool>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn ResizableHandle(props: ResizableHandleProps) -> Element {
    let ResizableHandleProps {
        id,
        disabled,
        on_dragging,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_resizable_group_context();
    let mount_seq = use_hook(|| ctx.allocate_mount_seq());
    let stable_id = use_stable_id(id.clone().map(Cow::Owned));
    let handle_id = id.unwrap_or_else(|| format!("{stable_id}-handle"));

    ctx.register_handle(handle_id.clone(), mount_seq, disabled, on_dragging);

    let handle_id_for_drop = handle_id.clone();
    use_drop(move || {
        ctx.unregister_handle(&handle_id_for_drop);
    });

    let handle_attrs = ctx.handle_attrs(&handle_id);
    let orientation = ctx.orientation();
    let effective_disabled = disabled || ctx.is_disabled();

    let mut base = Vec::with_capacity(20);
    base.push(Attribute::new("id", handle_id.clone(), None, false));
    base.push(Attribute::new(
        "role",
        handle_attrs.as_ref().map(|a| a.role()).unwrap_or("separator"),
        None,
        false,
    ));
    let tabindex = handle_attrs
        .as_ref()
        .map(|a| a.tabindex())
        .unwrap_or_else(|| (!effective_disabled).then_some(0));
    if let Some(ti) = tabindex {
        base.push(Attribute::new("tabindex", ti.to_string(), None, false));
    }
    base.push(Attribute::new(
        "aria-orientation",
        handle_attrs
            .as_ref()
            .map(|a| a.aria_orientation())
            .unwrap_or_else(|| orientation.separator_aria_orientation()),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-orientation",
        handle_attrs
            .as_ref()
            .map(|a| a.data_orientation())
            .unwrap_or_else(|| orientation.as_str()),
        None,
        false,
    ));
    if let Some(ref attrs) = handle_attrs {
        base.push(Attribute::new(
            "aria-valuenow",
            attrs.aria_valuenow().to_string(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-valuemin",
            attrs.aria_valuemin().to_string(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-valuemax",
            attrs.aria_valuemax().to_string(),
            None,
            false,
        ));
        base.push(Attribute::new(
            "aria-controls",
            attrs.aria_controls().to_string(),
            None,
            false,
        ));
        push_attr_opt(&mut base, "aria-disabled", attrs.aria_disabled());
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled());
        base.push(Attribute::new(
            "data-resize-handle-state",
            attrs.data_resize_handle_state(),
            None,
            false,
        ));
        push_attr_opt(&mut base, "data-dragging", attrs.data_dragging());
        push_attr_opt(&mut base, "data-hovering", attrs.data_hovering());
    } else {
        if effective_disabled {
            base.push(Attribute::new("aria-disabled", "true", None, false));
            base.push(Attribute::new("data-disabled", "", None, false));
        }
        base.push(Attribute::new(
            "data-resize-handle-state",
            "inactive",
            None,
            false,
        ));
    }

    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "onpointerdown",
            Some(EventHandler::new(move |evt: PointerEvent| {
                if effective_disabled {
                    return;
                }
                if evt
                    .trigger_button()
                    .is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary)
                {
                    return;
                }
                evt.prevent_default();
                let coords = evt.data().client_coordinates();
                let pid = try_set_pointer_capture(&evt.data(), None);
                let _ = ctx.start_drag(&hid, coords.x, coords.y, pid);
            })),
        );
    }
    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "onpointerenter",
            Some(EventHandler::new(move |_evt: PointerEvent| {
                ctx.set_hovering_handle(&hid, true);
            })),
        );
    }
    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "onpointerleave",
            Some(EventHandler::new(move |_evt: PointerEvent| {
                ctx.set_hovering_handle(&hid, false);
            })),
        );
    }
    {
        let hid = handle_id.clone();
        push_event_handler(
            &mut base,
            "ondoubleclick",
            Some(EventHandler::new(move |evt: MouseEvent| {
                if effective_disabled {
                    return;
                }
                if ctx.toggle_handle(&hid) {
                    evt.prevent_default();
                }
            })),
        );
    }
    {
        let hid = handle_id;
        push_event_handler(
            &mut base,
            "onkeydown",
            Some(EventHandler::new(move |evt: KeyboardEvent| {
                if is_ime_composing_key(&evt) {
                    return;
                }
                let intent = match evt.key() {
                    Key::Named(NamedKey::ArrowLeft) => Some(ResizableKeyIntent::ArrowLeft),
                    Key::Named(NamedKey::ArrowRight) => Some(ResizableKeyIntent::ArrowRight),
                    Key::Named(NamedKey::ArrowUp) => Some(ResizableKeyIntent::ArrowUp),
                    Key::Named(NamedKey::ArrowDown) => Some(ResizableKeyIntent::ArrowDown),
                    Key::Named(NamedKey::Home) => Some(ResizableKeyIntent::Home),
                    Key::Named(NamedKey::End) => Some(ResizableKeyIntent::End),
                    Key::Named(NamedKey::Enter) => Some(ResizableKeyIntent::Enter),
                    Key::Named(NamedKey::Escape) => Some(ResizableKeyIntent::Escape),
                    _ => None,
                };
                if let Some(intent) = intent {
                    let shift = evt.modifiers().contains(Modifiers::SHIFT);
                    if ctx.handle_keydown(&hid, intent, shift) {
                        evt.prevent_default();
                    }
                }
            })),
        );
    }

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
