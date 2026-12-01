use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus::questionnaire::{
    Choice, ChoiceInput, ChoiceLabel, ChoiceShortcut, Choices, Description, Error, Input, Item,
    Next, Previous, Progress, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoiceInput, QuestionnaireChoiceLabel, QuestionnaireChoiceShortcut,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireInputType, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireItemStatus, QuestionnaireKeyIntent, QuestionnaireKeyOutcome, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireRoot, QuestionnaireRuntime,
    QuestionnaireShortcutMode, QuestionnaireSkip, QuestionnaireSubmit, QuestionnaireSubmitData,
    QuestionnaireSubmitOutcome, QuestionnaireTitle, Root, Skip, Submit, Title, use_questionnaire,
};

#[component]
fn AllSixteenPartsAliasedScenario() -> Element {
    rsx! {
        Root {
            id: "q-alias-root",
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            Progress {}
            Item {
                name: "framework",
                required: true,
                Title { "Favorite framework?" }
                Description { "Pick one option." }
                Choices {
                    Choice {
                        value: "dioxus",
                        ChoiceInput {}
                        ChoiceLabel { "Dioxus" }
                        ChoiceShortcut {}
                    }
                    Choice {
                        value: "leptos",
                        ChoiceInput {}
                        ChoiceLabel { "Leptos" }
                        ChoiceShortcut {}
                    }
                }
                Input {
                    r#type: QuestionnaireInputType::Text,
                    placeholder: "Or type another",
                }
                Error {}
            }
            Item {
                name: "notes",
                required: false,
                Title { "Any notes?" }
                Input {
                    r#type: QuestionnaireInputType::Text,
                }
                Error {}
            }
            Previous {}
            Skip {}
            Next {}
            Submit {}
        }
    }
}

#[derive(Props, Clone)]
struct RuntimeProbeProps {
    runtime_slot: Rc<RefCell<Option<QuestionnaireRuntime>>>,
    submitted: Rc<RefCell<Option<QuestionnaireSubmitData>>>,
    skipped_items: Rc<RefCell<Vec<String>>>,
    item_changes: Rc<RefCell<Vec<String>>>,
}

impl PartialEq for RuntimeProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.runtime_slot, &other.runtime_slot)
    }
}

#[component]
fn RuntimeProbe(props: RuntimeProbeProps) -> Element {
    let rt = use_questionnaire();
    *props.runtime_slot.borrow_mut() = Some(rt);
    let root_state = rt.root_state();
    rsx! {
        div {
            "data-current": "{root_state.current}",
            "data-total": "{root_state.total}",
        }
    }
}

#[component]
fn DynamicRegistrationQuestionnaireApp(props: RuntimeProbeProps) -> Element {
    let submitted = Rc::clone(&props.submitted);
    let skipped = Rc::clone(&props.skipped_items);
    let changes = Rc::clone(&props.item_changes);

    rsx! {
        QuestionnaireRoot {
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            on_item_change: move |next_item: String| {
                changes.borrow_mut().push(next_item);
            },
            on_skip: move |skipped_item: String| {
                skipped.borrow_mut().push(skipped_item);
            },
            on_submit: move |data: QuestionnaireSubmitData| {
                *submitted.borrow_mut() = Some(data);
            },
            QuestionnaireProgress {}
            QuestionnaireItem {
                name: "role",
                required: true,
                QuestionnaireTitle { "Your role?" }
                QuestionnaireDescription { "Used to personalize setup." }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "engineer",
                        QuestionnaireChoiceInput {}
                        QuestionnaireChoiceLabel { "Engineer" }
                        QuestionnaireChoiceShortcut {}
                    }
                    QuestionnaireChoice {
                        value: "designer",
                        QuestionnaireChoiceInput {}
                        QuestionnaireChoiceLabel { "Designer" }
                        QuestionnaireChoiceShortcut {}
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireItem {
                name: "feedback",
                required: false,
                QuestionnaireTitle { "Optional feedback" }
                QuestionnaireInput {
                    r#type: QuestionnaireInputType::Text,
                }
                QuestionnaireError {}
            }
            QuestionnairePrevious {}
            QuestionnaireSkip {}
            QuestionnaireNext {}
            QuestionnaireSubmit {}
            RuntimeProbe {
                runtime_slot: props.runtime_slot,
                submitted: props.submitted,
                skipped_items: props.skipped_items,
                item_changes: props.item_changes,
            }
        }
    }
}

#[component]
fn ExplicitItemsQuestionnaireApp(props: RuntimeProbeProps) -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("step1")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("alpha"),
                QuestionnaireChoiceDefinition::new("beta"),
            ]),
        QuestionnaireItemDefinition::new("step2")
            .with_required(false)
            .with_has_input(true),
    ];

    let submitted = Rc::clone(&props.submitted);

    rsx! {
        QuestionnaireRoot {
            items: Some(items),
            shortcuts: Some(QuestionnaireShortcutMode::Numbers),
            on_submit: move |data: QuestionnaireSubmitData| {
                *submitted.borrow_mut() = Some(data);
            },
            QuestionnaireProgress {}
            QuestionnaireItem {
                name: "step1",
                required: true,
                QuestionnaireTitle { "Step 1" }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "alpha",
                        QuestionnaireChoiceInput {}
                        QuestionnaireChoiceLabel { "Alpha" }
                        QuestionnaireChoiceShortcut {}
                    }
                    QuestionnaireChoice {
                        value: "beta",
                        QuestionnaireChoiceInput {}
                        QuestionnaireChoiceLabel { "Beta" }
                        QuestionnaireChoiceShortcut {}
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireItem {
                name: "step2",
                QuestionnaireTitle { "Step 2" }
                QuestionnaireInput {}
                QuestionnaireError {}
            }
            QuestionnairePrevious {}
            QuestionnaireSkip {}
            QuestionnaireNext {}
            QuestionnaireSubmit {}
            RuntimeProbe {
                runtime_slot: props.runtime_slot,
                submitted: props.submitted,
                skipped_items: props.skipped_items,
                item_changes: props.item_changes,
            }
        }
    }
}

