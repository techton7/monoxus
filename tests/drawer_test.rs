use dioxus::prelude::*;
use monoxus::drawer::{
    self, DrawerClose, DrawerContent, DrawerDef, DrawerDescription, DrawerDirection,
    DrawerDragPhysics, DrawerDragReleaseInput, DrawerHandle, DrawerMode, DrawerNestedRoot,
    DrawerOpenChangeReason, DrawerOverlay, DrawerPortal, DrawerReleaseDecision, DrawerRoot,
    DrawerSnapContext, DrawerSnapPoint, DrawerState, DrawerTitle, DrawerTrigger,
    evaluate_drag_release, resolve_snap_points, use_drawer_context,
};
use monoxus::foundation::shared::ScopeHandle;

#[component]
fn DrawerDirectionProbe() -> Element {
    let ctx = use_drawer_context();
    let dir = ctx.direction().as_str();
    let open = ctx.is_open();
    rsx! {
        span {
            id: "drawer-probe",
            "data-probed-direction": "{dir}",
            "data-probed-open": "{open}",
        }
    }
}

#[component]
fn BasicDrawerScenario() -> Element {
    rsx! {
        DrawerRoot {
            id: "drawer-basic",
            default_open: true,
            direction: DrawerDirection::Right,
            snap_points: vec![DrawerSnapPoint::Fraction(0.5), DrawerSnapPoint::Fraction(1.0)],
            default_snap_point: Some(DrawerSnapPoint::Fraction(0.5)),
            DrawerTrigger { "Open Drawer" }
            DrawerPortal {
                DrawerOverlay {}
                DrawerContent {
                    DrawerHandle {}
                    DrawerTitle { "Drawer Title" }
                    DrawerDescription { "Drawer Description" }
                    DrawerDirectionProbe {}
                    DrawerClose { "Close" }
                }
            }
        }
    }
}

#[component]
fn NestedDrawerScenario() -> Element {
    rsx! {
        DrawerRoot {
            id: "drawer-outer",
            default_open: true,
            direction: DrawerDirection::Bottom,
            DrawerPortal {
                DrawerOverlay {}
                DrawerContent {
                    DrawerTitle { "Outer" }
                    DrawerNestedRoot {
                        id: "drawer-inner",
                        default_open: true,
                        DrawerPortal {
                            DrawerContent {
                                DrawerTitle { "Inner" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShortAliasDrawerScenario() -> Element {
    rsx! {
        drawer::Root {
            default_open: true,
            drawer::Trigger { "Trigger" }
            drawer::Portal {
                drawer::Overlay {}
                drawer::Content {
                    drawer::Handle {}
                    drawer::Title { "Alias Title" }
                    drawer::Description { "Alias Desc" }
                    drawer::Close { "Done" }
                }
            }
        }
    }
}

#[test]
fn drawer_scenarios_render_cleanly() {
    let mut basic = VirtualDom::new(BasicDrawerScenario);
    basic.rebuild_in_place();

    let mut nested = VirtualDom::new(NestedDrawerScenario);
    nested.rebuild_in_place();

    let mut aliases = VirtualDom::new(ShortAliasDrawerScenario);
    aliases.rebuild_in_place();
}

#[test]
fn drawer_state_and_drag_release_contract() {
    let scope = ScopeHandle::root("drawer").child("test-1");
    let def = DrawerDef::new()
        .with_direction(DrawerDirection::Bottom)
        .with_mode(DrawerMode::Modal)
        .with_dismissible(true)
        .with_snap_points(vec![
            DrawerSnapPoint::Fraction(0.4),
            DrawerSnapPoint::Fraction(0.8),
        ])
        .with_default_snap_point(Some(DrawerSnapPoint::Fraction(0.4)));

    let mut state = DrawerState::new(scope, def, true);
    assert!(state.is_open());
    assert_eq!(state.direction(), DrawerDirection::Bottom);
    assert_eq!(state.content().role(), "dialog");
    assert_eq!(state.content().data_drawer_direction(), "bottom");
    assert!(state.content().aria_modal());

    let resolved = resolve_snap_points(
        state.snap_points(),
        DrawerSnapContext::new(1000.0, 800.0),
    );
    assert_eq!(resolved.len(), 2);

    let decision = evaluate_drag_release(DrawerDragReleaseInput {
        active_extent_px: 400.0,
        drag_offset_px: 350.0,
        velocity_px_per_ms: 0.9,
        dismissible: true,
        resolved_snaps: &resolved,
        physics: DrawerDragPhysics::ios_default(),
    });
    assert_eq!(decision, DrawerReleaseDecision::Dismiss);

    assert!(state.set_open(false, DrawerOpenChangeReason::CloseButton));
    assert!(!state.is_open());
}
