use hudhook::imgui::{Condition, Key, Ui};

use crate::guide::Day;

const SECTION_COLOR: [f32; 4] = [0.45, 0.85, 1.0, 1.0];
const SCROLL_STEP: f32 = 60.0;

pub(super) fn draw(ui: &Ui, heading: &str, day: Option<&Day>, day_changed: bool) {
    let [width, height] = ui.io().display_size;
    let panel_width = (width * 0.4).min(520.0);
    let panel_height = height * 0.6;

    ui.window("P3R Guide")
        .position([24.0, 24.0], Condition::Always)
        .size([panel_width, panel_height], Condition::Always)
        .no_inputs()
        .focus_on_appearing(false)
        .build(|| {
            ui.text(heading);
            ui.text("F1  Hide    F3 / F4  Scroll");

            if let Some(day) = day {
                ui.separator();
                draw_instructions(ui, day, day_changed);
            }
        });
}

fn draw_instructions(ui: &Ui, day: &Day, day_changed: bool) {
    ui.child_window("Instructions").no_inputs().build(|| {
        handle_scrolling(ui, day_changed);

        for section in &day.sections {
            ui.text_colored(SECTION_COLOR, section.title);
            ui.text_wrapped(&section.instructions);
        }
    });
}

fn handle_scrolling(ui: &Ui, day_changed: bool) {
    if day_changed {
        ui.set_scroll_y(0.0);
    } else if ui.is_key_pressed(Key::F3) {
        ui.set_scroll_y(ui.scroll_y() - SCROLL_STEP);
    } else if ui.is_key_pressed(Key::F4) {
        ui.set_scroll_y(ui.scroll_y() + SCROLL_STEP);
    }
}
