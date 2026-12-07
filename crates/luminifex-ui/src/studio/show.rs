//! Which section is on show: the one unfolded in the list, or the one the
//! right column holds.

use super::{RightView, Scope, StudioPanel, StudioSection};

impl StudioPanel {
    /// Unfolds `section` (for the command line, which starts with one open).
    pub fn unfold(&mut self, section: StudioSection) {
        self.open_section(section);
        if let Some(i) = StudioSection::ALL.iter().position(|s| *s == section) {
            if self.scope == Scope::Full {
                self.amount[i] = 1.0;
            }
        }
    }

    /// Shows `section`: unfolds it with the usual animation in the list, or
    /// puts it in the right column.
    pub fn open_section(&mut self, section: StudioSection) {
        match self.scope {
            Scope::Full => {
                if let Some(i) = StudioSection::ALL.iter().position(|s| *s == section) {
                    self.open[i] = true;
                }
            }
            Scope::Main => {
                self.view = if section == StudioSection::Scenes {
                    RightView::Layers
                } else {
                    RightView::Section(section)
                };
                self.scroll_target = 0.0;
            }
            Scope::Side => {}
        }
    }

    /// Whether `section` is on show: the panel is on screen and the section is
    /// in sight (the application refreshes the lists it shows then).
    pub fn shows(&self, section: StudioSection) -> bool {
        self.area.is_some()
            && match self.scope {
                Scope::Full => self.is_open(section),
                Scope::Side => section == StudioSection::Scenes,
                Scope::Main => match self.view {
                    RightView::Add => section == StudioSection::Sources,
                    RightView::Section(on) => on == section,
                    RightView::Layers | RightView::More => false,
                },
            }
    }
}
