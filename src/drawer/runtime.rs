use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::drawer::{
    DrawerCloseAttributes, DrawerContentAttributes, DrawerDescriptionAttributes, DrawerDirection,
    DrawerHandleAction, DrawerHandleAttributes, DrawerHandleKeyIntent, DrawerOpenChangeReason,
    DrawerOverlayAttributes, DrawerPortalAttributes, DrawerRelationships, DrawerReleaseDecision,
    DrawerRootAttributes, DrawerSnapContext, DrawerSnapPoint, DrawerSnapPointChangeReason,
    DrawerState, DrawerTitleAttributes, DrawerTriggerAttributes,
};
use ui_sdk::kernel::ChangeEvent;

use crate::foundation::{
    browser::{get_element_client_rect, is_body_pointer_events_locked},
    overlay::{
        DismissBehavior, DismissCallbacks, DismissConfig, DismissEvent, DismissLayerHandle,
        FocusScopeConfig, FocusScopeHandle, ModalLayerConfig, ModalLayerHandle, ModalShieldPolicy,
        OverlayLayerSpec, PresenceHandle, sync_overlay_layer_spec,
        use_dismissable_layer_with_details, use_focus_scope, use_modal_layer,
        use_presence_with_keep_mounted,
    },
    state::{DataState, sync_signal},
};

#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// Mounted element handle captured by drawer parts.
pub type DrawerMountedHandle = Rc<MountedData>;

const FALLBACK_CONTAINER_EXTENT_PX: f64 = 800.0;
const FALLBACK_CONTENT_EXTENT_PX: f64 = 400.0;

#[derive(Clone, Copy, Debug)]
struct DragSession {
    pointer_id: Option<i32>,
    start_x: f64,
    start_y: f64,
    last_dismiss_offset: f64,
    velocity_px_per_ms: f64,
    #[cfg(not(target_arch = "wasm32"))]
    last_sample_time: Instant,
}

#[derive(Clone, Copy)]
struct DrawerRuntimeState {
    trigger_handle: Signal<Option<DrawerMountedHandle>>,
    content_handle: Signal<Option<DrawerMountedHandle>>,
    overlay_presence: PresenceHandle,
    content_presence: PresenceHandle,
    dismiss_layer: DismissLayerHandle,
    modal_layer: ModalLayerHandle,
    focus_scope: FocusScopeHandle,
    content_keep_mounted: Signal<bool>,
    overlay_keep_mounted: Signal<bool>,
    last_dismiss_was_pointer: CopyValue<bool>,
    overlay_id: Signal<Option<String>>,
    content_id: Signal<Option<String>>,
    trigger_id: Signal<Option<String>>,
    is_nested: Signal<bool>,
    nested_open_count: Signal<usize>,
    dragging: Signal<bool>,
    drag_offset_px: Signal<f64>,
    measured_extent_px: Signal<Option<f64>>,
    drag_session: CopyValue<Option<DragSession>>,
    on_dismiss_details_request: CopyValue<Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>>,
    on_open_change_complete: CopyValue<Option<EventHandler<bool>>>,
}

#[derive(Clone)]
pub struct DrawerRuntime {
    drawer: DrawerState,
    state: DrawerRuntimeState,
}

