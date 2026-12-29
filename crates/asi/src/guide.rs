use crate::calendar::GameDate;

pub struct Day {
    pub date: GameDate,
    pub sections: Vec<Section>,
}

pub struct Section {
    pub title: &'static str,
    pub instructions: String,
}

pub fn load() -> Vec<Day> {
    let guide = include_str!("../../../data/ave.md");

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

    let sections = sections.filter_map(parse_section).collect();

    Some(Day { date, sections })
}

fn parse_section(block: &'static str) -> Option<Section> {
    let (title, body) = block.split_once('\n')?;

    let title = match title {
        "After SChool" | "After SSchool" => "After School",
        other => other,
    };

    // Only the bullet list belongs to this section. Keep its indentation.
    let bullets: Vec<_> = body
        .lines()
        .take_while(|line| line.trim_start().starts_with("* "))
        .collect();

    let instructions = bullets.join("\n").replace("**", "").replace("* ", "- ");

    Some(Section {
        title,
        instructions,
    })
}
