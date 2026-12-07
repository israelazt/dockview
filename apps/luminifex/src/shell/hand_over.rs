//! What the interface asked for in a frame, handed to the application.

use super::*;

impl Shell {
    /// Takes the actions every piece of the interface collected in the frame
    /// and gives them to the core, in the order the pieces are on screen.
    pub(super) fn hand_over_actions(&mut self) {
        let actions = self.controls.take_actions();
        let viewer_actions = self.viewer.take_actions();
        let creator_actions = self.creator.take_actions();
        for key in self.creator.take_notices() {
            self.toast(key, ToastKind::Info);
        }
        let editor = self.scene_editor.take_actions();
        for action in actions
            .into_iter()
            .chain(viewer_actions)
            .chain(creator_actions)
            .chain(self.hud.take_actions())
            .chain(self.source_picker.take_actions())
            .chain(self.canvas_bar.take_actions())
            .chain(self.settings_page.take_actions())
            .chain(self.header.take_actions())
            .chain(self.studio.take_actions())
            .chain(self.side.take_actions())
            .chain(editor)
        {
            if action == luminifex_domain::view::Action::OpenStats {
                // The Studio opens on its statistics.
                self.studio.open_section(StudioSection::Stats);
                self.side.open_section(StudioSection::Stats);
            }
            // With no picture, full screen and the photo say why they wait.
            let model = self.core.model();
            if let Some(key) = luminifex_ui::viewer::no_signal_notice(&model, &action) {
                self.toast(key, ToastKind::Info);
                continue;
            }
            self.core.apply(action);
        }
    }
}
