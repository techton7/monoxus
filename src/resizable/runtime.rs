use dioxus::prelude::*;
use ui_sdk::resizable::{
    PanelConstraints, ResizableDirection, ResizableGroupAttributes, ResizableHandleAttributes,
    ResizableKeyIntent, ResizableLayoutChangeReason, ResizableOrientation,
    ResizablePanelAttributes, ResizableState,
};

use crate::foundation::{
    browser::get_element_client_rect,
    shared::ScopeHandle,
    state::sync_signal,
};

/// Default container axis size (px) used when live DOM measurement is unavailable
/// (e.g. headless VirtualDom tests).
pub const DEFAULT_RESIZABLE_CONTAINER_SIZE_PX: f64 = 1000.0;

#[derive(Clone)]
pub(crate) struct RegisteredPanel {
    pub id: String,
    pub order: Option<usize>,
    pub mount_seq: u64,
    pub constraints: PanelConstraints,
    pub on_collapse: Option<EventHandler<()>>,
    pub on_expand: Option<EventHandler<()>>,
    pub on_resize: Option<EventHandler<f64>>,
}

#[derive(Clone)]
pub(crate) struct RegisteredHandle {
    pub id: String,
    pub mount_seq: u64,
    pub disabled: bool,
    pub on_dragging: Option<EventHandler<bool>>,
}

#[derive(Clone, Copy, Debug)]
struct ResizableDragOrigin {
    handle_index: usize,
    start_x: f64,
    start_y: f64,
    pointer_id: Option<i32>,
}

/// Shared reactive context provided by [`crate::resizable::ResizablePanelGroup`].
#[derive(Clone, Copy)]
pub struct ResizableGroupContext {
    pub state: Signal<ResizableState>,
    panels: Signal<Vec<RegisteredPanel>>,
    handles: Signal<Vec<RegisteredHandle>>,
    group_id: Signal<String>,
    orientation: Signal<ResizableOrientation>,
    direction: Signal<ResizableDirection>,
    disabled: Signal<bool>,
    container_size_px: Signal<f64>,
    controlled_layout: Signal<Option<Vec<f64>>>,
    default_layout: Signal<Option<Vec<f64>>>,
    has_applied_default_layout: CopyValue<bool>,
    drag_origin: CopyValue<Option<ResizableDragOrigin>>,
    on_layout_change: CopyValue<Option<EventHandler<Vec<f64>>>>,
    on_layout_commit: CopyValue<Option<EventHandler<Vec<f64>>>>,
    next_mount_seq: CopyValue<u64>,
}

/// Returns the enclosing [`ResizableGroupContext`], panicking if called outside a
/// [`crate::resizable::ResizablePanelGroup`].
pub fn use_resizable_group_context() -> ResizableGroupContext {
    use_context::<ResizableGroupContext>()
}

