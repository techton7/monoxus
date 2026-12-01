use std::rc::Rc;

use dioxus::prelude::*;
use ui_sdk::message_scroller::{
    AUTOSCROLLING_CLEAR_DELAY_MS, BlockPadding, DEFAULT_SCROLL_EDGE_THRESHOLD,
    DEFAULT_SCROLL_MARGIN, DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK, DefaultScrollPosition, ItemGeometry,
    MessageScrollerCommand, MessageScrollerMode, MessageScrollerScrollable, MessageScrollerState,
    MessageScrollerVisibilityState, ScrollOptions, ViewportMetrics,
};

use crate::foundation::browser::{
    get_element_client_rect, get_element_scroll_metrics, set_element_scroll_position,
};

/// Metadata recorded for each mounted [`super::MessageScrollerItem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RegisteredMessageItem {
    pub dom_id: String,
    pub message_id: Option<String>,
    pub scroll_anchor: bool,
}

/// Configuration snapshot synced from [`super::MessageScrollerRoot`] into [`MessageScrollerRuntime`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MessageScrollerConfig {
    pub auto_scroll: bool,
    pub default_scroll_position: Option<DefaultScrollPosition>,
    pub scroll_edge_threshold: f64,
    pub scroll_previous_item_peek: f64,
    pub scroll_margin: f64,
    pub preserve_scroll_on_prepend: bool,
}

impl Default for MessageScrollerConfig {
    fn default() -> Self {
        Self {
            auto_scroll: false,
            default_scroll_position: Some(DefaultScrollPosition::End),
            scroll_edge_threshold: DEFAULT_SCROLL_EDGE_THRESHOLD,
            scroll_previous_item_peek: DEFAULT_SCROLL_PREVIOUS_ITEM_PEEK,
            scroll_margin: DEFAULT_SCROLL_MARGIN,
            preserve_scroll_on_prepend: true,
        }
    }
}

/// Shared Dioxus runtime backing [`super::MessageScrollerProvider`] and [`super::MessageScrollerRoot`].
#[derive(Clone, Copy, PartialEq)]
pub struct MessageScrollerRuntime {
    pub state: Signal<MessageScrollerState>,
    pub viewport_id: Signal<Option<String>>,
    pub content_id: Signal<Option<String>>,
    pub viewport_mounted: Signal<Option<Rc<MountedData>>>,
    pub viewport_metrics: Signal<ViewportMetrics>,
    pub(crate) items: Signal<Vec<RegisteredMessageItem>>,
    pub(crate) item_geometries: Signal<Vec<ItemGeometry>>,
    pub content_padding: Signal<BlockPadding>,
    configured: CopyValue<bool>,
    autoscroll_timer_gen: CopyValue<u64>,
    pub(crate) on_visibility_change: CopyValue<Option<EventHandler<MessageScrollerVisibilityState>>>,
}

impl MessageScrollerRuntime {
    pub fn new() -> Self {
        Self {
            state: Signal::new(MessageScrollerState::new()),
            viewport_id: Signal::new(None),
            content_id: Signal::new(None),
            viewport_mounted: Signal::new(None),
            viewport_metrics: Signal::new(ViewportMetrics::default()),
            items: Signal::new(Vec::new()),
            item_geometries: Signal::new(Vec::new()),
            content_padding: Signal::new(BlockPadding::ZERO),
            configured: CopyValue::new(false),
            autoscroll_timer_gen: CopyValue::new(0),
            on_visibility_change: CopyValue::new(None),
        }
    }

    pub(crate) fn configure(
        &self,
        config: MessageScrollerConfig,
        on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    ) {
        let mut cb_slot = self.on_visibility_change;
        cb_slot.set(on_visibility_change);

        let already_configured = self.configured.try_read().is_ok_and(|g| *g);
        let mut state_sig = self.state;
        if !already_configured {
            let mut configured = self.configured;
            configured.set(true);
            let initial = MessageScrollerState::new()
                .with_auto_scroll(config.auto_scroll)
                .with_default_scroll_position(config.default_scroll_position)
                .with_scroll_edge_threshold(config.scroll_edge_threshold)
                .with_scroll_previous_item_peek(config.scroll_previous_item_peek)
                .with_scroll_margin(config.scroll_margin)
                .with_preserve_scroll_on_prepend(config.preserve_scroll_on_prepend);
            state_sig.set(initial);
            return;
        }

        let needs_update = {
            let s = state_sig.peek();
            s.auto_scroll() != config.auto_scroll
                || s.default_scroll_position() != config.default_scroll_position
        };
        if needs_update {
            let mut s = state_sig.write();
            s.set_auto_scroll(config.auto_scroll);
            s.set_default_scroll_position(config.default_scroll_position);
        }
    }

