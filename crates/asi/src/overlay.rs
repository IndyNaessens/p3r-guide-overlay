use hudhook::ImguiRenderLoop;
use hudhook::imgui::{Condition, Key, Ui};

pub struct Overlay {
    visible: bool,
}

impl Overlay {
    pub fn new() -> Self {
        Self { visible: true }
    }
}

impl ImguiRenderLoop for Overlay {
    fn render(&mut self, ui: &mut Ui) {
        if ui.is_key_pressed_no_repeat(Key::F1) {
            self.visible = !self.visible;
        }

        if !self.visible {
            return;
        }

        ui.window("P3R Guide")
            .position([24.0, 24.0], Condition::Always)
            .always_auto_resize(true)
            .no_inputs()
            .focus_on_appearing(false)
            .build(|| {
                ui.text("Overlay test");
                ui.separator();
                ui.text("F1  Hide / show guide");
            });
    }
}
