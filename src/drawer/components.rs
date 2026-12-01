use std::{
    borrow::Cow,
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
};

use dioxus::prelude::*;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use ui_sdk::{
    drawer::{
        DrawerDef, DrawerDirection, DrawerDragPhysics, DrawerHandleAction, DrawerHandleKeyIntent,
        DrawerMode, DrawerOpenChangeReason, DrawerReleaseDecision, DrawerSnapPoint,
        DrawerSnapPointChangeReason, DrawerState,
    },
    kernel::{ChangeContext, ChangeEvent, ChangeReason, ChangeSource},
};

use crate::{
    compat::drawer::push_vaul_drawer_direction_attr,
    foundation::{
        browser::pointer::{try_release_pointer_capture, try_set_pointer_capture},
        compose::{
            MergePropsConfig, collect_user_attrs, merge_props, merge_props_with_config,
            push_attr_opt, push_bool_data_attr, push_event_handler,
        },
        config::use_portal_host_context,
        keyboard::{is_activation_key, is_ime_composing_key},
        overlay::{
            DismissEvent, OverlayBranchContext, OverlayPortalSpec, PortalHost,
            render_overlay_portal, use_register_parent_overlay_branches,
        },
        shared::{ScopeHandle, use_stable_id},
        state::{
            ControllableConfig, ControllableSignal, DataState, sync_signal,
            use_controllable_signal_config,
        },
    },
};

use super::runtime::{DrawerRuntime, use_drawer_runtime};

static NEXT_DRAWER_NESTING_ID: AtomicU64 = AtomicU64::new(1);

/// Context tracking nested open drawer counts across `DrawerRoot` / `DrawerNestedRoot` hierarchies.
#[derive(Clone, Copy)]
pub struct DrawerNestingContext {
    pub drawer_id: u64,
    pub child_counts: Signal<HashMap<u64, usize>>,
}

fn use_drawer_nesting(is_open: bool, force_nested: bool) -> (bool, usize) {
    let parent_nesting = use_hook(|| try_consume_context::<DrawerNestingContext>());
    let own_drawer_id = use_hook(|| NEXT_DRAWER_NESTING_ID.fetch_add(1, Ordering::Relaxed));
    let own_child_counts = use_signal(HashMap::<u64, usize>::new);
    use_context_provider(|| DrawerNestingContext {
        drawer_id: own_drawer_id,
        child_counts: own_child_counts,
    });

    let is_nested = force_nested || parent_nesting.is_some();
    let own_nested_open_count: usize = own_child_counts.read().values().copied().sum();
    let mut reported_open = use_hook(|| CopyValue::new(false));

    if let Some(mut parent) = parent_nesting {
        if is_open {
            let report_count = 1usize.saturating_add(own_nested_open_count);
            let needs_update = parent
                .child_counts
                .try_peek()
                .is_ok_and(|map| map.get(&own_drawer_id).copied() != Some(report_count));
            if needs_update && let Ok(mut map) = parent.child_counts.try_write() {
                map.insert(own_drawer_id, report_count);
            }
            if reported_open.try_read().is_ok_and(|flag| !*flag) {
                reported_open.set(true);
            }
        } else if reported_open.try_read().is_ok_and(|flag| *flag) {
            let has_entry = parent
                .child_counts
                .try_peek()
                .is_ok_and(|map| map.contains_key(&own_drawer_id));
            if has_entry && let Ok(mut map) = parent.child_counts.try_write() {
                map.remove(&own_drawer_id);
            }
            reported_open.set(false);
        }
    }

    use_drop(move || {
        let was_reported = reported_open
            .try_write()
            .map(|mut flag| {
                let prev = *flag;
                *flag = false;
                prev
            })
            .unwrap_or(false);
        if was_reported
            && let Some(mut parent) = parent_nesting
            && let Ok(mut map) = parent.child_counts.try_write()
        {
            map.remove(&own_drawer_id);
        }
    });

    (is_nested, own_nested_open_count)
}

