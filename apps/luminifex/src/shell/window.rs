//! The window: drawing a frame and the cursor.

use luminifex_domain::render_plan::{render_plan, video_frame_due};
use luminifex_domain::view::RecState;
use luminifex_ui::input::Pointer;
use luminifex_ui::shell::header::ButtonState;
use luminifex_ui::studio::route_pointer;

use super::*;

impl Shell {
    /// Builds the renderer and the interface renderer again after the graphics
    /// device was lost (a driver update or reset). If it cannot be done yet, the
    /// idle loop tries again.
    pub(super) fn recreate_graphics(&mut self) {
        let Some(window) = &self.window else {
            return;
        };
        luminifex_domain::log_warn!("the graphics device was lost: building the renderer again");
        // The old swap chain has to go before a new one can use the window.
        self.presenter = None;
        self.last_graphics_try = Instant::now();
        match crate::os::create_presenter(window) {
            Ok(mut presenter) => {
                presenter.set_filter(filter_for(self.core.render_preset()));
                // The glyphs lived in a texture of the lost device.
                self.ui.text.reset_atlas();
                self.presenter = Some(presenter);
            }
            Err(e) => luminifex_domain::log_warn!("could not build the renderer yet: {e}"),
        }
        self.needs_redraw = true;
    }

    /// Whether a picture that just arrived should be drawn, under the rate cap
    /// of the render preset.
    pub(super) fn video_frame_due(&self) -> bool {
        let cap = render_plan(self.core.render_preset()).max_video_fps;
        video_frame_due(self.last_video_shown.elapsed(), cap)
    }