    pub(crate) fn register_viewport(&self, id: String) {
        let mut vid = self.viewport_id;
        if vid.peek().as_deref() != Some(id.as_str()) {
            vid.set(Some(id));
        }
    }

    pub(crate) fn set_viewport_mounted(&self, data: Rc<MountedData>) {
        let mut slot = self.viewport_mounted;
        slot.set(Some(data));
    }

    pub(crate) fn register_content(&self, id: String) {
        let mut cid = self.content_id;
        if cid.peek().as_deref() != Some(id.as_str()) {
            cid.set(Some(id));
        }
    }

    pub(crate) fn register_item(
        &self,
        dom_id: String,
        message_id: Option<String>,
        scroll_anchor: bool,
    ) {
        let mut items_sig = self.items;
        let next = RegisteredMessageItem {
            dom_id: dom_id.clone(),
            message_id,
            scroll_anchor,
        };
        let changed = {
            let current = items_sig.peek();
            if let Some(existing) = current.iter().find(|it| it.dom_id == dom_id) {
                existing != &next
            } else {
                true
            }
        };
        if changed {
            let mut list = items_sig.write();
            if let Some(existing) = list.iter_mut().find(|it| it.dom_id == dom_id) {
                *existing = next;
            } else {
                list.push(next);
            }
        }
    }

    pub(crate) fn unregister_item(&self, dom_id: &str) {
        let mut items_sig = self.items;
        if let Ok(mut list) = items_sig.try_write() {
            list.retain(|it| it.dom_id != dom_id);
        }
    }

    /// Reads live viewport scroll metrics from the host DOM when available,
    /// falling back to the stored reactive [`ViewportMetrics`] snapshot.
    pub fn measure_viewport(&self) -> ViewportMetrics {
        let vid_opt = self.viewport_id.peek().clone();
        if let Some(vid) = vid_opt.as_deref()
            && let Some(m) = get_element_scroll_metrics(vid)
        {
            let (top, bottom) = get_element_client_rect(vid)
                .map(|r| (r.y, r.y + r.height))
                .unwrap_or((0.0, m.client_height));
            let metrics = ViewportMetrics::new(
                top,
                bottom,
                m.client_height,
                m.scroll_height,
                m.scroll_top,
            );
            let mut sig = self.viewport_metrics;
            if *sig.peek() != metrics {
                let _ = sig.try_write().map(|mut g| *g = metrics);
            }
            return metrics;
        }
        *self.viewport_metrics.peek()
    }

    /// Reads live item geometry from the host DOM when available, falling back
    /// to stored headless geometries or registered item metadata.
    pub fn measure_items(&self) -> Vec<ItemGeometry> {
        let registered = self.items.peek().clone();
        if !registered.is_empty() {
            let mut measured = Vec::with_capacity(registered.len());
            let mut any_dom_rect = false;
            for item in &registered {
                if let Some(rect) = get_element_client_rect(&item.dom_id) {
                    any_dom_rect = true;
                    measured.push(ItemGeometry {
                        message_id: item.message_id.clone(),
                        scroll_anchor: item.scroll_anchor,
                        top: rect.y,
                        bottom: rect.y + rect.height,
                        height: rect.height,
                    });
                }
            }
            if any_dom_rect {
                return measured;
            }
        }

        let stored = self.item_geometries.peek().clone();
        if !stored.is_empty() {
            return stored;
        }

        registered
            .into_iter()
            .enumerate()
            .map(|(idx, item)| ItemGeometry {
                message_id: item.message_id,
                scroll_anchor: item.scroll_anchor,
                top: (idx as f64) * 40.0,
                bottom: ((idx + 1) as f64) * 40.0,
                height: 40.0,
            })
            .collect()
    }

