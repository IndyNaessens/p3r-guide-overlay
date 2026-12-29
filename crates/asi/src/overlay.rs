mod panel;

use hudhook::ImguiRenderLoop;
use hudhook::imgui::{Key, Ui};

use crate::calendar::TimeOfDay;
use crate::game;
use crate::guide::{self, Day};

const REFRESH_SECONDS: f64 = 3.0;

#[derive(Default)]
pub struct Overlay {
    visible: bool,
    next_refresh: f64,

    guide: Vec<Day>,
    day_index: Option<usize>,
    heading: String,
}

impl Overlay {
    pub fn new() -> Self {
        Self {
            guide: guide::load(),
            ..Self::default()
        }
    }

    fn refresh_calendar(&mut self, now: f64) {
        self.next_refresh = now + REFRESH_SECONDS;

        let Some(sample) = game::read_calendar() else {
            self.heading = "Calendar unavailable".into();
            self.day_index = None;
            return;
        };

        let date = sample.date;
        let time = sample.time_of_day.map_or("Unknown time", TimeOfDay::label);

        self.heading = format!("{:02}/{:02}  {time}", date.month, date.day);
        self.day_index = self.guide.iter().position(|day| day.date == date);

        if self.day_index.is_none() {
            self.heading.push_str(" - No guide entry");
        }
    }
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

        let previous_day = self.day_index;
        let now = ui.time();

        if now >= self.next_refresh {
            self.refresh_calendar(now);
        }

        let day = self.day_index.map(|index| &self.guide[index]);
        let day_changed = previous_day != self.day_index;

        panel::draw(ui, &self.heading, day, day_changed);
    }
}
