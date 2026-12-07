//! What the interface asked for in a frame, handed to the application.

use super::*;

impl Shell {
    /// Takes the actions every piece of the interface collected in the frame
    /// and gives them to the core, in the order the pieces are on screen.
    pub(super) fn hand_over_actions(&mut self) {
        let viewer_actions = self.viewer.take_actions();
        let creator_actions = self.creator.take_actions();
        let footer_actions = self.studio_footer.take_actions();
        if let Some(section) = self.studio_footer.take_section() {
            self.studio.open_section(section);
            self.side.open_section(section);
        }
        for key in self.creator.take_notices() {
            self.toast(key, ToastKind::Info);
        }
        // A new scene opens the list of what to put in it.
        if self.side.take_new_scene() {
            self.studio.show_add();
        }
        let editor = self.scene_editor.take_actions();
        for action in viewer_actions
            .into_iter()
            .chain(creator_actions)
            .chain(footer_actions)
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
