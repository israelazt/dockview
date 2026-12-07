//! The two columns of the Studio: the scenes at the left and the layers, what
//! can be added and the other options at the right.

use luminifex_domain::view::{Action, LayerKind, LayerView, SceneAction, ScenesView};

use super::*;
use crate::studio::sections::{RightView, Scope};

fn layer(name: &str, kind: LayerKind) -> LayerView {
    LayerView {
        name: name.into(),
        kind,
        visible: true,
        locked: false,
        rect: luminifex_domain::scene::NormRect {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        },
    }
}

fn scene(action: SceneAction) -> Action {
    Action::Scene(action)
}

fn column_rig(scope: Scope, scenes: ScenesView) -> Rig {
    let mut rig = Rig::new();
    rig.panel.set_scope(scope);
    rig.model.scenes = scenes;
    rig.frame(0.016);
    rig.frame(0.016);
    rig
}

fn side_rig(scenes: ScenesView) -> Rig {
    column_rig(Scope::Side, scenes)
}

fn layers_rig(scenes: ScenesView) -> Rig {
    column_rig(Scope::Main, scenes)
}

/// The layers while they are moved, with their grips and buttons.
fn moving_rig() -> Rig {
    let mut view = two_layers();
    view.editing = true;
    let mut rig = Rig::new();
    rig.window = (1280, 1000); // room for the three tall rows
    rig.panel.set_scope(Scope::Main);
    rig.model.scenes = view;
    rig.frame(0.016);
    rig.frame(0.016);
    rig
}

fn two_layers() -> ScenesView {
    ScenesView {
        names: vec!["Juego".into()],
        layer_counts: vec![3],
        active: Some(0),
        layers: vec![
            layer("UGREEN", LayerKind::Capture),
            layer("Pantalla 2", LayerKind::Monitor),
            layer("Chat", LayerKind::Window),
        ],
        can_add: false,
        selected: Some(1),
        ..ScenesView::default()
    }
}

#[test]
fn neither_column_folds() {
    let side = side_rig(two_layers());
    let main = layers_rig(two_layers());
    assert!(side.panel.shows(StudioSection::Scenes));
    for rig in [side, main] {
        assert!(!rig
            .panel
            .hits
            .iter()
            .any(|(h, _)| matches!(h, PanelHit::Header(_) | PanelHit::Close)));
    }
}

#[test]
fn the_scenes_column_has_the_new_scene_button_and_a_row_per_scene() {
    let rig = side_rig(two_layers());
    let items = &rig.panel.items;
    assert!(items.contains(&scene(SceneAction::New)));
    assert!(items.contains(&scene(SceneAction::Activate(None))));
    assert!(items.contains(&scene(SceneAction::Activate(Some(0)))));
    assert!(
        !items
            .iter()
            .any(|a| matches!(a, Action::Scene(SceneAction::ToggleLayer(_)))),
        "the layers are in the other column"
    );
}

#[test]
fn the_right_column_has_the_layers_of_the_scene() {
    let rig = layers_rig(two_layers());
    let items = &rig.panel.items;
    for i in 0..3 {
        assert!(
            items.contains(&scene(SceneAction::SelectLayer(Some(i)))),
            "{i}"
        );
        assert!(items.contains(&scene(SceneAction::ToggleLayer(i))), "{i}");
    }
    assert!(
        !items.iter().any(|a| matches!(a, Action::SelectVideo(_))),
        "the sources are not listed"
    );
}

#[test]
fn the_buttons_that_move_a_layer_only_show_while_moving() {
    let moves = |rig: &Rig| {
        rig.panel.items.iter().any(|a| {
            matches!(
                a,
                Action::Scene(SceneAction::MoveLayer(..) | SceneAction::RemoveLayer(_))
            )
        })
    };
    assert!(!moves(&layers_rig(two_layers())));
    let rig = moving_rig();
    let items = &rig.panel.items;
    // The layer over the base, with one above it: it can go up, not down.
    assert!(items.contains(&scene(SceneAction::MoveLayer(1, 1))));
    assert!(!items.contains(&scene(SceneAction::MoveLayer(1, -1))));
    for i in 0..3 {
        assert!(items.contains(&scene(SceneAction::RemoveLayer(i))), "{i}");
    }
}

#[test]
fn the_eye_of_a_layer_does_not_also_choose_it() {
    let mut rig = layers_rig(two_layers());
    let eye = rig
        .panel
        .items
        .iter()
        .position(|a| *a == scene(SceneAction::ToggleLayer(2)))
        .unwrap();
    rig.click_on(PanelHit::Item(eye));
    assert_eq!(
        rig.panel.take_actions(),
        [scene(SceneAction::ToggleLayer(2))]
    );
}

#[test]
fn without_a_scene_the_one_source_leads_to_choosing_another() {
    let mut rig = Rig::new();
    rig.panel.set_scope(Scope::Main);
    rig.model.video_devices = vec!["Card A".into(), "Card B".into()];
    rig.frame(0.016);
    rig.frame(0.016);
    rig.click_on(PanelHit::View(RightView::Section(StudioSection::Sources)));
    assert!(rig.panel.shows(StudioSection::Sources));
    assert!(rig
        .panel
        .items
        .iter()
        .any(|a| matches!(a, Action::SelectVideo(_))));
    rig.click_on(PanelHit::View(RightView::Layers));
    assert!(!rig.panel.shows(StudioSection::Sources));
}

