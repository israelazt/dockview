//! The bar under the picture in the Studio: how the scenes change into one
//! another and the button that starts moving the layers; while they are moved,
//! the tools that place them. What the bar offers is a plain function of the
//! model, so it is tested without a window; the drawing only lays the choices
//! in a row and turns a press into an [`Action`].

use luminifex_domain::design::rem;
use luminifex_domain::i18n::{tr, Key, Lang};
use luminifex_domain::settings::{SceneTransition, TRANSITION_CHOICES_MS};
use luminifex_domain::view::{Action, Model, SceneAction};

use super::arena::type_scale::{Type, BODY, BODY_ACTIVE};
use super::arena::{centered, focus_outline};
use super::input::Pointer;
use super::{Rect, Ui};

/// Height of the bar, in logical pixels.
pub const BAR_H: f32 = 48.0;
/// Air between two choices of a group, and between groups.
const CHIP_GAP: f32 = 8.0;
const GROUP_GAP: f32 = 16.0;
/// Paddings at the sides of a choice, from the roomy one to the tight one.
const PADS: [f32; 3] = [32.0, 16.0, 8.0];
/// The ids of the keyboard focus of the bar start here.
const FOCUS: u32 = 4000;

/// One choice of the bar.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub label: String,
    /// What pressing it asks for.
    pub action: Action,
    pub selected: bool,
    /// A choice that does not apply right now is shown dim and does nothing.
    pub enabled: bool,
    /// An on/off switch: pressing it again turns it off, so the chosen one
    /// still answers to a press.
    pub toggle: bool,
}

/// The choices of the bar: groups drawn left to right and one at the right.
#[derive(Debug, Clone, PartialEq)]
pub struct BarData {
    pub title: String,
    pub groups: Vec<Vec<Choice>>,
    /// The switch between choosing the transition and moving the layers.
    pub trailing: Option<Choice>,
}

/// A length in seconds as the language writes it: `0.4 s` or `0,4 s`.
pub fn seconds_label(lang: Lang, ms: u32) -> String {
    let text = format!("{:.1} s", ms as f32 / 1000.0);
    match lang {
        Lang::Es => text.replace('.', ","),
        _ => text,
    }
}

fn choice(lang: Lang, key: Key, action: Action) -> Choice {
    Choice {
        label: tr(lang, key).to_string(),
        action,
        selected: false,
        enabled: true,
        toggle: false,
    }
}

pub fn data(m: &Model) -> BarData {
    let lang = m.lang;
    // The layers can only be moved in a scene.
    let moving = m.scenes.editing && m.scenes.active.is_some();
    let toggle_edit = |key| choice(lang, key, Action::Scene(SceneAction::ToggleEdit));
    if moving {
        let switch = |key, action, on| Choice {
            selected: on,
            toggle: true,
            ..choice(lang, key, action)
        };
        // Fitting needs a layer the editor may change.
        let can_fit = m
            .scenes
            .selected
            .and_then(|i| m.scenes.layers.get(i))
            .is_some_and(|l| !l.locked);
        let fit = Choice {
            enabled: can_fit,
            ..choice(lang, Key::CanvasFit, Action::Scene(SceneAction::FitLayer))
        };
        return BarData {
            title: tr(lang, Key::CanvasPlace).to_string(),
            groups: vec![
                vec![
                    switch(Key::CanvasSnap, Action::ToggleCanvasSnap, m.scenes.snap),
                    switch(Key::CanvasGrid, Action::ToggleCanvasGrid, m.scenes.grid),
                ],
                vec![fit],
            ],
            trailing: Some(toggle_edit(Key::CanvasDone)),
        };
    }
    let kinds = [
        (SceneTransition::Smooth, Key::TransitionSmooth),
        (SceneTransition::Cut, Key::TransitionCut),
    ];
    let mut groups: Vec<Vec<Choice>> = vec![kinds
        .into_iter()
        .map(|(kind, key)| Choice {
            selected: m.scenes.transition == kind,
            ..choice(lang, key, Action::SetSceneTransition(kind))
        })
        .collect()];
    // A cut has no length.
    if m.scenes.transition == SceneTransition::Smooth {
        groups.push(
            TRANSITION_CHOICES_MS
                .into_iter()
                .map(|ms| Choice {
                    label: seconds_label(lang, ms),
                    action: Action::SetTransitionMs(ms),
                    selected: m.scenes.transition_ms == ms,
                    enabled: true,
                    toggle: false,
                })
                .collect(),
        );
    }
    BarData {
        title: tr(lang, Key::TransitionBarTitle).to_string(),
        groups,
        trailing: m.scenes.active.map(|_| toggle_edit(Key::CanvasMoveLayers)),
    }
}

/// Where everything of the bar goes.
#[derive(Debug, Clone, PartialEq)]
pub struct Places {
    /// `None` when there is no room for it.
    pub title: Option<f32>,
    pub groups: Vec<Vec<Rect>>,
    pub trailing: Option<Rect>,
}