/// Shared context exposed by [`DrawerRoot`] and [`DrawerNestedRoot`].
#[derive(Clone, Copy)]
pub struct DrawerContext {
    pub runtime: Signal<DrawerRuntime>,
    pub open: Signal<bool>,
    pub open_ctl: ControllableSignal<bool>,
    pub direction: Signal<DrawerDirection>,
    pub active_snap_point: Signal<Option<DrawerSnapPoint>>,
    pub snap_ctl: ControllableSignal<Option<DrawerSnapPoint>>,
    pub dismissible: Signal<bool>,
    pub modal: Signal<bool>,
    pub should_scale_background: Signal<bool>,
    pub trigger_id: Signal<Option<String>>,
    pub title_id: Signal<Option<String>>,
    pub description_id: Signal<Option<String>>,
}

impl DrawerContext {
    pub fn direction(&self) -> DrawerDirection {
        *self.direction.read()
    }

    pub fn is_open(&self) -> bool {
        *self.open.read()
    }

    pub fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        *self.active_snap_point.read()
    }

    pub fn is_dismissible(&self) -> bool {
        *self.dismissible.read()
    }

    pub fn is_modal(&self) -> bool {
        *self.modal.read()
    }

    pub fn should_scale_background(&self) -> bool {
        *self.should_scale_background.read()
    }

    pub fn is_dragging(&self) -> bool {
        self.runtime.read().is_dragging_reactive()
    }

    pub fn drag_offset_px(&self) -> f64 {
        self.runtime.read().drag_offset_px_reactive()
    }
}

/// Returns the enclosing [`DrawerContext`], panicking if called outside a [`DrawerRoot`].
pub fn use_drawer_context() -> DrawerContext {
    use_context::<DrawerContext>()
}

/// Returns the enclosing [`DrawerContext`] if rendered inside a [`DrawerRoot`].
pub fn try_use_drawer_context() -> Option<DrawerContext> {
    try_consume_context::<DrawerContext>()
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub direction: DrawerDirection,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default = true)]
    pub modal: bool,
    #[props(default = false)]
    pub should_scale_background: bool,
    #[props(default = false)]
    pub nested: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    pub children: Element,
}

