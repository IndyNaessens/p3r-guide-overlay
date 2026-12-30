use crate::calendar::{GameDate, TimeOfDay};

pub struct Day {
    pub date: GameDate,
    pub sections: Vec<Section>,
    pub has_elizabeth_requests: bool,
}

pub struct Section {
    pub title: &'static str,
    pub instructions: Vec<Instruction>,
}

pub struct Instruction {
    pub nested: bool,
    pub text: &'static str,
    pub bold: Option<&'static str>,
}

impl Day {
    pub fn section_index_and_time_label(&self, time: TimeOfDay) -> (Option<usize>, &'static str) {
        // The walkthrough files Tartarus visits under Evening.
        let heading = match time {
            TimeOfDay::DarkHour => TimeOfDay::Evening.label(),
            TimeOfDay::Pm => "Daytime",
            _ => time.label(),
        };

        let section_index = self
            .sections
            .iter()
            .position(|section| section.title == heading);

        let time_label = match (time, section_index) {
            (TimeOfDay::Pm, Some(_)) => heading,
            _ => time.label(),
        };

        (section_index, time_label)
    }
}

pub fn parse_embedded_walkthrough() -> Vec<Day> {
    let guide = include_str!("../data/ave.md");

    guide.split("\n#### ").filter_map(parse_day).collect()
}

fn parse_day(block: &'static str) -> Option<Day> {
    let mut sections = block.split("\n##### ");

    // Each day starts with a heading like "Thu 4/23".
    let heading = sections.next()?;
    let month_and_day = heading.split_whitespace().nth(1)?;
    let (month, day) = month_and_day.split_once('/')?;

    let date = GameDate {
        month: month.parse().ok()?,
        day: day.parse().ok()?,
    };

    let sections: Vec<_> = sections.filter_map(parse_section).collect();
    let has_elizabeth_requests = sections
        .iter()
        .any(|section| section.title == "Elizabeth Requests");

    Some(Day {
        date,
        sections,
        has_elizabeth_requests,
    })
}

fn parse_section(block: &'static str) -> Option<Section> {
    let (title, body) = block.split_once('\n')?;

    let title = match title {
        "After SChool" | "After SSchool" => "After School",
        other => other,
    };

    let instructions = body.lines().map_while(parse_instruction).collect();

    Some(Section {
        title,
        instructions,
    })
}

fn parse_instruction(line: &'static str) -> Option<Instruction> {
    let nested = line.starts_with(' ');
    let text = line.trim_start().strip_prefix("* ")?;

    // The pinned guide bolds either the whole instruction or a fusion result.
    let (text, bold) = match text.strip_suffix("**").and_then(|s| s.split_once("**")) {
        Some((prefix, result)) => (prefix.trim_end(), Some(result)),
        None => (text, None),
    };

    Some(Instruction { nested, text, bold })
}
