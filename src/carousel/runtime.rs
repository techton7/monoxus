use dioxus::prelude::*;
use ui_sdk::carousel::{
    CarouselAction, CarouselChangeReason, CarouselContentAttrs, CarouselIndicatorAttrs,
    CarouselIndicatorGroupAttrs, CarouselItemAttrs, CarouselKeyIntent, CarouselOptions,
    CarouselOrientation, CarouselRelationships, CarouselRootAttrs, CarouselState,
    CarouselStepAttrs, CarouselTransition, CarouselViewportAttrs,
};

use crate::foundation::shared::{Direction, ScopeHandle};

/// Minimum pointer displacement along the carousel axis (in CSS pixels)
/// required to trigger a swipe step on pointer release.
const SWIPE_THRESHOLD_PX: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct CarouselRuntimeState {
    pub state: CarouselState,
    pub relationships: CarouselRelationships,
    pub registered_slides: Vec<u64>,
    pub next_slide_token: u64,
    pub manual_slide_count: Option<usize>,
    pub pending_start_index: Option<usize>,
    pub autoplay_pending_activation: bool,
    pub jump_transition: bool,
    pub pointer_down_origin: Option<(f64, f64)>,
}

impl CarouselRuntimeState {
    pub fn new(
        scope: ScopeHandle,
        options: CarouselOptions,
        manual_slide_count: Option<usize>,
    ) -> Self {
        let initial_count = manual_slide_count.unwrap_or(0);
        let state = CarouselState::new(initial_count, options);
        let pending_start_index =
            (initial_count == 0 && options.start_index > 0).then_some(options.start_index);
        let autoplay_pending_activation = initial_count <= 1 && options.autoplay && !options.disabled;
        Self {
            state,
            relationships: CarouselRelationships::new(scope),
            registered_slides: Vec::new(),
            next_slide_token: 1,
            manual_slide_count,
            pending_start_index,
            autoplay_pending_activation,
            jump_transition: false,
            pointer_down_origin: None,
        }
    }

    fn effective_slide_count(&self) -> usize {
        self.manual_slide_count
            .unwrap_or(self.registered_slides.len())
    }