#[component]
pub fn DrawerRoot(props: DrawerRootProps) -> Element {
    let DrawerRootProps {
        id,
        open,
        default_open,
        on_open_change,
        on_open_change_details,
        on_open_change_complete,
        direction,
        snap_points,
        active_snap_point,
        default_snap_point,
        on_snap_point_change,
        modal_above,
        dismissible,
        modal,
        should_scale_background,
        nested,
        physics,
        children,
    } = props;

    let open_ctl = use_controllable_signal_config(
        ControllableConfig::new(open, default_open)
            .with_explicit_default(default_open)
            .with_on_change(on_open_change)
            .with_on_change_details(on_open_change_details)
            .with_component("Drawer")
            .with_prop("open"),
    );
    let open_signal = open_ctl.signal();
    let is_open = open_signal();

    let initial_snap = if is_open {
        default_snap_point
            .or_else(|| snap_points.first().copied())
            .or(Some(DrawerSnapPoint::Content))
    } else {
        default_snap_point.or_else(|| snap_points.first().copied())
    };
    let snap_ctl = use_controllable_signal_config(
        ControllableConfig::new(active_snap_point.map(Some), initial_snap)
            .with_on_change(on_snap_point_change)
            .with_component("Drawer")
            .with_prop("active_snap_point"),
    );
    let snap_signal = snap_ctl.signal();
    let current_snap = snap_signal();

    let (is_nested, nested_open_count) = use_drawer_nesting(is_open, nested);

    let scope_id = use_stable_id(id.map(Cow::Owned));
    let scope = ScopeHandle::root("drawer").child(scope_id);

    let mut def = DrawerDef::new()
        .with_direction(direction)
        .with_mode(if modal {
            DrawerMode::Modal
        } else {
            DrawerMode::NonModal
        })
        .with_dismissible(dismissible)
        .with_nested(is_nested)
        .with_should_scale_background(should_scale_background)
        .with_snap_points(snap_points)
        .with_default_snap_point(default_snap_point)
        .with_modal_above(modal_above);
    if let Some(p) = physics {
        def = def.with_physics(p);
    }

    let mut state = DrawerState::new(scope, def, is_open);
    state.set_nested_open_count(nested_open_count);
    if is_open
        && let Some(point) = current_snap
    {
        let _ = state.set_snap_point(point, DrawerSnapPointChangeReason::Imperative);
    }

    let runtime = use_drawer_runtime(state);
    runtime.set_on_open_change_complete(on_open_change_complete);

    let mut runtime_sig = use_signal(|| runtime.clone());
    if runtime_sig.peek().drawer() != runtime.drawer() {
        runtime_sig.set(runtime);
    }

    let mut direction_sig = use_signal(|| direction);
    sync_signal(&mut direction_sig, direction);
    let mut dismissible_sig = use_signal(|| dismissible);
    sync_signal(&mut dismissible_sig, dismissible);
    let mut modal_sig = use_signal(|| modal);
    sync_signal(&mut modal_sig, modal);
    let mut scale_bg_sig = use_signal(|| should_scale_background);
    sync_signal(&mut scale_bg_sig, should_scale_background);

    let trigger_id = use_signal(|| None);
    let title_id = use_signal(|| None);
    let description_id = use_signal(|| None);

    use_context_provider(|| DrawerContext {
        runtime: runtime_sig,
        open: open_signal,
        open_ctl,
        direction: direction_sig,
        active_snap_point: snap_signal,
        snap_ctl,
        dismissible: dismissible_sig,
        modal: modal_sig,
        should_scale_background: scale_bg_sig,
        trigger_id,
        title_id,
        description_id,
    });

    rsx! {
        {children}
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerNestedRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub direction: DrawerDirection,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default = true)]
    pub modal: bool,
    #[props(default = false)]
    pub should_scale_background: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    pub children: Element,
}