#[test]
fn the_options_lead_to_each_section_and_back() {
    let mut rig = layers_rig(two_layers());
    rig.click_on(PanelHit::View(RightView::More));
    for section in [
        StudioSection::Sources,
        StudioSection::Audio,
        StudioSection::Recording,
        StudioSection::Stream,
        StudioSection::Stats,
    ] {
        rig.click_on(PanelHit::View(RightView::Section(section)));
        assert!(rig.panel.shows(section), "{section:?}");
        rig.click_on(PanelHit::View(RightView::Layers));
        rig.click_on(PanelHit::View(RightView::More));
    }
}

#[test]
fn a_new_source_goes_back_to_the_layers() {
    let mut view = two_layers();
    view.can_add = true;
    let mut rig = Rig::new();
    rig.window = (1280, 1000);
    rig.panel.set_scope(Scope::Main);
    rig.model.scenes = view;
    rig.model.video_devices = vec!["Card A".into()];
    rig.frame(0.016);
    rig.panel.show_add();
    rig.frame(0.016);
    rig.frame(0.016);
    let add = rig
        .panel
        .items
        .iter()
        .position(|a| *a == scene(SceneAction::AddCapture(0)))
        .expect("the card");
    rig.click_on(PanelHit::Item(add));
    assert_eq!(rig.panel.view, RightView::Layers);
}

#[test]
fn a_full_scene_has_no_list_to_add_from() {
    let mut rig = layers_rig(two_layers()); // can_add is false
    rig.panel.show_add();
    rig.frame(0.016);
    assert_eq!(rig.panel.view, RightView::Layers);
}

#[test]
fn every_layer_has_a_lock_and_all_but_the_base_a_grip_while_moving() {
    let rig = moving_rig();
    for i in 0..3 {
        assert!(
            rig.panel.items.contains(&scene(SceneAction::ToggleLock(i))),
            "{i}"
        );
    }
    let grips = |i| rig.panel.hits.iter().any(|(h, _)| *h == PanelHit::Grip(i));
    assert!(!grips(0), "the base stays at the bottom");
    assert!(grips(1) && grips(2));
}

#[test]
fn the_top_layer_is_listed_first() {
    let rig = layers_rig(two_layers());
    let y_of = |i: usize| {
        let idx = rig
            .panel
            .items
            .iter()
            .position(|a| *a == scene(SceneAction::SelectLayer(Some(i))))
            .unwrap();
        rig.rect_of(PanelHit::Item(idx)).y
    };
    assert!(y_of(2) < y_of(1) && y_of(1) < y_of(0));
}

#[test]
fn dragging_a_grip_down_lowers_the_layer_when_it_is_let_go() {
    let mut rig = moving_rig();
    let (gx, gy) = rig.rect_of(PanelHit::Grip(2)).center();
    let (top, rows) = rig.panel.layer_rows.expect("drawn");
    assert_eq!(rows, 3);
    rig.move_to(gx, gy);
    rig.pointer.press();
    rig.frame(0.016);
    // Down to the second row (where layer 1 is), then let go.
    rig.pointer.pos = Some((gx, top + 1.5 * rig.panel.layer_pitch));
    rig.frame(0.016);
    assert_eq!(
        rig.panel.reorder,
        Some((2, 1)),
        "a line shows where it lands"
    );
    rig.pointer.release();
    rig.frame(0.016);
    assert_eq!(
        rig.panel.take_actions(),
        [scene(SceneAction::MoveLayer(2, -1))]
    );
    assert_eq!(rig.panel.reorder, None);
}

#[test]
fn a_drag_that_ends_where_it_began_moves_nothing() {
    let mut rig = moving_rig();
    let (gx, gy) = rig.rect_of(PanelHit::Grip(1)).center();
    rig.move_to(gx, gy);
    rig.pointer.press();
    rig.frame(0.016);
    rig.pointer.release();
    rig.frame(0.016);
    assert_eq!(rig.panel.take_actions(), []);
}

#[test]
fn where_a_drag_lands_never_touches_the_base() {
    let rows = 4;
    let at = |shown: f32, layer| layers_card::reorder_target(shown + 0.1, rows, layer);
    assert_eq!(at(0.0, 1), 3, "the first row is the top layer");
    assert_eq!(at(2.0, 3), 1);
    assert_eq!(at(3.0, 3), 1, "the base row is not a place to land");
    assert_eq!(at(9.0, 2), 1, "below the list is the lowest place");
    assert_eq!(
        layers_card::reorder_target(-0.5, rows, 2),
        3,
        "above is the top"
    );
    assert_eq!(at(1.0, 0), 0, "the base never moves");
}

#[test]
fn a_move_of_several_places_is_one_step_at_a_time() {
    assert_eq!(
        layers_card::reorder_actions(1, 4),
        [
            scene(SceneAction::MoveLayer(1, 1)),
            scene(SceneAction::MoveLayer(2, 1)),
            scene(SceneAction::MoveLayer(3, 1)),
        ]
    );
    assert_eq!(
        layers_card::reorder_actions(3, 1),
        [
            scene(SceneAction::MoveLayer(3, -1)),
            scene(SceneAction::MoveLayer(2, -1)),
        ]
    );
    assert!(layers_card::reorder_actions(2, 2).is_empty());
}