    /// Feeds synthetic viewport and item metrics into the runtime (useful in
    /// headless VirtualDom environments and unit/integration tests) and
    /// reconciles content and scrollability state.
    pub fn update_metrics(&self, viewport: ViewportMetrics, items: Vec<ItemGeometry>) {
        let mut vp_sig = self.viewport_metrics;
        vp_sig.set(viewport);
        let mut items_sig = self.item_geometries;
        items_sig.set(items.clone());

        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        let commands = state_sig
            .write()
            .handle_content_change(&items, &viewport, padding);
        self.execute_commands(commands);
        self.commit_scroll_state_now();
    }

    pub fn scroll_to_start(&self, options: ScrollOptions) {
        let mut state_sig = self.state;
        let commands = state_sig.write().scroll_to_start(options);
        self.execute_commands(commands);
        self.commit_scroll_state_now();
    }

    pub fn scroll_to_end(&self, options: ScrollOptions) {
        let viewport = self.measure_viewport();
        let mut state_sig = self.state;
        let commands = state_sig.write().scroll_to_end(&viewport, options);
        self.execute_commands(commands);
        self.commit_scroll_state_now();
    }

    pub fn scroll_to_message(&self, message_id: &str, options: ScrollOptions) -> bool {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        let commands = state_sig
            .write()
            .scroll_to_message(message_id, &items, &viewport, padding, options);
        match commands {
            Some(cmds) => {
                self.execute_commands(cmds);
                self.commit_scroll_state_now();
                true
            }
            None => false,
        }
    }