#[component]
pub fn DrawerNestedRoot(props: DrawerNestedRootProps) -> Element {
    rsx! {
        DrawerRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            direction: props.direction,
            snap_points: props.snap_points,
            active_snap_point: props.active_snap_point,
            default_snap_point: props.default_snap_point,
            on_snap_point_change: props.on_snap_point_change,
            modal_above: props.modal_above,
            dismissible: props.dismissible,
            modal: props.modal,
            should_scale_background: props.should_scale_background,
            nested: true,
            physics: props.physics,
            {props.children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerTriggerProps {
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
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DrawerTrigger(props: DrawerTriggerProps) -> Element {
    let DrawerTriggerProps {
        id,
        class,
        style,
        disabled,
        on_click,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;

    let mut ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    let trigger = runtime.trigger().with_disabled(disabled);
    let trig_id = id.unwrap_or_else(|| trigger.id().to_string());

    runtime.register_trigger_id(&trig_id);
    if ctx.trigger_id.peek().as_deref() != Some(trig_id.as_str()) {
        ctx.trigger_id.set(Some(trig_id.clone()));
    }

    let aria_expanded = if trigger.aria_expanded() {
        "true"
    } else {
        "false"
    };
    let data_state = trigger.data_state().as_str();
    let controls = trigger.aria_controls().map(str::to_owned);
    let direction_str = runtime.direction().as_str();

    let runtime_for_mount = runtime.clone();
    let runtime_for_click = runtime;
    let open_ctl = ctx.open_ctl;

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", trig_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_bool_data_attr(&mut base, "data-disabled", disabled);
    base.push(Attribute::new("aria-haspopup", "dialog", None, false));
    base.push(Attribute::new("aria-expanded", aria_expanded, None, false));
    push_attr_opt(&mut base, "aria-controls", controls);
    base.push(Attribute::new("data-state", data_state, None, false));
    base.push(Attribute::new(
        "data-drawer-direction",
        direction_str,
        None,
        false,
    ));
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            runtime_for_mount.capture_trigger(evt.data());
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if disabled {
                evt.prevent_default();
                return;
            }
            if evt.default_action_enabled() {
                runtime_for_click.clear_pointer_dismiss();
                open_ctl.set_with_context(
                    true,
                    ChangeContext::new(ChangeReason::Open, ChangeSource::Mouse),
                );
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);
    if !disabled {
        push_event_handler(&mut user, "onclick", on_click);
    }
    push_event_handler(&mut user, "onkeydown", on_key_down);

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
pub struct DrawerPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    pub children: Element,
}

#[component]
pub fn DrawerPortal(props: DrawerPortalProps) -> Element {
    let DrawerPortalProps {
        host,
        disabled,
        force_mount,
        children,
    } = props;
    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read();
    let should_render = force_mount || runtime.should_render_portal();
    let resolved_host = use_portal_host_context(host, runtime.portal().host().clone());
    let pid = runtime.relationships().scope().qualify("portal");

    render_overlay_portal(OverlayPortalSpec {
        portal_id: pid,
        host: resolved_host,
        should_render,
        force_mount,
        disabled,
        emit_status_attrs: false,
        children,
    })
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerOverlayProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_render: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn DrawerOverlay(props: DrawerOverlayProps) -> Element {
    let DrawerOverlayProps {
        id,
        class,
        style,
        force_mount,
        keep_mounted,
        force_render,
        child,
        attributes,
        children,
    } = props;
    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    runtime.set_overlay_keep_mounted(keep_mounted);

    let is_nested = runtime.is_nested_reactive();
    let should_render =
        (force_render || !is_nested) && (force_mount || runtime.should_render_overlay());
    if !should_render {
        return rsx! {};
    }

    let overlay = runtime.overlay();
    let overlay_id = id.unwrap_or_else(|| overlay.id().to_string());
    runtime.register_overlay_id(&overlay_id);

    let is_open = (ctx.open)();
    let open = ctx.open;
    let open_ctl = ctx.open_ctl;
    let data_state = overlay.data_state().as_str();
    let is_closed_state = *overlay.data_state() == DataState::Closed;

    let runtime_for_ptr = runtime.clone();
    let runtime_for_click = runtime.clone();

    let base_pointer_style: Option<&'static str> = if !is_open || is_closed_state {
        Some("pointer-events: none;")
    } else if runtime.should_force_pointer_events_auto()
        && !style
            .as_deref()
            .is_some_and(|s| s.contains("pointer-events:"))
    {
        Some("pointer-events: auto;")
    } else {
        None
    };

    let mut base = Vec::with_capacity(16);
    base.push(Attribute::new("id", overlay_id, None, false));
    push_attr_opt(&mut base, "style", base_pointer_style);
    base.push(Attribute::new("role", overlay.role(), None, false));
    base.push(Attribute::new("data-state", data_state, None, false));
    base.push(Attribute::new(
        "data-drawer-direction",
        overlay.data_drawer_direction(),
        None,
        false,
    ));
    base.push(Attribute::new("data-side", overlay.data_side(), None, false));
    push_attr_opt(&mut base, "data-dragging", overlay.data_dragging());
    push_attr_opt(&mut base, "data-nested", overlay.data_nested());
    push_attr_opt(&mut base, "data-nested-open", overlay.data_nested_open());
    push_attr_opt(&mut base, "data-interactive", overlay.data_interactive());
    base.push(Attribute::new("data-overlay", "true", None, false));
    base.push(Attribute::new("aria-hidden", "true", None, false));
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.overlay_data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        runtime.overlay_data_ending_style(),
    );
    if !force_mount && runtime.is_overlay_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            if runtime_for_ptr.is_topmost_drawer() && runtime_for_ptr.is_dismissible() {
                runtime_for_ptr.mark_pointer_dismiss();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if !evt.default_action_enabled() || !*open.peek() {
                return;
            }
            if runtime_for_click.is_topmost_drawer()
                && runtime_for_click.can_dismiss_with(DrawerOpenChangeReason::OutsidePress)
            {
                runtime_for_click.mark_pointer_dismiss();
                let outcome = open_ctl.set_with_context(
                    false,
                    ChangeContext::new(ChangeReason::OutsidePress, ChangeSource::Mouse),
                );
                if outcome.is_canceled() {
                    runtime_for_click.clear_pointer_dismiss();
                }
            }
        })),
    );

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
pub struct DrawerContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn DrawerContent(props: DrawerContentProps) -> Element {
    let DrawerContentProps {
        id,
        class,
        style,
        aria_labelledby,
        aria_describedby,
        force_mount,
        keep_mounted,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    runtime.set_content_keep_mounted(keep_mounted);

    let should_render = force_mount || runtime.should_render_content();
    let content = runtime.content();
    let content_id = id.unwrap_or_else(|| content.id().to_string());
    let overlay_id = runtime.overlay_element_id_reactive();
    let portal_id = runtime.relationships().scope().qualify("portal");

    let latest_cid = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(content_id.clone())));
    {
        let mut prev = latest_cid.borrow_mut();
        if *prev != content_id {
            runtime.unregister_content_id(&prev);
            *prev = content_id.clone();
        }
    }

    if should_render {
        runtime.register_content_id(&content_id);
    } else {
        runtime.unregister_content_id(&content_id);
    }

    let is_open = (ctx.open)();
    let parent_branch = try_consume_context::<OverlayBranchContext>();
    use_register_parent_overlay_branches(
        parent_branch.clone(),
        is_open,
        vec![content_id.clone(), overlay_id, portal_id],
    );

    let dismiss_details_handler = use_hook(move || {
        let open_for_dismiss = ctx.open;
        let open_ctl_for_dismiss = ctx.open_ctl;
        let runtime_sig = ctx.runtime;
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                let is_currently_open = open_for_dismiss.try_peek().map(|o| *o).unwrap_or(false);
                if !is_currently_open {
                    return;
                }
                let rt_close = runtime_sig.peek().clone();
                let reason = match evt {
                    DismissEvent::Escape => DrawerOpenChangeReason::EscapeKey,
                    _ => DrawerOpenChangeReason::OutsidePress,
                };
                if !rt_close.can_dismiss_with(reason) {
                    return;
                }
                let was_pointer = matches!(evt, DismissEvent::PointerDownOutside);
                if was_pointer {
                    rt_close.mark_pointer_dismiss();
                } else {
                    rt_close.clear_pointer_dismiss();
                }
                let outcome = open_ctl_for_dismiss.set_with_event(false, &change_evt);
                if outcome.is_canceled() {
                    rt_close.clear_pointer_dismiss();
                }
            },
        )
    });
    runtime.set_dismiss_details_callback(Some(dismiss_details_handler));

    let cid_for_drop = latest_cid.clone();
    let runtime_for_drop = runtime.clone();
    use_drop(move || {
        let current_cid = cid_for_drop.borrow().clone();
        runtime_for_drop.set_dismiss_details_callback(None);
        runtime_for_drop.unregister_content_id(&current_cid);
        runtime_for_drop.set_content_keep_mounted(false);
    });

    let runtime_for_branch = runtime.clone();
    let parent_for_reg = parent_branch.clone();
    let parent_for_unreg = parent_branch;
    use_context_provider(|| {
        let rt_reg = runtime_for_branch.clone();
        let rt_unreg = runtime_for_branch.clone();
        OverlayBranchContext::new(
            move |branch: String| {
                rt_reg.register_branch(branch.clone());
                if let Some(ref pb) = parent_for_reg {
                    pb.register_branch(branch);
                }
            },
            move |branch: String| {
                rt_unreg.unregister_branch(&branch);
                if let Some(ref pb) = parent_for_unreg {
                    pb.unregister_branch(branch);
                }
            },
        )
    });

    if !should_render {
        return rsx! {};
    }

    let labelledby = aria_labelledby.or_else(|| ctx.title_id.read().clone());
    let describedby = aria_describedby.or_else(|| ctx.description_id.read().clone());
    let aria_modal = if content.aria_modal() {
        "true"
    } else {
        "false"
    };
    let data_state = content.data_state().as_str();
    let is_closed_state = *content.data_state() == DataState::Closed;

    let mut style_parts: Vec<String> = Vec::new();
    if !is_open || is_closed_state {
        style_parts.push(String::from("pointer-events: none;"));
    } else if runtime.should_force_pointer_events_auto()
        && !style
            .as_deref()
            .is_some_and(|s| s.contains("pointer-events:"))
    {
        style_parts.push(String::from("pointer-events: auto;"));
    }
    let nested_open_count = runtime.nested_open_count_reactive();
    style_parts.push(format!("--nested-drawers: {nested_open_count};"));
    if let Some(drag_transform) = runtime.drag_transform_style() {
        style_parts.push(drag_transform);
    }
    let base_style = style_parts.join(" ");

    let runtime_for_mount = runtime.clone();
    let runtime_for_key = runtime.clone();
    let runtime_for_down = runtime.clone();
    let runtime_for_move = runtime.clone();
    let runtime_for_up = runtime.clone();
    let runtime_for_cancel = runtime.clone();
    let open_ctl_for_up = ctx.open_ctl;
    let snap_ctl_for_up = ctx.snap_ctl;

    let mut base = Vec::with_capacity(24);
    base.push(Attribute::new("id", content_id, None, false));
    base.push(Attribute::new("style", base_style, None, false));
    base.push(Attribute::new("role", content.role(), None, false));
    base.push(Attribute::new("aria-modal", aria_modal, None, false));
    push_attr_opt(&mut base, "aria-labelledby", labelledby);
    push_attr_opt(&mut base, "aria-describedby", describedby);
    base.push(Attribute::new("data-state", data_state, None, false));
    base.push(Attribute::new(
        "data-drawer-direction",
        content.data_drawer_direction(),
        None,
        false,
    ));
    push_vaul_drawer_direction_attr(&mut base, runtime.direction());
    base.push(Attribute::new("data-side", content.data_side(), None, false));
    push_attr_opt(&mut base, "data-dragging", content.data_dragging());
    push_attr_opt(&mut base, "data-snap-point", content.data_snap_point());
    push_attr_opt(&mut base, "data-expanded", content.data_expanded());
    push_attr_opt(&mut base, "data-interactive", content.data_interactive());
    push_attr_opt(&mut base, "data-nested", content.data_nested());
    push_attr_opt(&mut base, "data-nested-open", content.data_nested_open());
    push_attr_opt(
        &mut base,
        "data-starting-style",
        runtime.content_data_starting_style(),
    );
    push_attr_opt(
        &mut base,
        "data-ending-style",
        runtime.content_data_ending_style(),
    );
    if !force_mount && runtime.is_content_hidden() {
        base.push(Attribute::new("hidden", true, None, false));
    }
    base.push(Attribute::new("tabindex", "-1", None, false));

    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            let mounted = evt.data();
            runtime_for_mount.capture_content(mounted.clone());
            let rt = runtime_for_mount.clone();
            spawn(async move {
                if let Ok(rect) = mounted.get_client_rect().await {
                    let extent = if rt.direction().is_vertical() {
                        rect.size.height
                    } else {
                        rect.size.width
                    };
                    if extent > 0.0 {
                        rt.set_measured_extent_px(extent);
                    }
                }
            });
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if is_ime_composing_key(&evt) {
                return;
            }
            if runtime_for_key.handle_tab_keydown(&evt) {
                return;
            }
            let _ = runtime_for_key.handle_escape_keydown(&evt);
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            evt.stop_propagation();
        })),
    );
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if evt
                .trigger_button()
                .is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary)
            {
                return;
            }
            let coords = evt.data().client_coordinates();
            let pid = try_set_pointer_capture(&evt.data(), None);
            let _ = runtime_for_down.begin_drag(coords.x, coords.y, pid);
        })),
    );
    push_event_handler(
        &mut base,
        "onpointermove",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !runtime_for_move.is_dragging() {
                return;
            }
            let coords = evt.data().client_coordinates();
            let _ = runtime_for_move.move_drag(coords.x, coords.y, None);
        })),
    );
    push_event_handler(
        &mut base,
        "onpointerup",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !runtime_for_up.is_dragging() {
                return;
            }
            try_release_pointer_capture(Some(&evt), None, None);
            if let Some(decision) = runtime_for_up.finish_drag(None) {
                match decision {
                    DrawerReleaseDecision::Dismiss => {
                        runtime_for_up.mark_pointer_dismiss();
                        let outcome = open_ctl_for_up.set_with_context(
                            false,
                            ChangeContext::new(ChangeReason::Swipe, ChangeSource::Mouse),
                        );
                        if outcome.is_canceled() {
                            runtime_for_up.clear_pointer_dismiss();
                        }
                    }
                    DrawerReleaseDecision::SnapTo { point, .. } => {
                        let _ = snap_ctl_for_up.set_with_context(
                            Some(point),
                            ChangeContext::new(ChangeReason::Swipe, ChangeSource::Mouse),
                        );
                    }
                    DrawerReleaseDecision::SpringBack => {}
                }
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onpointercancel",
        Some(EventHandler::new(move |evt: PointerEvent| {
            if !runtime_for_cancel.is_dragging() {
                return;
            }
            try_release_pointer_capture(Some(&evt), None, None);
            runtime_for_cancel.cancel_drag();
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props_with_config(
        base,
        user,
        MergePropsConfig {
            invariant_attrs: &[],
            bookkeeping_events: &[
                "onpointermove",
                "onpointerup",
                "onpointercancel",
            ],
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
pub struct DrawerHandleProps {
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
    pub children: Option<Element>,
}

#[component]
pub fn DrawerHandle(props: DrawerHandleProps) -> Element {
    let DrawerHandleProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    let handle = runtime.handle();
    let handle_id = id.unwrap_or_else(|| handle.id().to_string());

    let runtime_for_click = runtime.clone();
    let runtime_for_key = runtime.clone();
    let snap_ctl_for_click = ctx.snap_ctl;
    let snap_ctl_for_key = ctx.snap_ctl;

    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", handle_id, None, false));
    base.push(Attribute::new("type", handle.button_type(), None, false));
    push_attr_opt(&mut base, "aria-controls", handle.aria_controls());
    base.push(Attribute::new(
        "data-drawer-direction",
        runtime.direction().as_str(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-snap-point", handle.data_snap_point());
    push_attr_opt(&mut base, "data-expanded", handle.data_expanded());
    push_attr_opt(&mut base, "data-dragging", handle.data_dragging());

    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if !evt.default_action_enabled() {
                return;
            }
            if let Some(next_point) = runtime_for_click
                .step_handle_action(DrawerHandleAction::Cycle, DrawerSnapPointChangeReason::HandlePress)
            {
                let _ = snap_ctl_for_click.set_with_context(
                    Some(next_point),
                    ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Mouse),
                );
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if is_ime_composing_key(&evt) {
                return;
            }
            let intent = match evt.key() {
                Key::Named(NamedKey::ArrowUp) => Some(DrawerHandleKeyIntent::ArrowUp),
                Key::Named(NamedKey::ArrowDown) => Some(DrawerHandleKeyIntent::ArrowDown),
                Key::Named(NamedKey::ArrowLeft) => Some(DrawerHandleKeyIntent::ArrowLeft),
                Key::Named(NamedKey::ArrowRight) => Some(DrawerHandleKeyIntent::ArrowRight),
                Key::Named(NamedKey::Home) => Some(DrawerHandleKeyIntent::Home),
                Key::Named(NamedKey::End) => Some(DrawerHandleKeyIntent::End),
                _ => None,
            };
            if let Some(intent) = intent
                && let Some(next_point) = runtime_for_key.step_handle_key(intent)
            {
                evt.prevent_default();
                let _ = snap_ctl_for_key.set_with_context(
                    Some(next_point),
                    ChangeContext::new(ChangeReason::ValueChange, ChangeSource::Keyboard),
                );
            }
        })),
    );

    let user = collect_user_attrs(class, style, attributes);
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
pub struct DrawerTitleProps {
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
pub fn DrawerTitle(props: DrawerTitleProps) -> Element {
    let DrawerTitleProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let mut ctx = use_context::<DrawerContext>();
    let title_id = id.unwrap_or_else(|| ctx.runtime.read().title().id().to_string());
    if ctx.title_id.peek().as_deref() != Some(title_id.as_str()) {
        ctx.title_id.set(Some(title_id.clone()));
    }
    let tid_drop = title_id.clone();
    let mut title_sig = ctx.title_id;
    use_drop(move || {
        if let Ok(mut sig) = title_sig.try_write()
            && sig.as_deref() == Some(tid_drop.as_str())
        {
            *sig = None;
        }
    });

    let base = vec![Attribute::new("id", title_id, None, false)];
    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        h2 {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerDescriptionProps {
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
pub fn DrawerDescription(props: DrawerDescriptionProps) -> Element {
    let DrawerDescriptionProps {
        id,
        class,
        style,
        child,
        attributes,
        children,
    } = props;
    let mut ctx = use_context::<DrawerContext>();
    let desc_id = id.unwrap_or_else(|| ctx.runtime.read().description().id().to_string());
    if ctx.description_id.peek().as_deref() != Some(desc_id.as_str()) {
        ctx.description_id.set(Some(desc_id.clone()));
    }
    let did_drop = desc_id.clone();
    let mut desc_sig = ctx.description_id;
    use_drop(move || {
        if let Ok(mut sig) = desc_sig.try_write()
            && sig.as_deref() == Some(did_drop.as_str())
        {
            *sig = None;
        }
    });

    let base = vec![Attribute::new("id", desc_id, None, false)];
    let user = collect_user_attrs(class, style, attributes);
    let merged = merge_props(base, user);

    if let Some(child) = child {
        return child.call(merged);
    }

    rsx! {
        p {
            ..merged,
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerCloseProps {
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
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn DrawerClose(props: DrawerCloseProps) -> Element {
    let DrawerCloseProps {
        id,
        class,
        style,
        disabled,
        on_click,
        on_key_down,
        on_mounted,
        child,
        attributes,
        children,
    } = props;

    let ctx = use_context::<DrawerContext>();
    let runtime = ctx.runtime.read().clone();
    let close = runtime.close().with_disabled(disabled);
    let stable_fallback = use_stable_id(None);
    let close_id = id.unwrap_or_else(|| format!("{stable_fallback}-close"));
    let open_ctl = ctx.open_ctl;
    let data_state = close.data_state().as_str();

    let runtime_for_ptr = runtime.clone();
    let runtime_for_key = runtime;

    let mut base = Vec::with_capacity(10);
    base.push(Attribute::new("id", close_id, None, false));
    base.push(Attribute::new("type", "button", None, false));
    if disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    push_bool_data_attr(&mut base, "data-disabled", disabled);
    base.push(Attribute::new("data-state", data_state, None, false));
    push_event_handler(
        &mut base,
        "onpointerdown",
        Some(EventHandler::new(move |_evt: PointerEvent| {
            if !disabled {
                runtime_for_ptr.mark_pointer_dismiss();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if !disabled && !is_ime_composing_key(&evt) && is_activation_key(&evt.key()) {
                runtime_for_key.clear_pointer_dismiss();
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if disabled {
                evt.prevent_default();
                return;
            }
            if evt.default_action_enabled() {
                open_ctl.set_with_context(
                    false,
                    ChangeContext::new(ChangeReason::Close, ChangeSource::Mouse),
                );
            }
        })),
    );

    let mut user = collect_user_attrs(class, style, attributes);
    push_event_handler(&mut user, "onmounted", on_mounted);
    if !disabled {
        push_event_handler(&mut user, "onclick", on_click);
    }
    push_event_handler(&mut user, "onkeydown", on_key_down);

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
