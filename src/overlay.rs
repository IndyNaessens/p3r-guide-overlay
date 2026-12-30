mod panel;
mod theme;

use hudhook::imgui::{Context, Key, Ui};
use hudhook::{ImguiRenderLoop, RenderContext};

use crate::game;
use crate::guide::{self, Day};

const REFRESH_SECONDS: f64 = 3.0;

#[derive(Default)]
pub struct Overlay {
    visible: bool,
    expanded: bool,
    next_refresh: f64,

    guide: Vec<Day>,
    day_index: Option<usize>,
    section_index: Option<usize>,
    title: String,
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
            self.day_index = None;
            self.section_index = None;
            self.title = "Calendar unavailable".into();
            return;
        };

        let date = sample.date;
        self.day_index = self.guide.iter().position(|day| day.date == date);

        let (section, label) = match (self.day(), sample.time_of_day) {
            (Some(day), Some(time)) => day.section_for(time),
            (None, Some(time)) => (None, time.label()),
            (_, None) => (None, "Unknown time"),
        };

        self.section_index = section;
        self.title = format!("{:02}/{:02}   {label}", date.month, date.day);

        if self.day_index.is_none() {
            self.title.push_str(" - No guide entry");
        }
    }

    fn day(&self) -> Option<&Day> {
        self.day_index.map(|index| &self.guide[index])
    }

    fn can_toggle_mode(&self) -> bool {
        self.section_index.is_some() && self.day().is_some_and(|day| day.sections.len() > 1)
    }

    fn compact_section(&self) -> Option<usize> {
        self.section_index.filter(|_| !self.expanded)
    }
}

impl ImguiRenderLoop for Overlay {
    fn initialize(&mut self, ctx: &mut Context, _: &mut dyn RenderContext) {
        theme::apply(ctx);
    }

    fn render(&mut self, ui: &mut Ui) {
        if ui.is_key_pressed_no_repeat(Key::F1) {
            self.visible = !self.visible;
            self.next_refresh = 0.0;
        }

        if !self.visible {
            return;
        }

        let previous_content = (self.day_index, self.compact_section());
        let now = ui.time();

        if now >= self.next_refresh {
            self.refresh_calendar(now);
        }

        if ui.is_key_pressed_no_repeat(Key::F2) && self.can_toggle_mode() {
            self.expanded = !self.expanded;
        }

        let reset_scroll = previous_content != (self.day_index, self.compact_section());

        panel::draw(ui, self, reset_scroll);
    }
}