    pub(super) fn render(&mut self) {
        // Hidden in the tray: nothing to draw.
        if self.hidden {
            return;
        }
        self.refresh_host_info();
        let model = self.core.model();
        let settings_mode = model.mode == luminifex_domain::navigation::AppMode::Settings;
        let rec = model.rec;
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        // Going to full screen and back: the clock of the motion, and the
        // change of the window when the frame has gone out.
        if let Some(change) = self.motion.advance(dt, self.video_desktop) {
            self.set_window_fullscreen(change == fs_motion::Change::Enter);
        }
        // The Studio panel opens (and in full screen, goes at once) and takes
        // its room; the pointer belongs to the video or to the panel.
        // The panel closes as full screen is asked for (animated while the
        // window has not changed yet) and opens as it is left.
        let panel_visible = model.studio_visible();
        let instant = self.motion.layout_fullscreen();
        self.studio.update(panel_visible, instant, dt);
        self.side.update(panel_visible, instant, dt);
        self.studio_openness = self.studio.openness();
        // The rail slides with the panel, so the frame is read after it moved.
        let chrome = self.chrome();
        let buttons = ButtonState {
            hover: self.chrome_input.hover(),
            pressed: self.chrome_input.pressed(),
            maximized: chrome.maximized,
        };
        let pointer = self.content_pointer(&chrome);
        let header_pointer = self.header_pointer(&chrome);
        let scale = self.ui_scale;
        let window_size = self.window.as_ref().map_or((1, 1), |w| {
            let size = w.inner_size();
            (size.width, size.height)
        });
        // Below the header: the content has the rest of the window.
        let rail_px = 0.0_f32;
        // The viewer's picture goes under the header.
        let viewer_mode = model.mode == luminifex_domain::navigation::AppMode::Viewer;
        let content_top_px = if viewer_mode {
            0.0
        } else {
            chrome.header_height()
        };
        let content_size = (
            (window_size.0 as f32 - rail_px).max(1.0) as u32,
            (window_size.1 as f32 - content_top_px).max(1.0) as u32,
        );
        let place = studio::place(content_size, scale, self.studio.openness());
        let (rest_pointer, panel_pointer) = route_pointer(&pointer, place.panel);
        let (rest_pointer, side_pointer) = route_pointer(&rest_pointer, place.side);
        let (video_pointer, bar_pointer) = route_pointer(&rest_pointer, place.bar);
        // The first seconds include start-up work; wait for steady numbers.
        let settled = !self.core.cli().show_stats || self.core.measurement_windows() >= 3;
        let capture = self.core.cli().screenshot.is_some()
            && self.core.rendered_frames() >= SCREENSHOT_AFTER_FRAMES
            && settled;

        let camera_slot = Arc::clone(self.core.camera_slot());
        let Some(presenter) = self.presenter.as_mut() else {
            return;
        };
        // Wait for a free present slot *before* picking the frame so we always
        // show the freshest one.
        presenter.wait_for_slot(100);
        // The video fits the room the panel leaves (all of it when closed).
        // With the bar, the video always has an area of its own, under it.
        let creator_tiles = model.mode == luminifex_domain::navigation::AppMode::Creator
            && !model.fullscreen
            && !chrome.fullscreen;
        let creator_over = model.mode == luminifex_domain::navigation::AppMode::Creator
            && (model.fullscreen || chrome.fullscreen);
        let area = if creator_tiles && !settings_mode {
            Some(picture::creator_area(content_size, scale, content_top_px))
        } else {
            picture::video_area(
                &place,
                (rail_px, content_top_px),
                content_top_px > 0.0 || place.panel.is_some(),
                settings_mode,
            )
        };
        // Going to full screen and back: while the picture is between two
        // places it is drawn in between; at rest its place is remembered, so
        // the next motion starts from it (all in desktop coordinates, because
        // the window changes place and size in between).
        let inner = self
            .window
            .as_ref()
            .and_then(|w| w.inner_position().ok())
            .map_or((0.0, 0.0), |p| (p.x as f32, p.y as f32));
        let (shown, at_rest_desktop) =
            self.motion
                .place_picture(area, (window_size.0 as f32, window_size.1 as f32), inner);
        if !self.motion.is_blending() {
            self.video_desktop = at_rest_desktop;
        }
        presenter.set_video_area(shown);
        // The frame fades with the motion (the panel has its own opening on top).
        let frame_opacity = self.motion.frame_opacity();
        let fade = self.studio_openness * frame_opacity;
        let mut arrived = None;
        let mut graphics_lost = false;
        let slot = Arc::clone(self.core.output_slot());
        if let Some(frame) = slot.take_latest() {
            arrived = Some(frame.arrived);
            if let Err(e) = presenter.upload(&frame) {
                luminifex_domain::log_warn!("upload failed: {e}");
                graphics_lost |= e.device_lost;
            }
            self.core.frame_uploaded((frame.width, frame.height));
            if self.core.rendered_frames() == 1 {
                luminifex_domain::log_info!("first picture shown");
            }
            slot.recycle(frame);
            self.last_video_shown = now;
        }

        let ui = &mut self.ui;
        let viewer = &mut self.viewer;
        let creator = &mut self.creator;
        let studio_footer = &mut self.studio_footer;
        let (scene_editor, edit_mods) = (&mut self.scene_editor, &self.edit_mods);
        let studio = &mut self.studio;
        let side = &mut self.side;
        let hud = &mut self.hud;
        let source_picker = &mut self.source_picker;
        // The readouts show in the viewer: no panel, not in full screen.
        // The readouts go away with the viewer's pieces, unless their list of
        // sources is open.
        let away = viewer_mode && viewer.is_hidden() && !source_picker.is_open();
        let hud_show =
            model.hud && !model.mode.shows_panel() && !model.fullscreen && !creator_tiles && !away;
        let header = &mut self.header;
        let canvas_bar = &mut self.canvas_bar;
        let stats = self.core.stats();
        // Where the camera's picture goes (logical pixels of the window).
        let mut camera = None;
        let animations = self.animations;
        let toasts = &mut self.toasts;
        let settings_page = &mut self.settings_page;
        {
            {
                ui.begin(presenter.size(), scale);
                ui.set_inset_top(content_top_px / scale.max(0.1));
                ui.set_inset_left(rail_px / scale.max(0.1));
                if settings_mode {
                    let (w, h) = ui.logical_size();
                    settings_page.frame(
                        ui,
                        &model,
                        luminifex_ui::Rect::new(0.0, 0.0, w, h),
                        &pointer,
                        dt,
                    );
                    toasts.frame(ui, &model.theme, dt);
                } else if creator_tiles || creator_over {
                    // The tiles and the footer of the Creator.
                    ui.set_inset_left(0.0);
                    creator.frame(ui, &model, &pointer, dt);
                    camera = creator
                        .views()
                        .camera
                        .map(|r| (r, (0.0, content_top_px / scale.max(0.1))));
                    if rec.is_on() {
                        ui.set_inset_top(content_top_px / scale.max(0.1));
                        frame::fault_notice(ui, &model);
                    }
                    toasts.frame(ui, &model.theme, dt);
                } else {
                    // With the Studio open, the air around the two cards and a fine
                    // frame around the video.
                    studio::draw_card_frame(
                        ui,
                        &model.theme,
                        &place,
                        (
                            content_size.0 as f32 / scale.max(0.1),
                            content_size.1 as f32 / scale.max(0.1),
                        ),
                        fade,
                    );
                    studio::draw_bar(ui, canvas_bar, &model, &place, &bar_pointer, fade);
                    if model.mode == luminifex_domain::navigation::AppMode::Studio && fade > 0.0 {
                        ui.set_inset_top(content_top_px / scale.max(0.1));
                        ui.set_inset_left(0.0);
                        ui.set_opacity(fade);
                        let room = ui.logical_size();
                        studio_footer.frame(ui, &model, &pointer, room);
                        ui.set_opacity(1.0);
                    }
                    // What floats over the video anchors to the video's room.
                    // The layer editor sits on the picture, under the controls; what
                    // the controls (the pill) use is not the editor's.
                    let local = video_pointer
                        .pos
                        .map(|(x, y)| (x - place.video_logical.x, y - place.video_logical.y));
                    // Over the picture, the readouts and their list of sources
                    // go under the floating header, and so does their pointer.
                    let extra = if viewer_mode {
                        chrome.header_height() / scale.max(0.1) + 32.0
                    } else {
                        0.0
                    };
                    let over_list = source_picker.covers(local.map(|(x, y)| (x, y - extra)));
                    let editor_pointer = if viewer.wants_pointer(local)
                        || creator.wants_pointer(pointer.pos)
                        || over_list
                    {
                        Pointer {
                            pos: None,
                            wheel: 0.0,
                            just_pressed: false,
                            ..video_pointer
                        }
                    } else {
                        video_pointer
                    };
                    let v = place.video;
                    let area = (v.x / scale, v.y / scale, v.w / scale, v.h / scale);
                    scene_editor.frame(ui, &model, area, &editor_pointer, *edit_mods);
                    // From here on, what floats over the picture is drawn and
                    // pointed at relative to the video card.
                    let vl = place.video_logical;
                    let (rail_l, top_l) =
                        (rail_px / scale.max(0.1), content_top_px / scale.max(0.1));
                    let float_pointer = Pointer {
                        pos: video_pointer.pos.map(|(x, y)| (x - vl.x, y - vl.y)),
                        ..video_pointer
                    };
                    ui.set_inset_left(rail_l + vl.x);
                    ui.set_inset_top(top_l + vl.y);
                    ui.limit_width(Some(place.video_width));
                    // The pill anchors to the bottom of the video, above the
                    // transition bar, not to the window's.
                    ui.limit_height(Some(vl.h));
                    // Under the list the bar must not take the pointer either.
                    let hud_pointer = float_pointer.below(extra);
                    let bar_pointer = if source_picker.covers(hud_pointer.pos) {
                        Pointer {
                            pos: None,
                            ..float_pointer
                        }
                    } else {
                        float_pointer
                    };
                    // The pill is of the modes to play in: not of the Studio.
                    if viewer_mode {
                        viewer.frame(ui, &model, &bar_pointer, dt, animations);
                    }
                    ui.set_inset_top(top_l + vl.y + extra);
                    let hud_h =
                        hud.frame(ui, &model, stats, &hud_pointer, hud_show, dt, animations);
                    if hud.take_source_click() {
                        source_picker.toggle();
                    }
                    if !hud_show {
                        source_picker.close();
                    }
                    // What anchors to the top sits under the readouts.
                    ui.set_inset_top(top_l + vl.y + extra + hud_h);
                    ui.limit_height(Some((vl.h - extra - hud_h).max(0.0)));
                    if rec.is_on() && !creator_tiles {
                        luminifex_ui::rec::draw(
                            ui,
                            &model.theme,
                            rec.seconds,
                            rec.state == RecState::Starting,
                            animations,
                            None,
                        );
                    }
                    if rec.is_on() {
                        ui.set_inset_top(top_l);
                        ui.set_inset_left(0.0);
                        frame::fault_notice(ui, &model);
                        ui.set_inset_top(top_l + vl.y + extra + hud_h);
                    }
                    toasts.frame(ui, &model.theme, dt);
                    // The list of sources, over the rest of what floats.
                    ui.set_inset_top(top_l + vl.y + extra);
                    ui.limit_height(Some((vl.h - extra).max(0.0)));
                    source_picker.frame(ui, &model, &hud_pointer, hud.source_card());
                    ui.set_inset_top(top_l);
                    ui.set_inset_left(rail_l);
                    // The panel and the left column, on top, in the room they took.
                    ui.limit_width(None);
                    ui.limit_height(None);
                    side.frame(
                        ui,
                        &model,
                        stats,
                        place.side,
                        place.side_full_width,
                        &side_pointer,
                        dt,
                    );
                    studio.frame(
                        ui,
                        &model,
                        stats,
                        place.panel,
                        place.full_width,
                        &panel_pointer,
                        dt,
                    );
                }
                ui.set_opacity(frame_opacity);
                frame::draw(
                    ui,
                    &model,
                    &chrome,
                    frame::Parts {
                        header,
                        pointer: &header_pointer,
                        buttons,
                        stats,
                        hides_with: viewer_mode.then_some(&*viewer),
                    },
                    scale,
                );
                ui.set_opacity(1.0);
            }
        }
        let area = camera.map(|(view, origin)| camera_view::inset_rect(view, origin, scale));
        if let Err(e) = camera_view::show(presenter.as_mut(), &camera_slot, area) {
            luminifex_domain::log_warn!("camera upload failed: {e}");
            graphics_lost |= e.device_lost;
        }
        match presenter.present(&ui.draw_list(), capture) {
            Ok(Some(shot)) => self.save_screenshot(&shot),
            Ok(None) => {}
            Err(e) => {
                luminifex_domain::log_warn!("present failed: {e}");
                graphics_lost |= e.device_lost;
            }
        }
        graphics_lost |= self.presenter.as_ref().is_some_and(|p| p.device_lost());
        if graphics_lost {
            self.recreate_graphics();
        }
        if let Some(arrived) = arrived {
            self.core
                .note_latency(arrived.elapsed().as_secs_f64() * 1000.0);
        }

        self.hud_moving = self.hud.is_animating(hud_show);
        self.rendered_any = true;
        self.pointer.end_frame();
        self.hand_over_actions();
        self.store_header_links(scale);
        self.open_log_if_asked();
        if let Some(button) = self.header.take_window_button() {
            // The keyboard pressed a window button.
            self.pending_window_button = Some(button);
        }
        self.apply_host_requests();
        self.update_cursor();
    }
}
