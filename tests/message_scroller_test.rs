use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use monoxus::message_scroller::{
    Button, ButtonDirection, Content, DefaultScrollPosition, Item, ItemGeometry,
    MessageScrollerButton, MessageScrollerContent, MessageScrollerHandle, MessageScrollerItem,
    MessageScrollerMode, MessageScrollerProvider, MessageScrollerRoot, MessageScrollerScrollable,
    MessageScrollerState, MessageScrollerViewport, Provider, Root, ScrollAlign, ScrollBehavior,
    ScrollOptions, Viewport, ViewportMetrics, use_message_scroller,
    use_message_scroller_scrollable, use_message_scroller_visibility,
};

#[component]
fn BasicMessageScrollerScenario() -> Element {
    rsx! {
        MessageScrollerRoot {
            id: "ms-basic-root",
            auto_scroll: true,
            default_scroll_position: Some(DefaultScrollPosition::End),
            MessageScrollerViewport {
                id: "ms-basic-viewport",
                MessageScrollerContent {
                    id: "ms-basic-content",
                    MessageScrollerItem {
                        message_id: "m1",
                        scroll_anchor: true,
                        p { "First turn" }
                    }
                    MessageScrollerItem {
                        message_id: "m2",
                        p { "Reply body" }
                    }
                }
            }
            MessageScrollerButton {
                direction: ButtonDirection::End,
                "Jump to latest"
            }
        }
    }
}

#[component]
fn ProviderAndShortAliasesScenario() -> Element {
    rsx! {
        Provider {
            Root {
                auto_scroll: true,
                Viewport {
                    Content {
                        Item {
                            message_id: "a1",
                            scroll_anchor: true,
                            "Hello"
                        }
                    }
                }
            }
            Button {
                direction: ButtonDirection::Start,
                behavior: ScrollBehavior::Instant,
                "Top"
            }
            Button {
                direction: ButtonDirection::End,
                behavior: ScrollBehavior::Smooth,
                "Bottom"
            }
        }
    }
}

#[derive(Props, Clone)]
struct HandleProbeProps {
    slot: Rc<RefCell<Option<MessageScrollerHandle>>>,
    scrollable_log: Rc<RefCell<MessageScrollerScrollable>>,
    visible_ids_log: Rc<RefCell<Vec<String>>>,
}

impl PartialEq for HandleProbeProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.slot, &other.slot)
    }
}

#[component]
fn HandleProbe(props: HandleProbeProps) -> Element {
    let handle = use_message_scroller();
    let scrollable = use_message_scroller_scrollable();
    let visibility = use_message_scroller_visibility();

    *props.slot.borrow_mut() = Some(handle);
    *props.scrollable_log.borrow_mut() = scrollable;
    *props.visible_ids_log.borrow_mut() = visibility.visible_message_ids;

    rsx! {
        div {
            "data-probe-start": "{scrollable.start}",
            "data-probe-end": "{scrollable.end}",
        }
    }
}

#[component]
fn ProviderHandleApp(props: HandleProbeProps) -> Element {
    rsx! {
        MessageScrollerProvider {
            MessageScrollerRoot {
                auto_scroll: true,
                default_scroll_position: Some(DefaultScrollPosition::End),
                MessageScrollerViewport {
                    MessageScrollerContent {
                        MessageScrollerItem {
                            message_id: "m1",
                            scroll_anchor: true,
                            "Message 1"
                        }
                        MessageScrollerItem {
                            message_id: "m2",
                            "Message 2"
                        }
                    }
                }
            }
            // Sibling consumer outside Root sharing Provider context.
            HandleProbe {
                slot: props.slot,
                scrollable_log: props.scrollable_log,
                visible_ids_log: props.visible_ids_log,
            }
            MessageScrollerButton {
                direction: ButtonDirection::End,
                "End"
            }
        }
    }
}

