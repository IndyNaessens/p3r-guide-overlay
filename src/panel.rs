use hudhook::imgui::{Condition, Key, StyleColor, Ui};

use crate::guide::Instruction;
use crate::overlay::Overlay;
use crate::theme::{self, ACCENT, MUTED};

const SCROLL_STEP: f32 = 60.0;

pub fn draw(ui: &Ui, overlay: &Overlay, reset_scroll: bool) {
    let [width, height] = ui.io().display_size;
    let panel_width = (width * 0.4).min(520.0);
    let max_height = height * 0.6;

    ui.window("P3R Guide")
        .position([24.0, 24.0], Condition::Always)
        .size_constraints([panel_width, 0.0], [panel_width, max_height])
        .always_auto_resize(true)
        .title_bar(false)
        .menu_bar(true)
        .no_inputs()
        .focus_on_appearing(false)
        .build(|| {
            draw_header(ui, overlay);
            update_scroll_position(ui, reset_scroll);
            draw_guide_content(ui, overlay);
        });
}

fn draw_header(ui: &Ui, overlay: &Overlay) {
    ui.menu_bar(|| {
        ui.text(&overlay.title);

        let mut right = ui.window_size()[0] - theme::PADDING;
        let [title_end, y] = ui.cursor_pos();
        let mut draw_shortcut_if_it_fits = |text: &str, color| {
            right -= ui.calc_text_size(text)[0];
            if right < title_end {
                return;
            }
            ui.set_cursor_pos([right, y]);
            ui.text_colored(color, text);
            right -= theme::GAP;
        };

        if ui.scroll_max_y() > 0.0 {
            draw_shortcut_if_it_fits("F3/F4 Scroll", MUTED);
        }

        if overlay.can_toggle_full_day() {
            let toggle = if overlay.expanded {
                "F2 Current"
            } else {
                "F2 Full day"
            };
            draw_shortcut_if_it_fits(toggle, ACCENT);
        }

        draw_shortcut_if_it_fits("F1 Hide", MUTED);
    });
}

fn update_scroll_position(ui: &Ui, reset_scroll: bool) {
    if reset_scroll {
        ui.set_scroll_y(0.0);
    } else if ui.is_key_pressed(Key::F3) {
        ui.set_scroll_y(ui.scroll_y() - SCROLL_STEP);
    } else if ui.is_key_pressed(Key::F4) {
        ui.set_scroll_y(ui.scroll_y() + SCROLL_STEP);
    }
}

fn draw_guide_content(ui: &Ui, overlay: &Overlay) {
    let Some(day) = overlay.current_day() else {
        return;
    };

    if let Some(index) = overlay.compact_section_index() {
        if day.has_elizabeth_requests {
            ui.text_colored(ACCENT, "Elizabeth Requests today - F2 for details");
        }

        draw_instruction_list(ui, &day.sections[index].instructions);
        return;
    }

    for (index, section) in day.sections.iter().enumerate() {
        let dimmed = overlay
            .current_section_index
            .is_some_and(|current| current != index);
        ui.text_colored(if dimmed { MUTED } else { ACCENT }, section.title);

        let _color = dimmed.then(|| ui.push_style_color(StyleColor::Text, MUTED));
        draw_instruction_list(ui, &section.instructions);
        ui.spacing();
    }
}

fn draw_instruction_list(ui: &Ui, instructions: &[Instruction]) {
    for instruction in instructions {
        if instruction.nested {
            ui.indent();
            ui.text("»");
            ui.same_line();
        } else {
            ui.bullet();
        }

        // Keep wrapped lines and fusion results aligned after the marker.
        ui.group(|| {
            if !instruction.text.is_empty() {
                ui.text_wrapped(instruction.text);
            }
            if let Some(bold) = instruction.bold {
                theme::draw_bold_text(ui, bold);
            }
        });

        if instruction.nested {
            ui.unindent();
        }
    }
}
