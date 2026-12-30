use hudhook::imgui::Ui;

use crate::guide::Instruction;
use crate::overlay::theme;

pub(super) fn draw(ui: &Ui, instructions: &[Instruction]) {
    for item in instructions {
        if item.nested {
            ui.indent();
            ui.text("»");
            ui.same_line();
        } else {
            ui.bullet();
        }

        // Keep wrapped lines and fusion results aligned after the marker.
        ui.group(|| {
            if !item.text.is_empty() {
                ui.text_wrapped(item.text);
            }
            if let Some(bold) = item.bold {
                theme::bold_text(ui, bold);
            }
        });

        if item.nested {
            ui.unindent();
        }
    }
}
