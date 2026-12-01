use std::collections::BTreeMap;

use dioxus::prelude::*;
use ui_sdk::questionnaire::{
    QuestionnaireAnswerTarget, QuestionnaireChoiceDefinition, QuestionnaireFocusTarget,
    QuestionnaireInputType, QuestionnaireItemDefinition, QuestionnaireItemStatus,
    QuestionnaireKeyIntent, QuestionnaireKeyOutcome, QuestionnaireRelationships,
    QuestionnaireRootState, QuestionnaireShortcutMode, QuestionnaireState,
    QuestionnaireSubmitOutcome,
};

use crate::foundation::{
    browser::focus::focus_element_by_id,
    shared::ScopeHandle,
    state::sync_signal,
};

/// Payload emitted by [`super::QuestionnaireRootProps::on_value_change`] whenever
/// an item's selected choices or free-text input changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireValueChange {
    pub item: String,
    pub choices: Vec<String>,
    pub input: String,
}

/// Snapshot of a single item's answer included in [`QuestionnaireSubmitData`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireItemValue {
    pub choices: Vec<String>,
    pub input: String,
    pub status: QuestionnaireItemStatus,
}

/// Payload emitted by [`super::QuestionnaireRootProps::on_submit`] when all
/// enabled items pass validation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireSubmitData {
    pub values: BTreeMap<String, QuestionnaireItemValue>,
}

/// Shared Dioxus runtime owning [`QuestionnaireState`] and deterministic
/// [`QuestionnaireRelationships`].
#[derive(Clone, Copy, PartialEq)]
pub struct QuestionnaireRuntime {
    pub state: Signal<QuestionnaireState>,
    pub relationships: Signal<QuestionnaireRelationships>,
    explicit_items: Signal<Option<Vec<QuestionnaireItemDefinition>>>,
    dynamic_items: Signal<Vec<QuestionnaireItemDefinition>>,
    shortcuts: Signal<Option<QuestionnaireShortcutMode>>,
    default_item: Signal<Option<String>>,
    controlled_item: Signal<Option<String>>,
    no_validate: Signal<bool>,
    focused_target: Signal<Option<QuestionnaireAnswerTarget>>,
    focused_is_text_entry: Signal<bool>,
    focused_is_radio: Signal<bool>,
    focused_input_type: Signal<Option<QuestionnaireInputType>>,
    pub(crate) on_item_change: CopyValue<Option<EventHandler<String>>>,
    pub(crate) on_value_change: CopyValue<Option<EventHandler<QuestionnaireValueChange>>>,
    pub(crate) on_submit: CopyValue<Option<EventHandler<QuestionnaireSubmitData>>>,
    pub(crate) on_skip: CopyValue<Option<EventHandler<String>>>,
    pub(crate) on_reset: CopyValue<Option<EventHandler<()>>>,
}