#[test]
fn message_scroller_basic_and_aliases_render_cleanly() {
    let mut basic = VirtualDom::new(BasicMessageScrollerScenario);
    basic.rebuild_in_place();
    basic.render_immediate(&mut dioxus::core::NoOpMutations);

    let mut aliased = VirtualDom::new(ProviderAndShortAliasesScenario);
    aliased.rebuild_in_place();
    aliased.render_immediate(&mut dioxus::core::NoOpMutations);
}

#[test]
fn message_scroller_provider_shares_handle_and_hooks_across_siblings() {
    let slot = Rc::new(RefCell::new(None));
    let scrollable_log = Rc::new(RefCell::new(MessageScrollerScrollable::EMPTY));
    let visible_ids_log = Rc::new(RefCell::new(Vec::new()));

    let mut dom = VirtualDom::new_with_props(
        ProviderHandleApp,
        HandleProbeProps {
            slot: Rc::clone(&slot),
            scrollable_log: Rc::clone(&scrollable_log),
            visible_ids_log: Rc::clone(&visible_ids_log),
        },
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let handle = slot
        .borrow()
        .expect("sibling HandleProbe should receive MessageScrollerHandle from Provider");

    // Feed synthetic overflowing transcript geometry inside VirtualDom scope.
    let viewport = ViewportMetrics::new(0.0, 200.0, 200.0, 600.0, 0.0);
    let items = vec![
        ItemGeometry::new(0.0, 250.0).with_message_id("m1"),
        ItemGeometry::new(250.0, 350.0).with_message_id("m2"),
    ];

    dom.in_scope(ScopeId::APP, || {
        handle.update_metrics(viewport, items.clone());
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    // DefaultScrollPosition::End with auto_scroll engages FollowingBottom and scrolls to 400.
    assert_eq!(handle.mode(), MessageScrollerMode::FollowingBottom);
    assert!(!handle.scrollable().end);

    // Programmatic scroll_to_start transitions to FreeScrolling and sets end scrollable.
    dom.in_scope(ScopeId::APP, || {
        handle.scroll_to_start(ScrollOptions::new().with_behavior(ScrollBehavior::Instant));
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(handle.mode(), MessageScrollerMode::FreeScrolling);
    assert!(handle.scrollable().end);
    assert!(!handle.scrollable().start);
    assert!(scrollable_log.borrow().end);

    // Programmatic scroll_to_message targets m2 and enters SettlingJump.
    let found = dom.in_scope(ScopeId::APP, || {
        handle.scroll_to_message(
            "m2",
            ScrollOptions::new()
                .with_align(ScrollAlign::Start)
                .with_behavior(ScrollBehavior::Instant),
        )
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert!(found);
    assert_eq!(handle.mode(), MessageScrollerMode::SettlingJump);

    // scroll_to_end re-engages FollowingBottom.
    dom.in_scope(ScopeId::APP, || {
        handle.scroll_to_end(ScrollOptions::new().with_behavior(ScrollBehavior::Instant));
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    assert_eq!(handle.mode(), MessageScrollerMode::FollowingBottom);
}

#[test]
fn message_scroller_attrs_contract_matches_ui_sdk() {
    let state = MessageScrollerState::new().with_auto_scroll(true);
    let root = state.root_attrs();
    assert_eq!(root.data_pending_scroll(), Some(""));
    assert_eq!(root.data_scrollable(), None);

    let viewport = state.viewport_attrs();
    assert_eq!(viewport.role(), "region");
    assert_eq!(viewport.aria_label(), "Messages");
    assert_eq!(viewport.tabindex(), 0);

    let content = state.content_attrs();
    assert_eq!(content.role(), "log");
    assert_eq!(content.aria_relevant(), "additions");

    let item = state.item_attrs(Some("msg-42".into()), true);
    assert_eq!(item.data_message_id(), Some("msg-42"));
    assert_eq!(item.data_scroll_anchor(), "true");

    let inactive_btn = state.button_attrs(ButtonDirection::End);
    assert_eq!(inactive_btn.data_active(), "false");
    assert_eq!(inactive_btn.data_direction(), "end");
    assert!(inactive_btn.is_inert());
    assert_eq!(inactive_btn.tabindex(), Some(-1));
}