    fn reconcile_slide_count(&mut self) -> CarouselTransition {
        let count = self.effective_slide_count();
        let transition = self.state.set_slide_count(count);
        let snap_count = self.state.snap_count();

        if let Some(start_index) = self.pending_start_index
            && snap_count > 0
        {
            let clamped = start_index.min(snap_count - 1);
            self.state.active_index = clamped;
            if snap_count > start_index {
                self.pending_start_index = None;
            }
        }

        if self.autoplay_pending_activation
            && snap_count > 1
            && self.state.options.autoplay
            && !self.state.options.disabled
        {
            self.state.playing = true;
            self.autoplay_pending_activation = false;
        }

        transition
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct CarouselApi {
    state: Signal<CarouselRuntimeState>,
    on_select: CopyValue<Option<EventHandler<usize>>>,
}

impl CarouselApi {
    fn emit_if_changed(&self, transition: CarouselTransition) {
        if transition.changed
            && let Ok(slot) = self.on_select.try_read()
            && let Some(handler) = *slot
        {
            handler.call(transition.active_index);
        }
    }

    fn apply_navigation(&self, action: CarouselAction, jump: bool) -> CarouselTransition {
        let mut sig = self.state;
        let transition = {
            let Ok(mut guard) = sig.try_write() else {
                return CarouselTransition {
                    changed: false,
                    previous_index: 0,
                    active_index: 0,
                    reason: None,
                    playing_changed: false,
                };
            };
            guard.pending_start_index = None;
            guard.autoplay_pending_activation = false;
            guard.jump_transition = jump;
            guard.state.apply(action)
        };
        self.emit_if_changed(transition);
        transition
    }

    pub fn scroll_prev(&self) {
        let _ = self.scroll_prev_with_reason(CarouselChangeReason::PreviousPress);
    }

    pub fn scroll_prev_with_reason(&self, reason: CarouselChangeReason) -> CarouselTransition {
        self.apply_navigation(CarouselAction::ScrollPrev { reason }, false)
    }

    pub fn scroll_next(&self) {
        let _ = self.scroll_next_with_reason(CarouselChangeReason::NextPress);
    }

    pub fn scroll_next_with_reason(&self, reason: CarouselChangeReason) -> CarouselTransition {
        self.apply_navigation(CarouselAction::ScrollNext { reason }, false)
    }

    pub fn scroll_to(&self, index: usize, jump: bool) {
        let _ = self.scroll_to_with_reason(index, jump, CarouselChangeReason::Imperative);
    }

    pub fn scroll_to_with_reason(
        &self,
        index: usize,
        jump: bool,
        reason: CarouselChangeReason,
    ) -> CarouselTransition {
        self.apply_navigation(CarouselAction::ScrollTo { index, reason }, jump)
    }

    pub fn handle_key_intent(&self, intent: CarouselKeyIntent) -> CarouselTransition {
        self.apply_navigation(CarouselAction::KeyDown { intent }, false)
    }

    pub fn handle_key(&self, key: &str) -> CarouselTransition {
        let (orientation, direction) = {
            let guard = self.state.peek();
            (guard.state.orientation(), guard.state.direction())
        };
        match CarouselKeyIntent::from_key(key, orientation, direction) {
            Some(intent) => self.handle_key_intent(intent),
            None => {
                let active_index = self.state.peek().state.active_index();
                CarouselTransition {
                    changed: false,
                    previous_index: active_index,
                    active_index,
                    reason: None,
                    playing_changed: false,
                }
            }
        }
    }

    pub fn can_scroll_prev(&self) -> bool {
        self.state.read().state.can_scroll_prev()
    }

    pub fn can_scroll_next(&self) -> bool {
        self.state.read().state.can_scroll_next()
    }

    pub fn selected_scroll_snap(&self) -> usize {
        self.state.read().state.selected_scroll_snap()
    }

    pub fn active_index(&self) -> usize {
        self.selected_scroll_snap()
    }

    pub fn scroll_snap_list(&self) -> Vec<f64> {
        self.state.read().state.scroll_snap_list()
    }

    pub fn slide_count(&self) -> usize {
        self.state.read().state.slide_count()
    }

    pub fn snap_count(&self) -> usize {
        self.state.read().state.snap_count()
    }

    pub fn orientation(&self) -> CarouselOrientation {
        self.state.read().state.orientation()
    }

    pub fn direction(&self) -> Direction {
        self.state.read().state.direction()
    }

    pub fn options(&self) -> CarouselOptions {
        *self.state.read().state.options()
    }

    pub fn progress(&self) -> f64 {
        self.state.read().state.progress()
    }

    pub fn track_translate_percent(&self) -> (f64, f64) {
        self.state.read().state.track_translate_percent()
    }

    pub fn track_transform_css(&self) -> String {
        self.state.read().state.track_transform_css()
    }

    pub fn is_jump_transition(&self) -> bool {
        self.state.read().jump_transition
    }

    pub fn is_playing(&self) -> bool {
        self.state.read().state.is_playing()
    }

    pub fn is_paused(&self) -> bool {
        self.state.read().state.is_paused()
    }

    pub fn is_dragging(&self) -> bool {
        self.state.read().state.is_dragging()
    }

    pub fn is_disabled(&self) -> bool {
        self.state.read().state.is_disabled()
    }

    pub fn is_slide_active(&self, slide_index: usize) -> bool {
        self.state.read().state.is_slide_active(slide_index)
    }

    pub fn set_playing(&self, playing: bool) -> CarouselTransition {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.autoplay_pending_activation = false;
            guard.state.set_playing(playing)
        } else {
            CarouselTransition {
                changed: false,
                previous_index: 0,
                active_index: 0,
                reason: None,
                playing_changed: false,
            }
        }
    }

    pub fn toggle_playing(&self) -> CarouselTransition {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.autoplay_pending_activation = false;
            guard.state.toggle_playing()
        } else {
            CarouselTransition {
                changed: false,
                previous_index: 0,
                active_index: 0,
                reason: None,
                playing_changed: false,
            }
        }
    }