/// Returns the enclosing [`ResizableGroupContext`] if rendered inside a
/// [`crate::resizable::ResizablePanelGroup`].
pub fn try_use_resizable_group_context() -> Option<ResizableGroupContext> {
    try_consume_context::<ResizableGroupContext>()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn use_resizable_group_runtime(
    scope: ScopeHandle,
    group_id: String,
    orientation: ResizableOrientation,
    direction: ResizableDirection,
    disabled: bool,
    step: f64,
    large_step: f64,
    layout: Option<Vec<f64>>,
    default_layout: Option<Vec<f64>>,
    on_layout_change: Option<EventHandler<Vec<f64>>>,
    on_layout_commit: Option<EventHandler<Vec<f64>>>,
) -> ResizableGroupContext {
    let mut state = use_signal(|| {
        ResizableState::new(scope, Vec::new(), Vec::new())
            .with_orientation(orientation)
            .with_direction(direction)
            .with_disabled(disabled)
            .with_step(step)
            .with_large_step(large_step)
    });
    let panels = use_signal(Vec::<RegisteredPanel>::new);
    let handles = use_signal(Vec::<RegisteredHandle>::new);
    let mut group_id_sig = use_signal(|| group_id.clone());
    sync_signal(&mut group_id_sig, group_id);
    let mut orientation_sig = use_signal(|| orientation);
    sync_signal(&mut orientation_sig, orientation);
    let mut direction_sig = use_signal(|| direction);
    sync_signal(&mut direction_sig, direction);
    let mut disabled_sig = use_signal(|| disabled);
    sync_signal(&mut disabled_sig, disabled);
    let container_size_px = use_signal(|| DEFAULT_RESIZABLE_CONTAINER_SIZE_PX);
    let mut controlled_layout_sig = use_signal(|| layout.clone());
    sync_signal(&mut controlled_layout_sig, layout.clone());
    let mut default_layout_sig = use_signal(|| default_layout.clone());
    sync_signal(&mut default_layout_sig, default_layout);
    let has_applied_default_layout = use_hook(|| CopyValue::new(false));
    let drag_origin = use_hook(|| CopyValue::new(Option::<ResizableDragOrigin>::None));
    let mut on_layout_change_slot =
        use_hook(|| CopyValue::new(Option::<EventHandler<Vec<f64>>>::None));
    let mut on_layout_commit_slot =
        use_hook(|| CopyValue::new(Option::<EventHandler<Vec<f64>>>::None));
    let next_mount_seq = use_hook(|| CopyValue::new(1u64));

    if let Ok(mut w) = on_layout_change_slot.try_write() {
        *w = on_layout_change;
    }
    if let Ok(mut w) = on_layout_commit_slot.try_write() {
        *w = on_layout_commit;
    }

    // Synchronize group-level config props into `ResizableState` without subscribing.
    let needs_config_sync = state.try_peek().is_ok_and(|s| {
        s.orientation() != orientation
            || s.direction() != direction
            || s.is_disabled() != disabled
    });
    if needs_config_sync && let Ok(mut s) = state.try_write() {
        s.set_orientation(orientation);
        s.set_direction(direction);
        s.set_disabled(disabled);
    }

    // Synchronize controlled layout when provided and panel count matches.
    if let Some(ref controlled) = layout {
        let should_sync = state
            .try_peek()
            .is_ok_and(|s| controlled.len() == s.constraints().len() && s.layout() != controlled.as_slice());
        if should_sync && let Ok(mut s) = state.try_write() {
            let _ = s.set_layout(controlled, ResizableLayoutChangeReason::Imperative);
        }
    }

    ResizableGroupContext {
        state,
        panels,
        handles,
        group_id: group_id_sig,
        orientation: orientation_sig,
        direction: direction_sig,
        disabled: disabled_sig,
        container_size_px,
        controlled_layout: controlled_layout_sig,
        default_layout: default_layout_sig,
        has_applied_default_layout,
        drag_origin,
        on_layout_change: on_layout_change_slot,
        on_layout_commit: on_layout_commit_slot,
        next_mount_seq,
    }
}

impl ResizableGroupContext {
    pub fn orientation(&self) -> ResizableOrientation {
        *self.orientation.read()
    }

    pub fn direction(&self) -> ResizableDirection {
        *self.direction.read()
    }

    pub fn is_disabled(&self) -> bool {
        *self.disabled.read()
    }

    pub fn layout(&self) -> Vec<f64> {
        self.state.read().layout().to_vec()
    }

    pub fn group_attrs(&self) -> ResizableGroupAttributes {
        self.state.read().group_attrs()
    }

    pub fn panel_index(&self, id: &str) -> Option<usize> {
        self.state.read().panel_index(id)
    }

    pub fn panel_size(&self, id: &str) -> Option<f64> {
        let state = self.state.read();
        let idx = state.panel_index(id)?;
        state.layout().get(idx).copied()
    }

    pub fn panel_attrs(&self, id: &str) -> Option<ResizablePanelAttributes> {
        let state = self.state.read();
        let idx = state.panel_index(id)?;
        state.panel_attrs(idx)
    }

    pub fn handle_index(&self, id: &str) -> Option<usize> {
        self.handles.read().iter().position(|h| h.id == id)
    }

    pub fn handle_attrs(&self, id: &str) -> Option<ResizableHandleAttributes> {
        let idx = self.handle_index(id)?;
        self.state.read().handle_attrs(idx)
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_origin
            .try_read()
            .ok()
            .and_then(|g| *g)
            .is_some()
    }

    pub fn set_container_size_px(&self, size_px: f64) {
        if size_px.is_finite() && size_px > 0.0 {
            let mut sig = self.container_size_px;
            sync_signal(&mut sig, size_px);
        }
    }

    pub(crate) fn allocate_mount_seq(&self) -> u64 {
        let mut seq = self.next_mount_seq;
        seq.try_write()
            .map(|mut g| {
                let current = *g;
                *g = current.saturating_add(1);
                current
            })
            .unwrap_or(1)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn register_panel(
        &self,
        id: String,
        order: Option<usize>,
        mount_seq: u64,
        constraints: PanelConstraints,
        on_collapse: Option<EventHandler<()>>,
        on_expand: Option<EventHandler<()>>,
        on_resize: Option<EventHandler<f64>>,
    ) {
        let mut panels_sig = self.panels;
        let changed = if let Ok(mut list) = panels_sig.try_write() {
            if let Some(existing) = list.iter_mut().find(|p| p.id == id) {
                let structural_change =
                    existing.order != order || existing.constraints != constraints;
                existing.order = order;
                existing.constraints = constraints;
                existing.on_collapse = on_collapse;
                existing.on_expand = on_expand;
                existing.on_resize = on_resize;
                structural_change
            } else {
                list.push(RegisteredPanel {
                    id,
                    order,
                    mount_seq,
                    constraints,
                    on_collapse,
                    on_expand,
                    on_resize,
                });
                true
            }
        } else {
            false
        };

        if changed {
            self.sync_panels_to_state();
        }
    }

    pub(crate) fn unregister_panel(&self, id: &str) {
        let mut panels_sig = self.panels;
        let removed = if let Ok(mut list) = panels_sig.try_write() {
            let before = list.len();
            list.retain(|p| p.id != id);
            list.len() != before
        } else {
            false
        };
        if removed {
            self.sync_panels_to_state();
        }
    }

    fn sync_panels_to_state(&self) {
        let mut sorted = match self.panels.try_peek() {
            Ok(list) => list.clone(),
            Err(_) => return,
        };
        sorted.sort_by_key(|p| (p.order.unwrap_or(usize::MAX), p.mount_seq));

        let panel_ids: Vec<String> = sorted.iter().map(|p| p.id.clone()).collect();
        let constraints: Vec<PanelConstraints> = sorted.iter().map(|p| p.constraints).collect();

        let mut state_sig = self.state;
        if let Ok(mut state) = state_sig.try_write() {
            state.set_panels(panel_ids, constraints);

            if let Ok(controlled) = self.controlled_layout.try_peek()
                && let Some(ref layout) = *controlled
                && layout.len() == state.constraints().len()
            {
                let _ = state.set_layout(layout, ResizableLayoutChangeReason::Imperative);
            } else if !self
                .has_applied_default_layout
                .try_read()
                .map(|g| *g)
                .unwrap_or(false)
                && let Ok(default_layout) = self.default_layout.try_peek()
                && let Some(ref dl) = *default_layout
                && dl.len() == state.constraints().len()
            {
                let _ = state.set_layout(dl, ResizableLayoutChangeReason::Imperative);
                let mut applied = self.has_applied_default_layout;
                let _ = applied.try_write().map(|mut g| *g = true);
            }

            // Re-apply locked handle flags after panel count updates.
            if let Ok(handles) = self.handles.try_peek() {
                for (idx, h) in handles.iter().enumerate() {
                    state.set_handle_disabled(idx, h.disabled);
                }
            }
        }
    }

    pub(crate) fn register_handle(
        &self,
        id: String,
        mount_seq: u64,
        disabled: bool,
        on_dragging: Option<EventHandler<bool>>,
    ) {
        let mut handles_sig = self.handles;
        let idx_opt = if let Ok(mut list) = handles_sig.try_write() {
            if let Some(existing) = list.iter_mut().find(|h| h.id == id) {
                existing.disabled = disabled;
                existing.on_dragging = on_dragging;
            } else {
                list.push(RegisteredHandle {
                    id: id.clone(),
                    mount_seq,
                    disabled,
                    on_dragging,
                });
                list.sort_by_key(|h| h.mount_seq);
            }
            list.iter().position(|h| h.id == id)
        } else {
            None
        };

        if let Some(idx) = idx_opt {
            let mut state_sig = self.state;
            if let Ok(mut state) = state_sig.try_write() {
                state.set_handle_disabled(idx, disabled);
            }
        }
    }

    pub(crate) fn unregister_handle(&self, id: &str) {
        let mut handles_sig = self.handles;
        if let Ok(mut list) = handles_sig.try_write() {
            list.retain(|h| h.id != id);
        }
    }

    fn effective_container_size(&self) -> f64 {
        let orientation = self
            .orientation
            .try_peek()
            .map(|o| *o)
            .unwrap_or(ResizableOrientation::Horizontal);
        if let Ok(gid) = self.group_id.try_peek()
            && let Some(rect) = get_element_client_rect(&gid)
        {
            let measured = match orientation {
                ResizableOrientation::Horizontal => rect.width,
                ResizableOrientation::Vertical => rect.height,
            };
            if measured.is_finite() && measured > 0.0 {
                return measured;
            }
        }
        let stored = self
            .container_size_px
            .try_peek()
            .map(|v| *v)
            .unwrap_or(DEFAULT_RESIZABLE_CONTAINER_SIZE_PX);
        if stored.is_finite() && stored > 0.0 {
            stored
        } else {
            DEFAULT_RESIZABLE_CONTAINER_SIZE_PX
        }
    }

    fn snapshot_collapsed(&self) -> Vec<bool> {
        self.state
            .try_peek()
            .map(|s| {
                (0..s.layout().len())
                    .map(|idx| s.is_panel_collapsed(idx))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn notify_layout_change(&self, prev_layout: &[f64], prev_collapsed: &[bool]) {
        let (next_layout, next_collapsed, panel_ids) = match self.state.try_peek() {
            Ok(s) => {
                let layout = s.layout().to_vec();
                let collapsed: Vec<bool> = (0..layout.len())
                    .map(|idx| s.is_panel_collapsed(idx))
                    .collect();
                let ids = s.panel_ids().to_vec();
                (layout, collapsed, ids)
            }
            Err(_) => return,
        };

        if let Some(cb) = self.on_layout_change.try_read().ok().and_then(|g| *g) {
            cb.call(next_layout.clone());
        }

        if let Ok(panels) = self.panels.try_peek() {
            for (idx, panel_id) in panel_ids.iter().enumerate() {
                let Some(panel) = panels.iter().find(|p| &p.id == panel_id) else {
                    continue;
                };
                if let Some(&next_size) = next_layout.get(idx) {
                    let prev_size = prev_layout.get(idx).copied().unwrap_or(next_size);
                    if (next_size - prev_size).abs() > 1e-6
                        && let Some(on_resize) = panel.on_resize
                    {
                        on_resize.call(next_size);
                    }
                }
                let was_collapsed = prev_collapsed.get(idx).copied().unwrap_or(false);
                let is_now_collapsed = next_collapsed.get(idx).copied().unwrap_or(false);
                if !was_collapsed && is_now_collapsed {
                    if let Some(on_collapse) = panel.on_collapse {
                        on_collapse.call(());
                    }
                } else if was_collapsed
                    && !is_now_collapsed
                    && let Some(on_expand) = panel.on_expand
                {
                    on_expand.call(());
                }
            }
        }
    }

    fn notify_layout_commit(&self) {
        if let Some(cb) = self.on_layout_commit.try_read().ok().and_then(|g| *g)
            && let Ok(s) = self.state.try_peek()
        {
            cb.call(s.layout().to_vec());
        }
    }

    fn notify_handle_dragging(&self, handle_index: usize, dragging: bool) {
        if let Ok(handles) = self.handles.try_peek()
            && let Some(handle) = handles.get(handle_index)
            && let Some(cb) = handle.on_dragging
        {
            cb.call(dragging);
        }
    }

    pub fn set_hovering_handle(&self, handle_id: &str, hovering: bool) {
        let idx = self
            .handles
            .try_peek()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id));
        let mut state_sig = self.state;
        if let Ok(mut state) = state_sig.try_write() {
            state.set_hovering_handle(if hovering { idx } else { None });
        }
    }

    pub fn start_drag(
        &self,
        handle_id: &str,
        client_x: f64,
        client_y: f64,
        pointer_id: Option<i32>,
    ) -> bool {
        let Some(handle_index) = self
            .handles
            .try_peek()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id))
        else {
            return false;
        };

        let mut state_sig = self.state;
        let started = state_sig
            .try_write()
            .map(|mut s| s.start_drag(handle_index))
            .unwrap_or(false);
        if !started {
            return false;
        }

        let mut origin_slot = self.drag_origin;
        let _ = origin_slot.try_write().map(|mut slot| {
            *slot = Some(ResizableDragOrigin {
                handle_index,
                start_x: client_x,
                start_y: client_y,
                pointer_id,
            });
        });
        self.notify_handle_dragging(handle_index, true);
        true
    }

    pub fn update_drag(&self, client_x: f64, client_y: f64, pointer_id: Option<i32>) {
        let Some(origin) = self.drag_origin.try_read().ok().and_then(|g| *g) else {
            return;
        };
        if let (Some(expected), Some(actual)) = (origin.pointer_id, pointer_id)
            && expected != actual
        {
            return;
        }

        let orientation = self
            .orientation
            .try_peek()
            .map(|o| *o)
            .unwrap_or(ResizableOrientation::Horizontal);
        let direction = self
            .direction
            .try_peek()
            .map(|d| *d)
            .unwrap_or(ResizableDirection::Ltr);
        let container_size = self.effective_container_size();

        let delta_px = match orientation {
            ResizableOrientation::Horizontal => {
                if direction.is_rtl() {
                    origin.start_x - client_x
                } else {
                    client_x - origin.start_x
                }
            }
            ResizableOrientation::Vertical => client_y - origin.start_y,
        };
        let delta_percent = (delta_px / container_size) * 100.0;

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.drag_by(delta_percent))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
        }
    }

    pub fn end_drag(&self, pointer_id: Option<i32>) {
        let Some(origin) = self.drag_origin.try_read().ok().and_then(|g| *g) else {
            return;
        };
        if let (Some(expected), Some(actual)) = (origin.pointer_id, pointer_id)
            && expected != actual
        {
            return;
        }
        let mut origin_slot = self.drag_origin;
        let _ = origin_slot.try_write().map(|mut slot| *slot = None);

        let mut state_sig = self.state;
        let committed = state_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.end_drag());
        self.notify_handle_dragging(origin.handle_index, false);
        if committed.is_some() {
            self.notify_layout_commit();
        }
    }

    pub fn cancel_drag(&self) {
        let mut drag_origin = self.drag_origin;
        let Some(origin) = drag_origin.try_write().ok().and_then(|mut g| g.take()) else {
            return;
        };
        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let restored = state_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.cancel_drag());
        self.notify_handle_dragging(origin.handle_index, false);
        if restored.is_some() {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
        }
    }

    pub fn toggle_handle(&self, handle_id: &str) -> bool {
        let Some(handle_index) = self
            .handles
            .try_peek()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id))
        else {
            return false;
        };
        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let changed = state_sig
            .try_write()
            .map(|mut s| s.toggle_handle(handle_index))
            .unwrap_or(false);
        if changed {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            self.notify_layout_commit();
        }
        changed
    }

    pub fn handle_keydown(
        &self,
        handle_id: &str,
        intent: ResizableKeyIntent,
        shift_key: bool,
    ) -> bool {
        let Some(handle_index) = self
            .handles
            .try_peek()
            .ok()
            .and_then(|list| list.iter().position(|h| h.id == handle_id))
        else {
            return false;
        };

        if intent == ResizableKeyIntent::Escape && self.is_dragging() {
            self.cancel_drag();
            return true;
        }

        let prev_layout = self
            .state
            .try_peek()
            .map(|s| s.layout().to_vec())
            .unwrap_or_default();
        let prev_collapsed = self.snapshot_collapsed();

        let mut state_sig = self.state;
        let reason = state_sig
            .try_write()
            .ok()
            .and_then(|mut s| s.handle_key(handle_index, intent, shift_key));
        if let Some(reason) = reason {
            self.notify_layout_change(&prev_layout, &prev_collapsed);
            if reason != ResizableLayoutChangeReason::Drag {
                self.notify_layout_commit();
            }
            true
        } else {
            false
        }
    }
}
