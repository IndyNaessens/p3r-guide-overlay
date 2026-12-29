use hudhook::ImguiRenderLoop;
use hudhook::imgui::{Condition, Key, Ui};

use crate::calendar::{CalendarSample, TimeOfDay};
use crate::game;

const REFRESH_SECONDS: f64 = 3.0;

pub struct Overlay {
    visible: bool,
    next_refresh: f64,
    calendar_text: String,
}

impl Overlay {
    pub fn new() -> Self {
        Self {
            visible: true,
            next_refresh: 0.0,
            calendar_text: String::new(),
        }
    }
}

fn format_calendar(sample: Option<CalendarSample>) -> String {
    let Some(sample) = sample else {
        return "Calendar unavailable".into();
    };

    let date = sample.date;
    let time = sample.time_of_day.map_or("Unknown time", TimeOfDay::label);
    format!("Sample: {:02}/{:02}  {time}", date.month, date.day)
}

impl ImguiRenderLoop for Overlay {
    fn render(&mut self, ui: &mut Ui) {
        if ui.is_key_pressed_no_repeat(Key::F1) {
            self.visible = !self.visible;
            self.next_refresh = 0.0;
        }

        if !self.visible {
            return;
        }

        let now = ui.time();
        if now >= self.next_refresh {
            self.calendar_text = format_calendar(game::read_calendar());
            self.next_refresh = now + REFRESH_SECONDS;
        }

        ui.window("P3R Guide")
            .position([24.0, 24.0], Condition::Always)
            .always_auto_resize(true)
            .no_inputs()
            .focus_on_appearing(false)
            .build(|| {
                ui.text(&self.calendar_text);
                ui.separator();
                ui.text("F1  Hide / show guide");
            });
    }
}
