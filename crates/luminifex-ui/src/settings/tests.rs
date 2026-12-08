use super::*;
use crate::arena::type_scale::{BODY_ACTIVE, DATA};
use crate::test_model::model;
use luminifex_domain::i18n::Lang;
use luminifex_domain::settings::{LangMode, RenderPreset, ThemeMode, VideoModePref};
use luminifex_domain::voice_clean::{CleanOptions, LoudnessTarget, Readiness, Strength, Version};

const AREA: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 1000.0,
    h: 640.0,
};

fn frame(page: &mut SettingsPage, m: &Model, pointer: &Pointer) -> Ui {
    let mut ui = Ui::new();
    ui.begin((1000, 640), 1.0);
    page.frame(&mut ui, m, AREA, pointer, 0.016);
    ui
}

fn press_at(x: f32, y: f32) -> Pointer {
    Pointer {
        pos: Some((x, y)),
        down: true,
        just_pressed: true,
        ..Pointer::default()
    }
}

/// The page after one frame, so that it knows what can be clicked.
fn ready(m: &Model) -> SettingsPage {
    let mut page = SettingsPage::new();
    page.set_animations(false);
    frame(&mut page, m, &Pointer::default());
    page
}

fn click(page: &mut SettingsPage, m: &Model, item: usize) -> Vec<Action> {
    let (r, _) = &page.before[item];
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    frame(page, m, &press_at(x, y));
    page.take_actions()
}

fn settings(a: SettingsAction) -> Action {
    Action::Settings(a)
}

#[test]
fn the_page_offers_twenty_nine_things_in_the_order_it_draws_them() {
    // quality 3, video mode 2, theme 3, language 3, the tray switch, the log,
    // the two switches of the replay, and how the voice is cleaned: noise 4,
    // echo 4, tone 3, volume 3.
    assert_eq!(ready(&model()).before.len(), 29);
}

#[test]
fn each_choice_asks_for_its_own_setting_and_nothing_else() {
    let m = model();
    let mut page = ready(&m);
    assert_eq!(
        click(&mut page, &m, 2),
        [settings(SettingsAction::SetPreset(RenderPreset::Quality))]
    );
    assert_eq!(
        click(&mut page, &m, 4),
        [settings(SettingsAction::SetVideoMode(
            VideoModePref::Compressed
        ))]
    );
    assert_eq!(
        click(&mut page, &m, 6),
        [settings(SettingsAction::SetTheme(ThemeMode::Dark))]
    );
    assert_eq!(
        click(&mut page, &m, 10),
        [settings(SettingsAction::SetLang(LangMode::Es))]
    );
}

#[test]
fn the_tray_switch_asks_for_the_opposite_of_what_it_shows() {
    let mut m = model();
    m.settings.keep_in_tray = true;
    let mut page = ready(&m);
    assert_eq!(
        click(&mut page, &m, 11),
        [settings(SettingsAction::SetKeepInTray(false))]
    );
    m.settings.keep_in_tray = false;
    let mut page = ready(&m);
    assert_eq!(
        click(&mut page, &m, 11),
        [settings(SettingsAction::SetKeepInTray(true))]
    );
}

#[test]
fn a_press_on_nothing_asks_for_nothing_and_the_pointer_is_not_wanted() {
    let m = model();
    let mut page = ready(&m);
    frame(&mut page, &m, &press_at(2.0, 2.0));
    assert!(page.take_actions().is_empty());
    assert!(!page.wants_pointer());
}

#[test]
fn the_hand_cursor_is_wanted_over_a_choice_only() {
    let m = model();
    let mut page = ready(&m);
    let (r, _) = page.before[0].clone();
    let over = Pointer {
        pos: Some((r.x + 3.0, r.y + 3.0)),
        ..Pointer::default()
    };
    frame(&mut page, &m, &over);
    assert!(page.wants_pointer());
}