pub fn use_drawer_runtime(drawer: DrawerState) -> DrawerRuntime {
    let trigger_handle = use_signal(|| None::<DrawerMountedHandle>);
    let content_handle = use_signal(|| None::<DrawerMountedHandle>);
    let content_keep_mounted = use_signal(|| false);
    let overlay_keep_mounted = use_signal(|| false);
    let last_dismiss_was_pointer = use_hook(|| CopyValue::new(false));
    let overlay_id_sig = use_signal(|| None::<String>);
    let content_id_sig = use_signal(|| None::<String>);
    let trigger_id_sig = use_signal(|| None::<String>);
    let mut is_nested = use_signal(|| drawer.is_nested());
    sync_signal(&mut is_nested, drawer.is_nested());
    let mut nested_open_count = use_signal(|| drawer.nested_open_count());
    sync_signal(&mut nested_open_count, drawer.nested_open_count());
    let dragging = use_signal(|| false);
    let drag_offset_px = use_signal(|| 0.0_f64);
    let measured_extent_px = use_signal(|| None::<f64>);
    let drag_session = use_hook(|| CopyValue::new(Option::<DragSession>::None));
    let on_dismiss_details_request = use_hook(|| {
        CopyValue::new(Option::<EventHandler<(DismissEvent, ChangeEvent<bool>)>>::None)
    });
    let on_open_change_complete = use_hook(|| CopyValue::new(Option::<EventHandler<bool>>::None));

    let is_open = drawer.is_open();
    let is_modal = drawer.is_modal();
    let dismissible = drawer.is_dismissible();

    let effective_overlay_id = overlay_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().overlay_id().to_string());
    let effective_content_id = content_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().content_id().to_string());
    let effective_trigger_id = trigger_id_sig
        .read()
        .clone()
        .unwrap_or_else(|| drawer.relationships().trigger_id().to_string());

    let on_presence_complete = use_hook(move || {
        EventHandler::new(move |open: bool| {
            if let Some(cb) = on_open_change_complete.try_read().ok().and_then(|s| *s) {
                cb.call(open);
            }
        })
    });

    let overlay_presence = use_presence_with_keep_mounted(
        is_open,
        &effective_overlay_id,
        false,
        *overlay_keep_mounted.read(),
        None,
    );
    let content_presence = use_presence_with_keep_mounted(
        is_open,
        &effective_content_id,
        false,
        *content_keep_mounted.read(),
        Some(on_presence_complete),
    );

    let dismiss_behavior = if dismissible {
        DismissBehavior::Close
    } else {
        DismissBehavior::Ignore
    };

    let dismiss_boundaries = vec![
        effective_content_id.clone(),
        effective_trigger_id.clone(),
        drawer.relationships().focus_guard_before_id().to_string(),
        drawer.relationships().focus_guard_after_id().to_string(),
    ];

    let dismiss_config = DismissConfig {
        layer_id: effective_content_id.clone(),
        boundaries: dismiss_boundaries,
        modal: is_modal,
        disable_outside_pointer_events: false,
        listen_escape: dismissible,
        listen_pointer_down_outside: dismissible,
        listen_focus_outside: false,
    };

    let on_dismiss_details = use_hook(move || {
        EventHandler::new(
            move |(evt, change_evt): (DismissEvent, ChangeEvent<bool>)| {
                if let Some(handler) = on_dismiss_details_request.try_read().ok().and_then(|g| *g) {
                    handler.call((evt, change_evt));
                }
            },
        )
    });

    let dismiss_layer = use_dismissable_layer_with_details(
        is_open,
        dismiss_config,
        DismissCallbacks::default(),
        Some(on_dismiss_details),
    );

    if is_open && !effective_content_id.is_empty() {
        let mut layer_spec = OverlayLayerSpec::new(effective_content_id.clone())
            .with_modal(is_modal)
            .with_escape_behavior(dismiss_behavior)
            .with_outside_press_behavior(dismiss_behavior);
        if !dismissible {
            layer_spec = layer_spec.with_disable_pointer_dismissal(true);
        }
        sync_overlay_layer_spec(layer_spec);
    }

    let portal_id = drawer.relationships().scope().qualify("portal");
    let mut keep_ids = vec![
        effective_content_id.clone(),
        effective_overlay_id.clone(),
        portal_id,
    ];
    for branch in dismiss_layer.branches_signal().read().iter() {
        if !keep_ids.contains(branch) {
            keep_ids.push(branch.clone());
        }
    }

    // Scroll lock & modal shielding only engage when the drawer is open, modal, and not interactive.
    let modal_layer = use_modal_layer(
        is_open && is_modal,
        ModalLayerConfig {
            lock_id: drawer.relationships().root_id().to_string(),
            keep_ids,
            shield_policy: ModalShieldPolicy::InertAndAriaHidden,
            prevent_scroll: true,
            prevent_body_pointer_events: true,
            restore_delay: None,
        },
    );

    let focus_scope = use_focus_scope(
        is_open,
        FocusScopeConfig {
            container_id: effective_content_id,
            restore_target_id: Some(effective_trigger_id),
            explicit_restore_target: false,
            open_focus_target_id: None,
            focusable_selector: None,
            trap_focus: is_modal,
            loop_focus: is_modal,
            auto_focus_on_open: true,
            restore_focus_on_close: true,
            suppress_tab_order: false,
        },
        None,
        None,
    );

    let mut was_open = use_hook(|| CopyValue::new(is_open));
    let mut ptr_dismiss_for_effect = last_dismiss_was_pointer;
    let mut dragging_for_effect = dragging;
    let mut offset_for_effect = drag_offset_px;
    let mut session_for_effect = drag_session;
    use_effect(use_reactive((&is_open,), move |(open_now,)| {
        let prev = was_open.try_read().map(|g| *g).unwrap_or(false);
        if open_now && !prev {
            if let Ok(mut w) = ptr_dismiss_for_effect.try_write() {
                *w = false;
            }
        } else if !open_now && prev {
            let was_pointer = ptr_dismiss_for_effect
                .try_read()
                .map(|g| *g)
                .unwrap_or(false);
            focus_scope.apply_close_focus(was_pointer);
            sync_signal(&mut dragging_for_effect, false);
            sync_signal(&mut offset_for_effect, 0.0);
            if let Ok(mut slot) = session_for_effect.try_write() {
                *slot = None;
            }
        }
        if prev != open_now
            && let Ok(mut w) = was_open.try_write()
        {
            *w = open_now;
        }
    }));

    let state = DrawerRuntimeState {
        trigger_handle,
        content_handle,
        overlay_presence,
        content_presence,
        dismiss_layer,
        modal_layer,
        focus_scope,
        content_keep_mounted,
        overlay_keep_mounted,
        last_dismiss_was_pointer,
        overlay_id: overlay_id_sig,
        content_id: content_id_sig,
        trigger_id: trigger_id_sig,
        is_nested,
        nested_open_count,
        dragging,
        drag_offset_px,
        measured_extent_px,
        drag_session,
        on_dismiss_details_request,
        on_open_change_complete,
    };

    DrawerRuntime { drawer, state }
}