/// Lays the bar in `area`: roomy choices if they fit; tighter ones if not,
/// and then without the title.
pub fn layout(ui: &mut Ui, d: &BarData, area: Rect) -> Places {
    let title_w = BODY.measure(ui, &d.title).0;
    let mut widest = |label: &str| {
        // The chosen one is bolder: its width does not change when chosen.
        BODY_ACTIVE.measure(ui, label).0.ceil()
    };
    let widths: Vec<Vec<f32>> = d
        .groups
        .iter()
        .map(|g| g.iter().map(|c| widest(&c.label)).collect())
        .collect();
    let trailing_w = d.trailing.as_ref().map(|c| widest(&c.label));
    let needed = |pad: f32, title: bool| {
        let groups: f32 = widths
            .iter()
            .map(|g| {
                g.iter().map(|w| w + 2.0 * pad).sum::<f32>()
                    + CHIP_GAP * g.len().saturating_sub(1) as f32
                    + GROUP_GAP
            })
            .sum();
        let head = if title { title_w + GROUP_GAP } else { 0.0 };
        head + groups + trailing_w.map_or(0.0, |w| w + 2.0 * pad)
    };
    let (pad, title) = PADS
        .into_iter()
        .map(|pad| (pad, true))
        .chain(PADS.into_iter().skip(1).map(|pad| (pad, false)))
        .find(|(pad, title)| needed(*pad, *title) <= area.w)
        .unwrap_or((PADS[2], false));
    let mut x = area.x + if title { title_w + GROUP_GAP } else { 0.0 };
    let groups = widths
        .iter()
        .map(|group| {
            let row = group
                .iter()
                .map(|w| {
                    let r = Rect::new(x, area.y, w + 2.0 * pad, area.h);
                    x += r.w + CHIP_GAP;
                    r
                })
                .collect();
            x += GROUP_GAP - CHIP_GAP;
            row
        })
        .collect();
    let trailing = trailing_w.map(|w| {
        let width = w + 2.0 * pad;
        Rect::new((area.x + area.w - width).max(x), area.y, width, area.h)
    });
    Places {
        title: title.then_some(area.x),
        groups,
        trailing,
    }
}

#[derive(Default)]
pub struct CanvasBar {
    actions: Vec<Action>,
    hover: bool,
}

