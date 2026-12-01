use dioxus::prelude::*;
use monoxus::foundation::shared::ScopeHandle;
use monoxus::resizable::{
    self, PanelConstraints, ResizableDirection, ResizableHandle, ResizableKeyIntent,
    ResizableLayoutChangeReason, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
    ResizableState, use_resizable_group_context,
};

#[component]
fn ResizableOrientationProbe() -> Element {
    let ctx = use_resizable_group_context();
    let orientation = ctx.orientation().as_str();
    let count = ctx.layout().len();
    rsx! {
        span {
            id: "resizable-probe",
            "data-probed-orientation": "{orientation}",
            "data-probed-panel-count": "{count}",
        }
    }
}

#[component]
fn HorizontalResizableScenario() -> Element {
    rsx! {
        ResizablePanelGroup {
            id: "rg-horiz",
            orientation: ResizableOrientation::Horizontal,
            direction: ResizableDirection::Ltr,
            default_layout: Some(vec![30.0, 70.0]),
            ResizablePanel {
                id: "panel-left",
                order: Some(0),
                default_size: Some(30.0),
                min_size: 15.0,
                collapsible: true,
                collapsed_size: 0.0,
                ResizableOrientationProbe {}
            }
            ResizableHandle {
                id: "handle-0",
            }
            ResizablePanel {
                id: "panel-right",
                order: Some(1),
                default_size: Some(70.0),
                min_size: 20.0,
                div { "Right" }
            }
        }
    }
}

#[component]
fn VerticalAliasResizableScenario() -> Element {
    rsx! {
        resizable::Group {
            orientation: ResizableOrientation::Vertical,
            resizable::Panel {
                default_size: Some(50.0),
                "Top"
            }
            resizable::Separator {}
            resizable::Panel {
                default_size: Some(50.0),
                "Bottom"
            }
        }
    }
}

#[test]
fn resizable_scenarios_render_cleanly() {
    let mut horiz = VirtualDom::new(HorizontalResizableScenario);
    horiz.rebuild_in_place();

    let mut vert = VirtualDom::new(VerticalAliasResizableScenario);
    vert.rebuild_in_place();
}

#[test]
fn resizable_state_and_aria_contract() {
    let scope = ScopeHandle::root("resizable").child("test-1");
    let mut state = ResizableState::new(
        scope,
        vec![String::from("p1"), String::from("p2")],
        vec![
            PanelConstraints::new()
                .with_min(20.0)
                .with_max(80.0)
                .with_collapsible(true)
                .with_collapsed(0.0)
                .with_initial(40.0),
            PanelConstraints::new()
                .with_min(20.0)
                .with_max(100.0)
                .with_initial(60.0),
        ],
    )
    .with_orientation(ResizableOrientation::Horizontal)
    .with_step(5.0)
    .with_large_step(15.0);

    let group_attrs = state.group_attrs();
    assert_eq!(group_attrs.aria_orientation(), "horizontal");
    assert_eq!(group_attrs.data_orientation(), "horizontal");
    assert_eq!(group_attrs.data_panel_group_direction(), "horizontal");

    let handle_attrs = state.handle_attrs(0).expect("handle 0 attrs");
    assert_eq!(handle_attrs.role(), "separator");
    assert_eq!(handle_attrs.tabindex(), Some(0));
    assert_eq!(handle_attrs.aria_orientation(), "vertical");
    assert_eq!(handle_attrs.aria_controls(), "p1");
    assert_eq!(handle_attrs.aria_valuenow(), 40);
    assert_eq!(handle_attrs.data_resize_handle_state(), "inactive");

    let step_reason = state.handle_key(0, ResizableKeyIntent::ArrowRight, false);
    assert_eq!(step_reason, Some(ResizableLayoutChangeReason::StepKey));
    assert!((state.layout()[0] - 45.0).abs() < 1e-6);
    assert!((state.layout()[1] - 55.0).abs() < 1e-6);

    let collapse_reason = state.handle_key(0, ResizableKeyIntent::Enter, false);
    assert_eq!(collapse_reason, Some(ResizableLayoutChangeReason::Collapse));
    assert!(state.is_panel_collapsed(0));

    let expand_reason = state.handle_key(0, ResizableKeyIntent::Enter, false);
    assert_eq!(expand_reason, Some(ResizableLayoutChangeReason::Collapse));
    assert!(!state.is_panel_collapsed(0));
}