impl DrawerRuntime {
    pub fn drawer(&self) -> &DrawerState {
        &self.drawer
    }

    pub const fn is_open(&self) -> bool {
        self.drawer.is_open()
    }

    pub const fn direction(&self) -> DrawerDirection {
        self.drawer.direction()
    }

    pub const fn is_dismissible(&self) -> bool {
        self.drawer.is_dismissible()
    }

    pub fn is_modal(&self) -> bool {
        self.drawer.is_modal()
    }

    pub fn is_interactive(&self) -> bool {
        self.drawer.is_interactive()
    }

    pub const fn should_scale_background(&self) -> bool {
        self.drawer.should_scale_background()
    }

    pub const fn active_snap_point(&self) -> Option<DrawerSnapPoint> {
        self.drawer.active_snap_point()
    }

    pub fn data_state(&self) -> DataState {
        self.drawer.data_state()
    }

    pub fn relationships(&self) -> &DrawerRelationships {
        self.drawer.relationships()
    }

    pub fn root(&self) -> DrawerRootAttributes {
        self.drawer.root()
    }

    pub fn trigger(&self) -> DrawerTriggerAttributes {
        self.drawer.trigger()
    }

    pub fn portal(&self) -> DrawerPortalAttributes {
        self.drawer.portal()
    }