    pub fn set_paused(&self, paused: bool) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.set_paused(paused);
        }
    }

    pub fn set_dragging(&self, dragging: bool) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.state.set_dragging(dragging);
        }
    }

    pub fn relationships(&self) -> CarouselRelationships {
        self.state.read().relationships.clone()
    }

    pub fn root_attrs(&self) -> CarouselRootAttrs {
        let guard = self.state.read();
        guard.state.root_attrs(&guard.relationships)
    }

    pub fn viewport_attrs(&self) -> CarouselViewportAttrs {
        let guard = self.state.read();
        guard.state.viewport_attrs(&guard.relationships)
    }

    pub fn content_attrs(&self) -> CarouselContentAttrs {
        let guard = self.state.read();
        guard.state.content_attrs(&guard.relationships)
    }

    pub fn item_attrs(&self, index: usize, in_view: bool) -> CarouselItemAttrs {
        let guard = self.state.read();
        guard.state.item_attrs(&guard.relationships, index, in_view)
    }

    pub fn previous_attrs(&self) -> CarouselStepAttrs {
        let guard = self.state.read();
        guard.state.previous_attrs(&guard.relationships)
    }

    pub fn next_attrs(&self) -> CarouselStepAttrs {
        let guard = self.state.read();
        guard.state.next_attrs(&guard.relationships)
    }

    pub fn indicator_group_attrs(&self) -> CarouselIndicatorGroupAttrs {
        let guard = self.state.read();
        guard.state.indicator_group_attrs(&guard.relationships)
    }

    pub fn indicator_attrs(&self, index: usize) -> CarouselIndicatorAttrs {
        let guard = self.state.read();
        guard.state.indicator_attrs(&guard.relationships, index)
    }

    pub(crate) fn sync_on_select(&self, on_select: Option<EventHandler<usize>>) {
        let mut slot = self.on_select;
        slot.set(on_select);
    }

    pub(crate) fn sync_options(&self, options: CarouselOptions) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| *guard.state.options() == options)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            let _ = guard.state.set_options(options);
        }
    }

    pub(crate) fn sync_manual_slide_count(&self, manual_slide_count: Option<usize>) {
        if self
            .state
            .try_peek()
            .is_ok_and(|guard| guard.manual_slide_count == manual_slide_count)
        {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.manual_slide_count = manual_slide_count;
            let _ = guard.reconcile_slide_count();
        }
    }

    pub(crate) fn register_slide(&self) -> u64 {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            let token = guard.next_slide_token;
            guard.next_slide_token = guard.next_slide_token.saturating_add(1);
            guard.registered_slides.push(token);
            let _ = guard.reconcile_slide_count();
            token
        } else {
            0
        }
    }

    pub(crate) fn unregister_slide(&self, token: u64) {
        if token == 0 {
            return;
        }
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            let before = guard.registered_slides.len();
            guard.registered_slides.retain(|&t| t != token);
            if guard.registered_slides.len() != before {
                let _ = guard.reconcile_slide_count();
            }
        }
    }

    pub(crate) fn slide_index_for_token(&self, token: u64) -> Option<usize> {
        self.state
            .read()
            .registered_slides
            .iter()
            .position(|&t| t == token)
    }

    pub(crate) fn begin_pointer_drag(&self, x: f64, y: f64) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            if guard.state.is_disabled() || !guard.state.options().drag {
                return;
            }
            guard.pointer_down_origin = Some((x, y));
            guard.state.set_dragging(true);
        }
    }

    pub(crate) fn end_pointer_drag(&self, x: f64, y: f64) -> CarouselTransition {
        let (origin, orientation, direction, active_index) = {
            let mut sig = self.state;
            let Ok(mut guard) = sig.try_write() else {
                return CarouselTransition {
                    changed: false,
                    previous_index: 0,
                    active_index: 0,
                    reason: None,
                    playing_changed: false,
                };
            };
            let origin = guard.pointer_down_origin.take();
            guard.state.set_dragging(false);
            (
                origin,
                guard.state.orientation(),
                guard.state.direction(),
                guard.state.active_index(),
            )
        };

        let Some((start_x, start_y)) = origin else {
            return CarouselTransition {
                changed: false,
                previous_index: active_index,
                active_index,
                reason: None,
                playing_changed: false,
            };
        };

        let step = match orientation {
            CarouselOrientation::Horizontal => {
                let dx = x - start_x;
                match direction {
                    Direction::Ltr => {
                        if dx <= -SWIPE_THRESHOLD_PX {
                            Some(1isize)
                        } else if dx >= SWIPE_THRESHOLD_PX {
                            Some(-1isize)
                        } else {
                            None
                        }
                    }
                    Direction::Rtl => {
                        if dx >= SWIPE_THRESHOLD_PX {
                            Some(1isize)
                        } else if dx <= -SWIPE_THRESHOLD_PX {
                            Some(-1isize)
                        } else {
                            None
                        }
                    }
                }
            }
            CarouselOrientation::Vertical => {
                let dy = y - start_y;
                if dy <= -SWIPE_THRESHOLD_PX {
                    Some(1isize)
                } else if dy >= SWIPE_THRESHOLD_PX {
                    Some(-1isize)
                } else {
                    None
                }
            }
        };

        match step {
            Some(1) => self.scroll_next_with_reason(CarouselChangeReason::Swipe),
            Some(-1) => self.scroll_prev_with_reason(CarouselChangeReason::Swipe),
            _ => CarouselTransition {
                changed: false,
                previous_index: active_index,
                active_index,
                reason: None,
                playing_changed: false,
            },
        }
    }

    pub(crate) fn cancel_pointer_drag(&self) {
        let mut sig = self.state;
        if let Ok(mut guard) = sig.try_write() {
            guard.pointer_down_origin = None;
            guard.state.set_dragging(false);
        }
    }
}

pub fn use_carousel_runtime(
    scope: ScopeHandle,
    options: CarouselOptions,
    manual_slide_count: Option<usize>,
    on_select: Option<EventHandler<usize>>,
) -> CarouselApi {
    let state = use_signal(|| CarouselRuntimeState::new(scope, options, manual_slide_count));
    let on_select_slot = use_hook(|| CopyValue::new(on_select));

    let api = CarouselApi {
        state,
        on_select: on_select_slot,
    };

    api.sync_on_select(on_select);
    api.sync_options(options);
    api.sync_manual_slide_count(manual_slide_count);

    api
}

pub fn use_carousel() -> CarouselApi {
    use_context::<CarouselApi>()
}

pub fn try_use_carousel() -> Option<CarouselApi> {
    try_consume_context::<CarouselApi>()
}