impl CanvasBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Whether the pointer is over a choice that does something (hand cursor).
    pub fn wants_pointer(&self) -> bool {
        self.hover
    }

    /// The bar is not on screen: no choice is under the pointer.
    pub fn frame_hidden(&mut self) {
        self.hover = false;
    }

    /// Draws the bar in `area` and handles the pointer, which is in the same
    /// coordinates as `area`.
    pub fn frame(&mut self, ui: &mut Ui, m: &Model, area: Rect, pointer: &Pointer) {
        let t = &m.theme;
        let d = data(m);
        let places = layout(ui, &d, area);
        if let Some(x) = places.title {
            let (_, line_h) = BODY.measure(ui, &d.title);
            BODY.draw(ui, &d.title, x, area.y + (area.h - line_h) / 2.0, t.ink_dim);
        }
        self.hover = false;
        let choices = d.groups.iter().flatten().chain(&d.trailing);
        let rects = places.groups.iter().flatten().chain(&places.trailing);
        for (id, (choice, r)) in (FOCUS..).zip(choices.zip(rects)) {
            let over = choice.enabled && pointer.pos.is_some_and(|(x, y)| r.contains(x, y));
            let state = ui.focus.state(id, *r, &choice.label, over, choice.enabled);
            let (fill, ink, ty): (_, _, Type) = if choice.selected {
                (t.accent, t.on_accent, BODY_ACTIVE)
            } else if choice.enabled {
                (t.panel, t.ink, BODY)
            } else {
                (t.panel, t.ink_dim, BODY)
            };
            ui.rect(*r, fill);
            if over && !choice.selected {
                ui.rect(*r, t.ink.with_alpha(0.1));
            }
            centered(ui, *r, &choice.label, ty, ink, r.w - rem(0.5));
            if state.focused {
                focus_outline(ui, *r, ink);
            }
            self.hover |= over;
            let pressed = (over && pointer.just_pressed) || ui.focus.take_press(id);
            if pressed && (!choice.selected || choice.toggle) {
                self.actions.push(choice.action.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_model::model;
    use luminifex_domain::scene::NormRect;
    use luminifex_domain::view::LayerView;

    fn labels(group: &[Choice]) -> Vec<&str> {
        group.iter().map(|c| c.label.as_str()).collect()
    }

    fn in_a_scene(editing: bool, locked: bool) -> Model {
        let mut m = model();
        m.scenes.names = vec!["A".into()];
        m.scenes.active = Some(0);
        m.scenes.editing = editing;
        m.scenes.selected = Some(0);
        m.scenes.layers = vec![LayerView {
            name: "Base".into(),
            kind: Default::default(),
            visible: true,
            locked,
            rect: NormRect::new(0.1, 0.1, 0.3, 0.3),
        }];
        m
    }

    #[test]
    fn it_offers_the_two_kinds_the_three_lengths_and_moving_the_layers() {
        let d = data(&in_a_scene(false, false));
        assert_eq!(labels(&d.groups[0]), ["Smooth", "Cut"]);
        assert_eq!(labels(&d.groups[1]), ["0.2 s", "0.4 s", "0.8 s"]);
        assert_eq!(d.trailing.expect("a scene").label, "Move layers");
        assert!(data(&model()).trailing.is_none(), "nothing to move");
    }

    #[test]
    fn the_chosen_kind_and_length_are_marked() {
        let mut m = model();
        m.scenes.transition = SceneTransition::Smooth;
        m.scenes.transition_ms = 800;
        let d = data(&m);
        assert_eq!(
            d.groups[1].iter().map(|c| c.selected).collect::<Vec<_>>(),
            [false, false, true]
        );
    }

    #[test]
    fn a_cut_has_no_lengths() {
        let mut m = model();
        m.scenes.transition = SceneTransition::Cut;
        assert_eq!(data(&m).groups.len(), 1);
        assert!(data(&m).groups[0][1].selected);
    }

    #[test]
    fn move_tools_only_appear_while_moving() {
        let still = data(&in_a_scene(false, false));
        assert!(!still.groups.iter().flatten().any(|c| c.toggle));
        let mut m = in_a_scene(true, false);
        m.scenes.snap = true;
        let d = data(&m);
        assert_eq!(labels(&d.groups[0]), ["Snap", "Grid"]);
        assert_eq!(labels(&d.groups[1]), ["Fit"]);
        assert!(d.groups[0][0].selected && !d.groups[0][1].selected);
        assert_eq!(d.trailing.expect("done").label, "Done");
    }

    #[test]
    fn fit_needs_a_chosen_layer_that_is_not_locked() {
        let fit = |m: &Model| data(m).groups[1][0].enabled;
        assert!(fit(&in_a_scene(true, false)));
        assert!(!fit(&in_a_scene(true, true)), "locked");
        let mut none = in_a_scene(true, false);
        none.scenes.selected = None;
        assert!(!fit(&none), "nothing chosen");
    }

    #[test]
    fn lengths_are_written_the_way_the_language_does() {
        assert_eq!(seconds_label(Lang::En, 400), "0.4 s");
        assert_eq!(seconds_label(Lang::Es, 400), "0,4 s");
        assert_eq!(seconds_label(Lang::Es, 1500), "1,5 s");
    }

    #[test]
    fn the_bar_fits_the_narrowest_picture_in_both_languages() {
        for lang in [Lang::En, Lang::Es] {
            for editing in [false, true] {
                let mut m = in_a_scene(editing, false);
                m.lang = lang;
                let mut ui = Ui::new();
                ui.begin((960, 540), 1.0);
                let area = Rect::new(240.0, 300.0, 480.0, BAR_H);
                let places = layout(&mut ui, &data(&m), area);
                let all = places.groups.iter().flatten().chain(&places.trailing);
                let mut edge = area.x;
                for r in all {
                    assert!(r.x >= edge, "{lang:?} {editing}: {r:?} overlaps");
                    edge = r.x + r.w;
                }
                assert!(edge <= area.x + area.w + 0.5, "{lang:?} {editing}: {edge}");
            }
        }
    }

    fn press(m: &Model, area: Rect, pick: impl Fn(&Places) -> Rect) -> Vec<Action> {
        let mut ui = Ui::new();
        ui.begin((1200, 800), 1.0);
        let r = pick(&layout(&mut ui, &data(m), area));
        let pointer = Pointer {
            pos: Some(r.center()),
            down: true,
            just_pressed: true,
            ..Pointer::default()
        };
        let mut bar = CanvasBar::new();
        bar.frame(&mut ui, m, area, &pointer);
        bar.take_actions()
    }

    const AREA: Rect = Rect::new(20.0, 700.0, 900.0, BAR_H);

    #[test]
    fn pressing_a_choice_asks_for_it_and_pressing_the_chosen_one_does_nothing() {
        let mut m = in_a_scene(false, false);
        m.scenes.transition = SceneTransition::Smooth;
        m.scenes.transition_ms = 400;
        assert_eq!(
            press(&m, AREA, |p| p.groups[0][1]),
            [Action::SetSceneTransition(SceneTransition::Cut)]
        );
        assert_eq!(
            press(&m, AREA, |p| p.groups[1][2]),
            [Action::SetTransitionMs(800)]
        );
        assert!(press(&m, AREA, |p| p.groups[1][1]).is_empty());
        assert_eq!(
            press(&m, AREA, |p| p.trailing.expect("a scene")),
            [Action::Scene(SceneAction::ToggleEdit)]
        );
    }

    #[test]
    fn pressing_a_switch_that_is_on_turns_it_off() {
        let mut m = in_a_scene(true, false);
        m.scenes.snap = true;
        assert_eq!(
            press(&m, AREA, |p| p.groups[0][0]),
            [Action::ToggleCanvasSnap]
        );
        assert_eq!(
            press(&m, AREA, |p| p.groups[0][1]),
            [Action::ToggleCanvasGrid]
        );
    }
}
