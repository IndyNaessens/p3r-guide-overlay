#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarSample {
    pub date: GameDate,
    pub time_of_day: Option<TimeOfDay>,
}

impl CalendarSample {
    /// An unknown time still lets us show the whole day's guide.
    pub fn from_raw(days_since_april_1: u32, time: u8) -> Option<Self> {
        Some(Self {
            date: GameDate::from_days_since_april_1(days_since_april_1)?,
            time_of_day: TimeOfDay::from_raw(time),
        })
    }
}

/// A date in the base game's April 2009 to March 2010 school year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameDate {
    pub month: u8,
    pub day: u8,
}

impl GameDate {
    /// A zero-based offset: April 1 is day 0. Reject dates outside this school year.
    pub fn from_days_since_april_1(mut days: u32) -> Option<Self> {
        // February 2010 has 28 days. Calendar coverage extends beyond the guide.
        const MONTHS: [(u8, u32); 12] = [
            (4, 30),
            (5, 31),
            (6, 30),
            (7, 31),
            (8, 31),
            (9, 30),
            (10, 31),
            (11, 30),
            (12, 31),
            (1, 31),
            (2, 28),
            (3, 31),
        ];

        for (month, length) in MONTHS {
            if days < length {
                return Some(Self {
                    month,
                    day: (days + 1) as u8,
                });
            }

            days -= length;
        }

        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    EarlyMorning,
    Morning,
    Am,
    Noon,
    Pm,
    AfterSchool,
    Evening,
    DarkHour,
    Midnight,
}

impl TimeOfDay {
    /// Decode P3R's ECldTimeZone. Zero means no time; 10 and 11 are sentinels.
    pub fn from_raw(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::EarlyMorning),
            2 => Some(Self::Morning),
            3 => Some(Self::Am),
            4 => Some(Self::Noon),
            5 => Some(Self::Pm),
            6 => Some(Self::AfterSchool),
            7 => Some(Self::Evening),
            8 => Some(Self::DarkHour),
            9 => Some(Self::Midnight),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::EarlyMorning => "Early Morning",
            Self::Morning => "Morning",
            Self::Am => "AM",
            Self::Noon => "Noon",
            Self::Pm => "PM",
            Self::AfterSchool => "After School",
            Self::Evening => "Evening",
            Self::DarkHour => "Dark Hour",
            Self::Midnight => "Midnight",
        }
    }
}
