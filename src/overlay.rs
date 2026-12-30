use hudhook::imgui::{Context, Key, Ui};
use hudhook::{ImguiRenderLoop, RenderContext};

use crate::guide::{self, Day};
use crate::{game, panel, theme};

const CALENDAR_REFRESH_SECONDS: f64 = 3.0;

#[derive(Default)]
pub struct Overlay {
    visible: bool,
    pub(crate) expanded: bool,
    next_refresh_at: f64,

    guide: Vec<Day>,
    current_day_index: Option<usize>,
    pub(crate) current_section_index: Option<usize>,
    pub(crate) title: String,
}

impl Overlay {
    pub fn new() -> Self {
        Self {
            guide: guide::parse_embedded_walkthrough(),
            ..Self::default()
        }
    }
}

impl ImguiRenderLoop for Overlay {
    fn initialize(&mut self, ctx: &mut Context, _: &mut dyn RenderContext) {
        theme::configure_fonts_and_style(ctx);
    }

    fn render(&mut self, ui: &mut Ui) {
        if ui.is_key_pressed_no_repeat(Key::F1) {
            self.visible = !self.visible;
            self.next_refresh_at = 0.0;
        }

        if !self.visible {
            return;
        }

        let previous_day = self.current_day_index;
        let previous_compact_section = self.compact_section_index();

        let now = ui.time();
        if now >= self.next_refresh_at {
            self.refresh_guide_from_calendar();
            self.next_refresh_at = now + CALENDAR_REFRESH_SECONDS;
        }

        if ui.is_key_pressed_no_repeat(Key::F2) && self.can_toggle_full_day() {
            self.expanded = !self.expanded;
        }

        let reset_scroll = previous_day != self.current_day_index
            || previous_compact_section != self.compact_section_index();
        panel::draw(ui, self, reset_scroll);
    }
}

impl Overlay {
    fn refresh_guide_from_calendar(&mut self) {
        let Some(sample) = game::read_calendar() else {
            self.current_day_index = None;
            self.current_section_index = None;
            self.title = "Calendar unavailable".into();
            return;
        };

        let date = sample.date;
        self.current_day_index = self.guide.iter().position(|day| day.date == date);

        let (section_index, time_label) = match (self.current_day(), sample.time_of_day) {
            (Some(day), Some(time)) => day.section_index_and_time_label(time),
            (None, Some(time)) => (None, time.label()),
            (_, None) => (None, "Unknown time"),
        };

        self.current_section_index = section_index;
        self.title = format!("{:02}/{:02}   {time_label}", date.month, date.day);
        if self.current_day_index.is_none() {
            self.title.push_str(" - No guide entry");
        }
    }

    pub(crate) fn current_day(&self) -> Option<&Day> {
        self.current_day_index.map(|index| &self.guide[index])
    }

    pub(crate) fn can_toggle_full_day(&self) -> bool {
        self.current_section_index.is_some()
            && self.current_day().is_some_and(|day| day.sections.len() > 1)
    }

    pub(crate) fn compact_section_index(&self) -> Option<usize> {
        self.current_section_index.filter(|_| !self.expanded)
    }
}