    pub fn overlay(&self) -> DrawerOverlayAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.overlay()
    }

    pub fn content(&self) -> DrawerContentAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.content()
    }

    pub fn handle(&self) -> DrawerHandleAttributes {
        let mut state = self.drawer.clone();
        if self.is_dragging_reactive() {
            let _ = state.start_drag();
        }
        state.handle()
    }

    pub fn title(&self) -> DrawerTitleAttributes {
        self.drawer.title()
    }

    pub fn description(&self) -> DrawerDescriptionAttributes {
        self.drawer.description()
    }

    pub fn close(&self) -> DrawerCloseAttributes {
        self.drawer.close()
    }

    pub fn should_render_portal(&self) -> bool {
        self.should_render_overlay() || self.should_render_content()
    }

    pub fn should_render_overlay(&self) -> bool {
        self.state.overlay_presence.should_render()
    }

    pub fn should_render_content(&self) -> bool {
        self.state.content_presence.should_render()
    }

    pub fn content_data_starting_style(&self) -> Option<&'static str> {
        self.state.content_presence.data_starting_style()
    }

    pub fn content_data_ending_style(&self) -> Option<&'static str> {
        self.state.content_presence.data_ending_style()
    }

    pub fn is_content_hidden(&self) -> bool {
        self.state.content_presence.is_hidden()
    }

    pub fn overlay_data_starting_style(&self) -> Option<&'static str> {
        self.state.overlay_presence.data_starting_style()
    }

    pub fn overlay_data_ending_style(&self) -> Option<&'static str> {
        self.state.overlay_presence.data_ending_style()
    }

    pub fn is_overlay_hidden(&self) -> bool {
        self.state.overlay_presence.is_hidden()
    }

    pub fn set_content_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.content_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_overlay_keep_mounted(&self, keep_mounted: bool) {
        let mut sig = self.state.overlay_keep_mounted;
        sync_signal(&mut sig, keep_mounted);
    }

    pub fn set_on_open_change_complete(&self, handler: Option<EventHandler<bool>>) {
        let mut slot = self.state.on_open_change_complete;
        let _ = slot.try_write().map(|mut w| *w = handler);
    }

    pub fn capture_trigger(&self, mounted: DrawerMountedHandle) {
        let mut trigger_handle = self.state.trigger_handle;
        trigger_handle.set(Some(mounted));
    }

    pub fn capture_content(&self, mounted: DrawerMountedHandle) {
        let mut content_handle = self.state.content_handle;
        content_handle.set(Some(mounted));
    }

    pub fn trigger_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.trigger_handle.cloned()
    }

    pub fn content_handle(&self) -> Option<DrawerMountedHandle> {
        self.state.content_handle.cloned()
    }

    pub fn set_measured_extent_px(&self, extent_px: f64) {
        if extent_px.is_finite() && extent_px > 0.0 {
            let mut sig = self.state.measured_extent_px;
            sync_signal(&mut sig, Some(extent_px));
        }
    }

    pub fn measured_extent_px(&self) -> Option<f64> {
        self.state.measured_extent_px.try_peek().ok().and_then(|v| *v)
    }

    pub fn register_trigger_id(&self, id: impl Into<String>) {
        let mut trigger_id = self.state.trigger_id;
        let id = id.into();
        if trigger_id.peek().as_deref() != Some(id.as_str()) {
            trigger_id.set(Some(id));
        }
    }

    pub fn register_overlay_id(&self, id: impl Into<String>) {
        let mut overlay_id = self.state.overlay_id;
        let id = id.into();
        if overlay_id.peek().as_deref() != Some(id.as_str()) {
            overlay_id.set(Some(id));
        }
    }

    pub fn register_content_id(&self, id: impl Into<String>) {
        let mut content_id = self.state.content_id;
        let id = id.into();
        if content_id.peek().as_deref() != Some(id.as_str()) {
            content_id.set(Some(id.clone()));
        }
        self.state.dismiss_layer.rename_layer_id(&id);
        self.state.focus_scope.rename_container_id(&id);
    }

    pub fn unregister_content_id(&self, id: &str) {
        let mut content_id = self.state.content_id;
        if let Ok(mut current) = content_id.try_write()
            && current.as_deref() == Some(id)
        {
            *current = None;
        }
    }

    pub fn overlay_element_id_reactive(&self) -> String {
        self.state
            .overlay_id
            .read()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().overlay_id().to_string())
    }

    pub fn content_element_id(&self) -> String {
        self.state
            .content_id
            .peek()
            .clone()
            .unwrap_or_else(|| self.drawer.relationships().content_id().to_string())
    }

    pub fn register_branch(&self, id: impl Into<String>) {
        self.state.dismiss_layer.register_branch(id);
    }

    pub fn unregister_branch(&self, id: &str) {
        self.state.dismiss_layer.unregister_branch(id);
    }

    pub fn should_force_pointer_events_auto(&self) -> bool {
        self.state.modal_layer.should_force_pointer_events_auto() || is_body_pointer_events_locked()
    }

    pub fn is_nested_reactive(&self) -> bool {
        *self.state.is_nested.read()
    }

    pub fn nested_open_count_reactive(&self) -> usize {
        *self.state.nested_open_count.read()
    }

    pub fn is_topmost_drawer(&self) -> bool {
        let nested_open = self
            .state
            .nested_open_count
            .try_peek()
            .map(|v| *v)
            .unwrap_or(0);
        nested_open == 0 && self.state.dismiss_layer.is_topmost()
    }

    pub fn is_dragging(&self) -> bool {
        self.state.dragging.try_peek().map(|v| *v).unwrap_or(false)
    }

    pub fn is_dragging_reactive(&self) -> bool {
        *self.state.dragging.read()
    }

    pub fn drag_offset_px(&self) -> f64 {
        self.state
            .drag_offset_px
            .try_peek()
            .map(|v| *v)
            .unwrap_or(0.0)
    }

    pub fn drag_offset_px_reactive(&self) -> f64 {
        *self.state.drag_offset_px.read()
    }

    pub fn drag_transform_style(&self) -> Option<String> {
        if !self.is_dragging_reactive() {
            return None;
        }
        let offset = self.drag_offset_px_reactive();
        if !offset.is_finite() || offset == 0.0 {
            return None;
        }
        let signed = offset * self.drawer.direction().dismiss_sign();
        if self.drawer.direction().is_vertical() {
            Some(format!("transform: translate3d(0, {signed:.2}px, 0);"))
        } else {
            Some(format!("transform: translate3d({signed:.2}px, 0, 0);"))
        }
    }

    fn snap_context(&self) -> DrawerSnapContext {
        let content_extent = self
            .measured_extent_px()
            .or_else(|| {
                let rect = get_element_client_rect(&self.content_element_id())?;
                let extent = if self.drawer.direction().is_vertical() {
                    rect.height
                } else {
                    rect.width
                };
                (extent.is_finite() && extent > 0.0).then_some(extent)
            })
            .unwrap_or(FALLBACK_CONTENT_EXTENT_PX);
        let container_extent = content_extent.max(FALLBACK_CONTAINER_EXTENT_PX);
        DrawerSnapContext::new(container_extent, content_extent)
    }

    fn state_with_resolved_snaps(&self) -> DrawerState {
        let mut state = self.drawer.clone();
        if state.resolved_snap_points().is_empty() {
            state.resolve_snaps(self.snap_context());
        }
        state
    }

    /// Starts a dual-host pointer drag session at `(client_x, client_y)`.
    pub fn begin_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> bool {
        if !self.drawer.is_open() {
            return false;
        }
        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| {
            *slot = Some(DragSession {
                pointer_id,
                start_x: client_x,
                start_y: client_y,
                last_dismiss_offset: 0.0,
                velocity_px_per_ms: 0.0,
                #[cfg(not(target_arch = "wasm32"))]
                last_sample_time: Instant::now(),
            });
        });
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, true);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
        true
    }

    /// Updates the active drag session from pointer coordinates `(client_x, client_y)`.
    pub fn move_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) -> Option<f64> {
        let current = self.state.drag_session.try_read().ok().and_then(|g| *g)?;
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return None;
        }

        let dir = self.drawer.direction();
        let raw_axis_delta = if dir.is_vertical() {
            client_y - current.start_y
        } else {
            client_x - current.start_x
        };
        let raw_dismiss_offset = raw_axis_delta * dir.dismiss_sign();

        let mut state = self.state_with_resolved_snaps();
        let _ = state.start_drag();
        let effective_offset = state.update_drag(raw_dismiss_offset);

        let step_delta = effective_offset - current.last_dismiss_offset;
        #[cfg(not(target_arch = "wasm32"))]
        let (velocity, now) = {
            let now = Instant::now();
            let dt_ms = now
                .saturating_duration_since(current.last_sample_time)
                .as_secs_f64()
                * 1000.0;
            let vel = if dt_ms > 0.5 {
                step_delta / dt_ms
            } else {
                current.velocity_px_per_ms
            };
            (vel, now)
        };
        #[cfg(target_arch = "wasm32")]
        let velocity = step_delta / 16.0;

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| {
            *slot = Some(DragSession {
                pointer_id: current.pointer_id,
                start_x: current.start_x,
                start_y: current.start_y,
                last_dismiss_offset: effective_offset,
                velocity_px_per_ms: velocity,
                #[cfg(not(target_arch = "wasm32"))]
                last_sample_time: now,
            });
        });

        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, effective_offset);
        Some(effective_offset)
    }

    /// Finishes the active drag session and evaluates release physics via `ui_sdk::drawer`.
    pub fn finish_drag(&self, pointer_id: Option<i32>) -> Option<DrawerReleaseDecision> {
        let current = self.state.drag_session.try_read().ok().and_then(|g| *g)?;
        if let (Some(expected), Some(actual)) = (current.pointer_id, pointer_id)
            && expected != actual
        {
            return None;
        }

        let mut state = self.state_with_resolved_snaps();
        let _ = state.start_drag();
        let _ = state.update_drag(current.last_dismiss_offset);
        let decision = state.end_drag(current.velocity_px_per_ms);

        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);

        Some(decision)
    }

    /// Cancels an active drag without changing open state or snap point.
    pub fn cancel_drag(&self) {
        let mut session = self.state.drag_session;
        let _ = session.try_write().map(|mut slot| *slot = None);
        let mut dragging = self.state.dragging;
        sync_signal(&mut dragging, false);
        let mut offset = self.state.drag_offset_px;
        sync_signal(&mut offset, 0.0);
    }

    /// Computes the next snap point for a handle action (click or keyboard).
    pub fn step_handle_action(
        &self,
        action: DrawerHandleAction,
        reason: DrawerSnapPointChangeReason,
    ) -> Option<DrawerSnapPoint> {
        let mut state = self.state_with_resolved_snaps();
        state.step_handle(action, reason)
    }

    /// Computes the next snap point for a keyboard intent on the drawer handle.
    pub fn step_handle_key(&self, intent: DrawerHandleKeyIntent) -> Option<DrawerSnapPoint> {
        let mut state = self.state_with_resolved_snaps();
        state.handle_key(intent)
    }

    pub(crate) fn set_dismiss_details_callback(
        &self,
        callback: Option<EventHandler<(DismissEvent, ChangeEvent<bool>)>>,
    ) {
        let mut cb_slot = self.state.on_dismiss_details_request;
        if let Ok(mut w) = cb_slot.try_write() {
            *w = callback;
        }
    }

    pub(crate) fn handle_escape_keydown(&self, evt: &KeyboardEvent) -> bool {
        self.state.dismiss_layer.handle_keydown(evt)
    }

    pub(crate) fn handle_tab_keydown(&self, evt: &KeyboardEvent) -> bool {
        self.state.focus_scope.handle_tab_keydown(evt)
    }

    pub fn mark_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        if let Ok(mut w) = ptr.try_write() {
            *w = true;
        }
    }

    pub fn clear_pointer_dismiss(&self) {
        let mut ptr = self.state.last_dismiss_was_pointer;
        if let Ok(mut w) = ptr.try_write() {
            *w = false;
        }
    }

    pub fn can_dismiss_with(&self, reason: DrawerOpenChangeReason) -> bool {
        let mut state = self.drawer.clone();
        state.set_open(false, reason)
    }
}