impl QuestionnaireRuntime {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        root_scope_id: String,
        items: Option<Vec<QuestionnaireItemDefinition>>,
        shortcuts: Option<QuestionnaireShortcutMode>,
        default_item: Option<String>,
        controlled_item: Option<String>,
        no_validate: bool,
        on_item_change: Option<EventHandler<String>>,
        on_value_change: Option<EventHandler<QuestionnaireValueChange>>,
        on_submit: Option<EventHandler<QuestionnaireSubmitData>>,
        on_skip: Option<EventHandler<String>>,
        on_reset: Option<EventHandler<()>>,
    ) -> Self {
        let scope = ScopeHandle::root("questionnaire").child(root_scope_id);
        let rels = QuestionnaireRelationships::new(scope);
        let initial_defs = items.clone().unwrap_or_default();
        let initial_state = QuestionnaireState::new(initial_defs)
            .with_shortcuts(shortcuts)
            .with_default_item(default_item.clone())
            .with_controlled_item(controlled_item.clone())
            .with_no_validate(no_validate);

        Self {
            state: Signal::new(initial_state),
            relationships: Signal::new(rels),
            explicit_items: Signal::new(items),
            dynamic_items: Signal::new(Vec::new()),
            shortcuts: Signal::new(shortcuts),
            default_item: Signal::new(default_item),
            controlled_item: Signal::new(controlled_item),
            no_validate: Signal::new(no_validate),
            focused_target: Signal::new(None),
            focused_is_text_entry: Signal::new(false),
            focused_is_radio: Signal::new(false),
            focused_input_type: Signal::new(None),
            on_item_change: CopyValue::new(on_item_change),
            on_value_change: CopyValue::new(on_value_change),
            on_submit: CopyValue::new(on_submit),
            on_skip: CopyValue::new(on_skip),
            on_reset: CopyValue::new(on_reset),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sync_props(
        &mut self,
        items: Option<Vec<QuestionnaireItemDefinition>>,
        shortcuts: Option<QuestionnaireShortcutMode>,
        default_item: Option<String>,
        controlled_item: Option<String>,
        no_validate: bool,
        on_item_change: Option<EventHandler<String>>,
        on_value_change: Option<EventHandler<QuestionnaireValueChange>>,
        on_submit: Option<EventHandler<QuestionnaireSubmitData>>,
        on_skip: Option<EventHandler<String>>,
        on_reset: Option<EventHandler<()>>,
    ) {
        self.on_item_change.set(on_item_change);
        self.on_value_change.set(on_value_change);
        self.on_submit.set(on_submit);
        self.on_skip.set(on_skip);
        self.on_reset.set(on_reset);

        let items_changed = *self.explicit_items.peek() != items;
        let shortcuts_changed = *self.shortcuts.peek() != shortcuts;
        let default_changed = *self.default_item.peek() != default_item;
        let controlled_changed = *self.controlled_item.peek() != controlled_item;
        let novalidate_changed = *self.no_validate.peek() != no_validate;

        sync_signal(&mut self.explicit_items, items);
        sync_signal(&mut self.shortcuts, shortcuts);
        sync_signal(&mut self.default_item, default_item);
        sync_signal(&mut self.controlled_item, controlled_item.clone());
        sync_signal(&mut self.no_validate, no_validate);

        if items_changed || shortcuts_changed || default_changed || novalidate_changed {
            let defs = self.current_definitions();
            self.rebuild_state_preserving_answers(defs);
        } else if controlled_changed {
            self.state.write().set_controlled_item(controlled_item);
        }
    }

    fn current_definitions(&self) -> Vec<QuestionnaireItemDefinition> {
        self.explicit_items
            .peek()
            .clone()
            .unwrap_or_else(|| self.dynamic_items.peek().clone())
    }

    /// Registers or updates a dynamically mounted [`super::QuestionnaireItem`]
    /// when `items` was not explicitly supplied on [`super::QuestionnaireRoot`].
    pub(crate) fn register_item(
        &self,
        name: &str,
        disabled: bool,
        required: bool,
        multiple: bool,
    ) {
        if self.explicit_items.peek().is_some() {
            return;
        }
        let mut dyn_sig = self.dynamic_items;
        let changed = {
            let list = dyn_sig.peek();
            match list.iter().find(|it| it.name == name) {
                Some(existing) => {
                    existing.disabled != disabled
                        || existing.required != required
                        || existing.multiple != multiple
                }
                None => true,
            }
        };
        if !changed {
            return;
        }
        let defs = {
            let mut list = dyn_sig.write();
            if let Some(existing) = list.iter_mut().find(|it| it.name == name) {
                existing.disabled = disabled;
                existing.required = required;
                existing.multiple = multiple;
            } else {
                list.push(
                    QuestionnaireItemDefinition::new(name)
                        .with_disabled(disabled)
                        .with_required(required)
                        .with_multiple(multiple),
                );
            }
            list.clone()
        };
        self.rebuild_state_preserving_answers(defs);
    }

    /// Registers or updates a dynamically mounted [`super::QuestionnaireChoice`].
    pub(crate) fn register_choice(&self, item_name: &str, value: &str, disabled: bool) {
        if self.explicit_items.peek().is_some() {
            return;
        }
        let mut dyn_sig = self.dynamic_items;
        let changed = {
            let list = dyn_sig.peek();
            match list.iter().find(|it| it.name == item_name) {
                Some(item) => match item.choices.iter().find(|c| c.value == value) {
                    Some(choice) => choice.disabled != disabled,
                    None => true,
                },
                None => true,
            }
        };
        if !changed {
            return;
        }
        let defs = {
            let mut list = dyn_sig.write();
            let item = if let Some(existing) = list.iter_mut().find(|it| it.name == item_name) {
                existing
            } else {
                list.push(QuestionnaireItemDefinition::new(item_name));
                list.last_mut().expect("just pushed item")
            };
            if let Some(existing_choice) = item.choices.iter_mut().find(|c| c.value == value) {
                existing_choice.disabled = disabled;
            } else {
                item.choices
                    .push(QuestionnaireChoiceDefinition::new(value).with_disabled(disabled));
            }
            list.clone()
        };
        self.rebuild_state_preserving_answers(defs);
    }

    /// Marks `has_input = true` on a dynamically mounted item.
    pub(crate) fn register_input(&self, item_name: &str) {
        if self.explicit_items.peek().is_some() {
            return;
        }
        let mut dyn_sig = self.dynamic_items;
        let changed = {
            let list = dyn_sig.peek();
            match list.iter().find(|it| it.name == item_name) {
                Some(item) => !item.has_input,
                None => true,
            }
        };
        if !changed {
            return;
        }
        let defs = {
            let mut list = dyn_sig.write();
            if let Some(existing) = list.iter_mut().find(|it| it.name == item_name) {
                existing.has_input = true;
            } else {
                list.push(QuestionnaireItemDefinition::new(item_name).with_has_input(true));
            }
            list.clone()
        };
        self.rebuild_state_preserving_answers(defs);
    }

    pub(crate) fn set_item_defaults(
        &self,
        item_name: &str,
        default_choices: Vec<String>,
        default_input: String,
    ) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_defaults(item_name, default_choices, default_input);
        }
    }

    pub(crate) fn set_item_externally_invalid(&self, item_name: &str, invalid: bool) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_externally_invalid(item_name, invalid);
        }
    }

    pub(crate) fn set_item_has_description(&self, item_name: &str, has_description: bool) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_has_description(item_name, has_description);
        }
    }

    pub(crate) fn set_item_has_error(&self, item_name: &str, has_error: bool) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_has_error(item_name, has_error);
        }
    }

    fn rebuild_state_preserving_answers(&self, defs: Vec<QuestionnaireItemDefinition>) {
        let shortcuts = *self.shortcuts.peek();
        let default_item = self.default_item.peek().clone();
        let controlled_item = self.controlled_item.peek().clone();
        let no_validate = *self.no_validate.peek();

        let (prev_active, prev_answers): (Option<String>, Vec<(String, Vec<String>, String)>) = {
            let prev = self.state.peek();
            let active = prev.active_item_name().map(str::to_string);
            let answers = defs
                .iter()
                .map(|d| {
                    let choices = prev
                        .selected_choices(&d.name)
                        .map(|slice| slice.to_vec())
                        .unwrap_or_default();
                    let input = prev.input_value(&d.name).unwrap_or_default().to_string();
                    (d.name.clone(), choices, input)
                })
                .collect();
            (active, answers)
        };

        let preferred_active = prev_active.or(default_item);
        let mut next = QuestionnaireState::new(defs)
            .with_shortcuts(shortcuts)
            .with_default_item(preferred_active)
            .with_controlled_item(controlled_item)
            .with_no_validate(no_validate);

        for (name, choices, input) in prev_answers {
            for choice in choices {
                next.select_choice(&name, &choice, true);
            }
            if !input.is_empty() {
                next.set_input_value(&name, input);
            }
        }

        let mut state_sig = self.state;
        state_sig.set(next);
    }

    pub(crate) fn record_focus(
        &self,
        target: Option<QuestionnaireAnswerTarget>,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) {
        let mut ft = self.focused_target;
        ft.set(target);
        let mut te = self.focused_is_text_entry;
        te.set(is_text_entry);
        let mut rad = self.focused_is_radio;
        rad.set(is_radio);
        let mut it = self.focused_input_type;
        it.set(input_type);
    }

    pub fn select_choice(&self, item_name: &str, choice_value: &str, checked: bool) -> bool {
        let mut state_sig = self.state;
        let accepted = state_sig
            .write()
            .select_choice(item_name, choice_value, checked);
        if accepted {
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub fn toggle_choice(&self, item_name: &str, choice_value: &str) -> bool {
        let mut state_sig = self.state;
        let accepted = state_sig.write().toggle_choice(item_name, choice_value);
        if accepted {
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub fn set_input_value(&self, item_name: &str, value: impl Into<String>) -> bool {
        let mut state_sig = self.state;
        let accepted = state_sig.write().set_input_value(item_name, value);
        if accepted {
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub fn go_previous(&self) -> Option<String> {
        let mut state_sig = self.state;
        let next = state_sig.write().go_previous();
        if let Some(ref item_name) = next {
            self.emit_item_change(item_name);
            self.flush_pending_focus();
        }
        next
    }

    pub fn go_next(&self) -> QuestionnaireKeyOutcome {
        let mut state_sig = self.state;
        let outcome = state_sig.write().go_next();
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn skip_current(&self) -> QuestionnaireKeyOutcome {
        let active_before = self.state.peek().active_item_name().map(str::to_string);
        let mut state_sig = self.state;
        let outcome = state_sig.write().skip_current();
        if !matches!(outcome, QuestionnaireKeyOutcome::Ignored)
            && let Some(skipped_name) = active_before
            && let Ok(cb_opt) = self.on_skip.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(skipped_name);
        }
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn confirm_current(&self) -> QuestionnaireKeyOutcome {
        let mut state_sig = self.state;
        let outcome = state_sig.write().confirm_current();
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn submit(&self) -> QuestionnaireSubmitOutcome {
        let mut state_sig = self.state;
        let outcome = state_sig.write().validate_all_and_submit();
        match &outcome {
            QuestionnaireSubmitOutcome::Valid => {
                let data = self.collect_submit_data();
                if let Ok(cb_opt) = self.on_submit.try_read()
                    && let Some(cb) = *cb_opt
                {
                    cb.call(data);
                }
            }
            QuestionnaireSubmitOutcome::Invalid { first_invalid_item } => {
                self.emit_item_change(first_invalid_item);
                self.flush_pending_focus();
            }
        }
        outcome
    }

    pub fn reset(&self) {
        let mut state_sig = self.state;
        state_sig.write().reset();
        if let Some(active) = state_sig.peek().active_item_name().map(str::to_string) {
            self.emit_item_change(&active);
        }
        if let Ok(cb_opt) = self.on_reset.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(());
        }
        self.flush_pending_focus();
    }

    pub fn handle_key_intent(&self, intent: QuestionnaireKeyIntent) -> QuestionnaireKeyOutcome {
        let focused = self.focused_target.peek().clone();
        let is_text = *self.focused_is_text_entry.peek();
        let is_radio = *self.focused_is_radio.peek();
        let input_type = *self.focused_input_type.peek();

        let mut state_sig = self.state;
        let outcome = state_sig.write().resolve_key_intent(
            intent,
            focused.as_ref(),
            is_text,
            is_radio,
            input_type,
        );
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn active_item_name(&self) -> Option<String> {
        self.state.read().active_item_name().map(str::to_string)
    }

    pub fn root_state(&self) -> QuestionnaireRootState {
        self.state.read().root_state()
    }

    pub fn input_value(&self, item_name: &str) -> String {
        self.state
            .read()
            .input_value(item_name)
            .unwrap_or_default()
            .to_string()
    }

    pub fn selected_choices(&self, item_name: &str) -> Vec<String> {
        self.state
            .read()
            .selected_choices(item_name)
            .map(|s| s.to_vec())
            .unwrap_or_default()
    }

    pub fn collect_submit_data(&self) -> QuestionnaireSubmitData {
        let state = self.state.peek();
        let mut values = BTreeMap::new();
        for def in state.collection().items() {
            if def.disabled {
                continue;
            }
            let status = state
                .item_state(&def.name)
                .map(|s| s.status)
                .unwrap_or(QuestionnaireItemStatus::Unanswered);
            let choices = state
                .selected_choices(&def.name)
                .map(|s| s.to_vec())
                .unwrap_or_default();
            let input = state.input_value(&def.name).unwrap_or_default().to_string();
            values.insert(
                def.name.clone(),
                QuestionnaireItemValue {
                    choices,
                    input,
                    status,
                },
            );
        }
        QuestionnaireSubmitData { values }
    }

    fn apply_outcome(&self, outcome: &QuestionnaireKeyOutcome) {
        match outcome {
            QuestionnaireKeyOutcome::Ignored | QuestionnaireKeyOutcome::Consumed => {}
            QuestionnaireKeyOutcome::ActivatedChoice { item_name, .. } => {
                self.emit_value_change(item_name);
                self.flush_pending_focus();
            }
            QuestionnaireKeyOutcome::MoveAnswerFocus {
                item_name,
                target,
                select_radio,
            } => {
                let rels = self.relationships.peek().clone();
                match target {
                    QuestionnaireAnswerTarget::Choice(val) => {
                        let id = rels.choice_input_id(item_name, val);
                        focus_element_by_id(&id);
                        self.record_focus(
                            Some(QuestionnaireAnswerTarget::Choice(val.clone())),
                            false,
                            *select_radio,
                            None,
                        );
                    }
                    QuestionnaireAnswerTarget::Input => {
                        let id = rels.text_input_id(item_name);
                        focus_element_by_id(&id);
                        self.record_focus(
                            Some(QuestionnaireAnswerTarget::Input),
                            true,
                            false,
                            None,
                        );
                    }
                }
                if *select_radio {
                    self.emit_value_change(item_name);
                }
            }
            QuestionnaireKeyOutcome::Navigated { item_name } => {
                self.emit_item_change(item_name);
                self.flush_pending_focus();
            }
            QuestionnaireKeyOutcome::SubmitRequested => {
                self.submit();
            }
            QuestionnaireKeyOutcome::FocusInvalid { .. } => {
                self.flush_pending_focus();
            }
        }
    }

    fn emit_item_change(&self, item_name: &str) {
        if let Ok(cb_opt) = self.on_item_change.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(item_name.to_string());
        }
    }

    fn emit_value_change(&self, item_name: &str) {
        let payload = {
            let state = self.state.peek();
            QuestionnaireValueChange {
                item: item_name.to_string(),
                choices: state
                    .selected_choices(item_name)
                    .map(|s| s.to_vec())
                    .unwrap_or_default(),
                input: state.input_value(item_name).unwrap_or_default().to_string(),
            }
        };
        if let Ok(cb_opt) = self.on_value_change.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(payload);
        }
    }

    fn flush_pending_focus(&self) {
        let mut state_sig = self.state;
        let pending = match state_sig.try_write() {
            Ok(mut s) => s.take_pending_focus(),
            Err(_) => None,
        };
        let Some(target) = pending else {
            return;
        };
        let rels = self.relationships.peek().clone();
        match target {
            QuestionnaireFocusTarget::Item(item_name) => {
                focus_element_by_id(&rels.item_id(&item_name));
            }
            QuestionnaireFocusTarget::Invalid(item_name) => {
                let first_target = {
                    let s = state_sig.peek();
                    s.collection().item_by_name(&item_name).and_then(|def| {
                        if let Some(choice) = def.choices.iter().find(|c| !c.disabled) {
                            Some(rels.choice_input_id(&item_name, &choice.value))
                        } else if def.has_input {
                            Some(rels.text_input_id(&item_name))
                        } else {
                            None
                        }
                    })
                };
                focus_element_by_id(
                    first_target
                        .as_deref()
                        .unwrap_or(&rels.item_id(&item_name)),
                );
            }
            QuestionnaireFocusTarget::Choice {
                item_name,
                choice_value,
            } => {
                focus_element_by_id(&rels.choice_input_id(&item_name, &choice_value));
            }
            QuestionnaireFocusTarget::Input { item_name } => {
                focus_element_by_id(&rels.text_input_id(&item_name));
            }
        }
    }
}

/// Context provided by [`super::QuestionnaireRoot`].
#[derive(Clone, Copy, PartialEq)]
pub struct QuestionnaireContext {
    pub runtime: QuestionnaireRuntime,
}

/// Context provided by [`super::QuestionnaireItem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireItemContext {
    pub name: String,
}

/// Context provided by [`super::QuestionnaireChoice`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireChoiceContext {
    pub value: String,
}

pub fn use_questionnaire_context() -> QuestionnaireContext {
    use_context::<QuestionnaireContext>()
}

pub fn try_use_questionnaire_context() -> Option<QuestionnaireContext> {
    try_consume_context::<QuestionnaireContext>()
}

/// Returns the enclosing [`QuestionnaireRuntime`] handle for consumers.
pub fn use_questionnaire() -> QuestionnaireRuntime {
    use_questionnaire_context().runtime
}

pub fn use_questionnaire_item_context() -> QuestionnaireItemContext {
    use_context::<QuestionnaireItemContext>()
}

pub fn use_questionnaire_choice_context() -> QuestionnaireChoiceContext {
    use_context::<QuestionnaireChoiceContext>()
}