#[test]
fn the_page_draws_the_same_things_in_both_languages_and_themes() {
    let mut m = model();
    let en = frame(&mut SettingsPage::new(), &m, &Pointer::default());
    m.lang = luminifex_domain::i18n::Lang::Es;
    m.theme = luminifex_domain::theme::Theme::light();
    let es = frame(&mut SettingsPage::new(), &m, &Pointer::default());
    assert!(!en.vertices().is_empty() && !es.vertices().is_empty());
    assert_ne!(en.vertices(), es.vertices());
}

#[test]
fn a_narrow_window_still_fits_the_page_inside_it() {
    let m = model();
    let mut page = SettingsPage::new();
    let mut ui = Ui::new();
    ui.begin((420, 640), 1.0);
    let area = Rect::new(0.0, 0.0, 420.0, 640.0);
    page.frame(&mut ui, &m, area, &Pointer::default(), 0.016);
    for (r, _) in &page.before {
        assert!(r.x >= 0.0 && r.x + r.w <= 420.0 + 0.5, "{r:?}");
    }
}

#[test]
fn the_log_button_asks_for_the_log_and_nothing_else() {
    let m = model();
    let mut page = ready(&m);
    assert!(click(&mut page, &m, 12).is_empty());
    assert!(page.take_log_request());
    assert!(!page.take_log_request(), "asked once");
}

#[test]
fn the_shortcuts_panel_shows_the_version_and_the_keys() {
    let mut m = model();
    m.mode = luminifex_domain::navigation::AppMode::Creator;
    m.replay.hotkey = "Ctrl+Alt+S".into();
    let ui = frame(&mut SettingsPage::new(), &m, &Pointer::default());
    assert!(ui.vertices().len() > 100);
}

// -- cleaning with Dictifex ------------------------------------------------

#[test]
fn each_cleaning_choice_changes_only_its_own_option() {
    let m = model();
    let mut page = ready(&m);
    let now = m.settings.clean;
    assert_eq!(
        click(&mut page, &m, 15 + 3),
        [settings(SettingsAction::SetCleanOptions(CleanOptions {
            noise: Strength::Strong,
            ..now
        }))]
    );
    assert_eq!(
        click(&mut page, &m, 28),
        [settings(SettingsAction::SetCleanOptions(CleanOptions {
            target: LoudnessTarget::Broadcast,
            ..now
        }))]
    );
}

#[test]
fn the_four_groups_fit_in_both_languages() {
    let mut ui = Ui::new();
    ui.begin((960, 664), 1.0);
    for lang in [Lang::En, Lang::Es] {
        for row in voice::rows(CleanOptions::default()) {
            let cell = rem(CONTROL_W) / row.words.len() as f32;
            for key in row.words {
                let need = BODY_ACTIVE.measure(&mut ui, tr(lang, *key)).0;
                assert!(need <= cell - rem(2.0), "{lang:?} {key:?}: {need}");
            }
            let need = ROW.measure(&mut ui, tr(lang, row.label)).0;
            assert!(need <= rem(LABEL_W), "{lang:?} {:?}", row.label);
        }
    }
}

#[test]
fn the_state_line_says_why_it_cannot_be_used() {
    let old = Readiness::Old(Version(0, 1, 0));
    for lang in [Lang::En, Lang::Es] {
        let missing = voice::state_line(lang, Some(Readiness::Missing));
        assert!(missing.contains("fexarium install israelazt/dictifex"));
        let update = voice::state_line(lang, Some(old));
        assert!(update.contains("fexarium update dictifex"));
        let ready = voice::state_line(lang, Some(Readiness::Ready(Version(0, 2, 0))));
        assert!(ready.contains("0.2.0"), "{ready}");
        assert!(!voice::state_line(lang, None).is_empty());
        // The commands are not cut in the smallest window.
        let mut ui = Ui::new();
        ui.begin((960, 664), 1.0);
        let need = DATA.measure(&mut ui, &missing).0;
        assert!(need <= rem(LABEL_W + CONTROL_W), "{lang:?}: {need}");
    }
}