    pub fn handle_user_scroll_intent(&self) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.user_scroll_intent();
        }
    }

    pub fn handle_viewport_keydown(&self, key: &str) -> bool {
        let mut state_sig = self.state;
        state_sig
            .try_write()
            .map(|mut s| s.handle_key_down(key))
            .unwrap_or(false)
    }

    pub fn handle_viewport_scroll(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.commit_scroll_state(&items, &viewport, padding);
            s.capture_prepend_anchor(&items, &viewport);
        }
        self.sync_visibility_now();
    }

    pub fn handle_content_change(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        let commands = match state_sig.try_write() {
            Ok(mut s) => s.handle_content_change(&items, &viewport, padding),
            Err(_) => return,
        };
        self.execute_commands(commands);
    }

    pub fn handle_resize(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        let commands = match state_sig.try_write() {
            Ok(mut s) => s.handle_resize(&items, &viewport, padding),
            Err(_) => return,
        };
        self.execute_commands(commands);
    }

    fn commit_scroll_state_now(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let padding = *self.content_padding.peek();
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.commit_scroll_state(&items, &viewport, padding);
        }
    }

    fn sync_visibility_now(&self) {
        let viewport = self.measure_viewport();
        let items = self.measure_items();
        let mut state_sig = self.state;
        let changed_snapshot = match state_sig.try_write() {
            Ok(mut s) => {
                if s.sync_visibility(&items, &viewport, None) {
                    Some(s.visibility().clone())
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some(snapshot) = changed_snapshot
            && let Ok(cb_opt) = self.on_visibility_change.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(snapshot);
        }
    }

    fn execute_commands(&self, commands: Vec<MessageScrollerCommand>) {
        for command in commands {
            match command {
                MessageScrollerCommand::ScrollTo {
                    top,
                    behavior: _,
                    autoscrolling,
                } => {
                    let clamped_top = top.max(0.0);
                    let vid_opt = self.viewport_id.peek().clone();
                    if let Some(vid) = vid_opt.as_deref() {
                        set_element_scroll_position(vid, 0.0, clamped_top);
                    }
                    let mut vp_sig = self.viewport_metrics;
                    if let Ok(mut vp) = vp_sig.try_write() {
                        vp.scroll_top = clamped_top;
                    }
                    if autoscrolling {
                        self.schedule_autoscrolling_clear();
                    }
                }
                MessageScrollerCommand::SetTailSpacerHeight { height: _ } => {
                    // Reflected reactively via `state.read().spacer_height()` in `MessageScrollerContent`.
                }
                MessageScrollerCommand::AdjustScrollTop { delta } => {
                    let current = self.measure_viewport().scroll_top;
                    let next = (current + delta).max(0.0);
                    let vid_opt = self.viewport_id.peek().clone();
                    if let Some(vid) = vid_opt.as_deref() {
                        set_element_scroll_position(vid, 0.0, next);
                    }
                    let mut vp_sig = self.viewport_metrics;
                    if let Ok(mut vp) = vp_sig.try_write() {
                        vp.scroll_top = next;
                    }
                }
                MessageScrollerCommand::CommitState => {
                    self.commit_scroll_state_now();
                }
                MessageScrollerCommand::ScheduleVisibilitySync => {
                    self.sync_visibility_now();
                }
            }
        }
    }

    fn schedule_autoscrolling_clear(&self) {
        let mut gen_slot = self.autoscroll_timer_gen;
        let next_gen = gen_slot
            .try_read()
            .map(|g| g.wrapping_add(1))
            .unwrap_or(1);
        gen_slot.set(next_gen);

        let state_sig = self.state;
        spawn(async move {
            futures_timer::Delay::new(std::time::Duration::from_millis(
                AUTOSCROLLING_CLEAR_DELAY_MS,
            ))
            .await;
            if gen_slot.try_read().is_ok_and(|g| *g == next_gen) {
                let mut s_sig = state_sig;
                if let Ok(mut s) = s_sig.try_write() {
                    s.set_autoscrolling(false);
                }
            }
        });
    }

    pub fn scrollable(&self) -> MessageScrollerScrollable {
        self.state.read().scrollable()
    }

    pub fn visibility(&self) -> MessageScrollerVisibilityState {
        self.state.read().visibility().clone()
    }

    pub fn handle(&self) -> MessageScrollerHandle {
        MessageScrollerHandle { runtime: *self }
    }
}

impl Default for MessageScrollerRuntime {
    fn default() -> Self {
        Self::new()
    }
}

/// Imperative controller handle returned by [`use_message_scroller`].
#[derive(Clone, Copy, PartialEq)]
pub struct MessageScrollerHandle {
    runtime: MessageScrollerRuntime,
}

impl MessageScrollerHandle {
    pub fn scroll_to_start(&self, options: ScrollOptions) {
        self.runtime.scroll_to_start(options);
    }

    pub fn scroll_to_end(&self, options: ScrollOptions) {
        self.runtime.scroll_to_end(options);
    }

    pub fn scroll_to_message(&self, message_id: &str, options: ScrollOptions) -> bool {
        self.runtime.scroll_to_message(message_id, options)
    }

    pub fn mode(&self) -> MessageScrollerMode {
        self.runtime.state.read().mode()
    }

    pub fn scrollable(&self) -> MessageScrollerScrollable {
        self.runtime.scrollable()
    }

    pub fn visibility(&self) -> MessageScrollerVisibilityState {
        self.runtime.visibility()
    }

    pub fn spacer_height(&self) -> f64 {
        self.runtime.state.read().spacer_height()
    }

    pub fn is_autoscrolling(&self) -> bool {
        self.runtime.state.read().is_autoscrolling()
    }

    pub fn is_pending_default_scroll(&self) -> bool {
        self.runtime.state.read().is_pending_default_scroll()
    }

    pub fn update_metrics(&self, viewport: ViewportMetrics, items: Vec<ItemGeometry>) {
        self.runtime.update_metrics(viewport, items);
    }

    pub fn runtime(&self) -> MessageScrollerRuntime {
        self.runtime
    }
}

/// Context shared across [`super::MessageScrollerProvider`] / [`super::MessageScrollerRoot`]
/// and descendant or sibling controls.
#[derive(Clone, Copy, PartialEq)]
pub struct MessageScrollerContext {
    pub runtime: MessageScrollerRuntime,
}

pub fn use_message_scroller_runtime() -> MessageScrollerRuntime {
    use_hook(MessageScrollerRuntime::new)
}

pub fn use_message_scroller_context() -> MessageScrollerContext {
    use_context::<MessageScrollerContext>()
}

pub fn try_use_message_scroller_context() -> Option<MessageScrollerContext> {
    try_consume_context::<MessageScrollerContext>()
}

/// Returns an imperative [`MessageScrollerHandle`] for the enclosing scroller.
pub fn use_message_scroller() -> MessageScrollerHandle {
    use_message_scroller_context().runtime.handle()
}

/// Subscribes to the enclosing scroller's [`MessageScrollerScrollable`] edge state.
pub fn use_message_scroller_scrollable() -> MessageScrollerScrollable {
    use_message_scroller_context().runtime.scrollable()
}

/// Subscribes to the enclosing scroller's [`MessageScrollerVisibilityState`].
pub fn use_message_scroller_visibility() -> MessageScrollerVisibilityState {
    use_message_scroller_context().runtime.visibility()
}