#[test]
fn questionnaire_all_16_parts_and_short_aliases_render_cleanly() {
    let mut dom = VirtualDom::new(AllSixteenPartsAliasedScenario);
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[test]
fn questionnaire_dynamic_registration_shortcuts_navigation_and_submit() {
    let runtime_slot = Rc::new(RefCell::new(None));
    let submitted = Rc::new(RefCell::new(None));
    let skipped_items = Rc::new(RefCell::new(Vec::new()));
    let item_changes = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        DynamicRegistrationQuestionnaireApp,
        RuntimeProbeProps {
            runtime_slot: Rc::clone(&runtime_slot),
            submitted: Rc::clone(&submitted),
            skipped_items: Rc::clone(&skipped_items),
            item_changes: Rc::clone(&item_changes),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let rt = runtime_slot
        .borrow()
        .expect("RuntimeProbe should receive QuestionnaireRuntime");

    assert_eq!(rt.root_state().total, 2);
    assert_eq!(rt.root_state().current, 1);
    assert_eq!(rt.active_item_name().as_deref(), Some("role"));

    // Attempting go_next before answering required item focuses invalid.
    let blocked = dom.in_scope(ScopeId::APP, || rt.go_next());
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        blocked,
        QuestionnaireKeyOutcome::FocusInvalid {
            item_name: "role".into(),
        }
    );

    // Letter shortcut 'B' selects the second choice ("designer").
    let shortcut_outcome = dom.in_scope(ScopeId::APP, || {
        rt.handle_key_intent(QuestionnaireKeyIntent::Shortcut('b'))
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        shortcut_outcome,
        QuestionnaireKeyOutcome::ActivatedChoice {
            item_name: "role".into(),
            choice_value: "designer".into(),
        }
    );
    assert_eq!(rt.selected_choices("role"), vec!["designer".to_string()]);

    // ConfirmShortcut (Meta+Enter / Ctrl+Enter) advances to "feedback".
    let confirm_outcome = dom.in_scope(ScopeId::APP, || {
        rt.handle_key_intent(QuestionnaireKeyIntent::ConfirmShortcut)
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        confirm_outcome,
        QuestionnaireKeyOutcome::Navigated {
            item_name: "feedback".into(),
        }
    );
    assert_eq!(rt.active_item_name().as_deref(), Some("feedback"));
    assert_eq!(rt.root_state().current, 2);

    // Skip optional final step triggers SubmitRequested and invokes on_skip + on_submit.
    let skip_outcome = dom.in_scope(ScopeId::APP, || rt.skip_current());
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(skip_outcome, QuestionnaireKeyOutcome::SubmitRequested);
    assert_eq!(*skipped_items.borrow(), vec!["feedback".to_string()]);

    let submit_data = submitted
        .borrow()
        .clone()
        .expect("on_submit should have fired with valid payload");
    assert_eq!(
        submit_data.values.get("role").map(|v| v.status),
        Some(QuestionnaireItemStatus::Answered)
    );
    assert_eq!(
        submit_data.values.get("feedback").map(|v| v.status),
        Some(QuestionnaireItemStatus::Skipped)
    );

    // Reset restores step 1 and clears answers.
    dom.in_scope(ScopeId::APP, || rt.reset());
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(rt.active_item_name().as_deref(), Some("role"));
    assert!(rt.selected_choices("role").is_empty());
}

#[test]
fn questionnaire_explicit_items_and_numeric_shortcuts_flow() {
    let runtime_slot = Rc::new(RefCell::new(None));
    let submitted = Rc::new(RefCell::new(None));
    let skipped_items = Rc::new(RefCell::new(Vec::new()));
    let item_changes = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        ExplicitItemsQuestionnaireApp,
        RuntimeProbeProps {
            runtime_slot: Rc::clone(&runtime_slot),
            submitted: Rc::clone(&submitted),
            skipped_items: Rc::clone(&skipped_items),
            item_changes: Rc::clone(&item_changes),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let rt = runtime_slot
        .borrow()
        .expect("RuntimeProbe should receive QuestionnaireRuntime");

    // Number shortcut '1' selects "alpha".
    let outcome = dom.in_scope(ScopeId::APP, || {
        rt.handle_key_intent(QuestionnaireKeyIntent::Shortcut('1'))
    });
    assert_eq!(
        outcome,
        QuestionnaireKeyOutcome::ActivatedChoice {
            item_name: "step1".into(),
            choice_value: "alpha".into(),
        }
    );

    // Advance to step2, fill input, go previous and back next, then submit.
    dom.in_scope(ScopeId::APP, || {
        let _ = rt.go_next();
        assert!(rt.set_input_value("step2", "Looks great"));
        assert_eq!(rt.go_previous().as_deref(), Some("step1"));
        let _ = rt.go_next();
        assert_eq!(rt.submit(), QuestionnaireSubmitOutcome::Valid);
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let data = submitted.borrow().clone().expect("submit data expected");
    assert_eq!(
        data.values.get("step1").map(|v| v.choices.clone()),
        Some(vec!["alpha".to_string()])
    );
    assert_eq!(
        data.values.get("step2").map(|v| v.input.as_str()),
        Some("Looks great")
    );
}
