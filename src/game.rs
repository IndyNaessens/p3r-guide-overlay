//! Read P3R's live state without calling Unreal or retaining game objects.

use crate::calendar::CalendarSample;
use crate::memory::{executable_base_address, read_bytes, read_pointer};

// GetUGlobalWork loads the engine pointer from this slot.
const ENGINE_LOAD_OFFSET: usize = 0x0122_AC9A;
const ENGINE_LOAD: [u8; 7] = [0x48, 0x8B, 0x0D, 0xA7, 0xA2, 0x6C, 0x04];
const ENGINE_SLOT: usize = 0x058F_4F48;

const VIEWPORT: usize = 0x780;
const WORLD_CONTEXTS: usize = 0xC38;
const POINTER_SIZE: usize = size_of::<usize>();
const CONTEXT_VIEWPORT: usize = 0x210;
const GAME_INSTANCE: usize = 0x218;
const CALENDAR: usize = 0xA8E0;

pub fn read_calendar() -> Option<CalendarSample> {
    let instance = find_active_game_instance()?;

    // The calendar stores a four-byte day offset followed by one time byte.
    let [a, b, c, d, time] = read_bytes(instance + CALENDAR)?;
    let days_since_april_1 = u32::from_le_bytes([a, b, c, d]);

    CalendarSample::from_raw(days_since_april_1, time)
}

fn find_active_game_instance() -> Option<usize> {
    let engine = read_engine_pointer()?;
    let viewport = read_pointer(engine + VIEWPORT)?;

    // Unreal stores the world array as a pointer followed by its length.
    let world_array = engine + WORLD_CONTEXTS;
    let contexts = read_pointer(world_array)?;
    let context_count = u32::from_le_bytes(read_bytes(world_array + POINTER_SIZE)?);

    // A standalone session has very few worlds. Bound the search on bad data.
    if !(1..=16).contains(&context_count) {
        return None;
    }

    // During transitions, only the world attached to our viewport is relevant.
    for index in 0..context_count as usize {
        let context = read_pointer(contexts + index * POINTER_SIZE)?;
        if read_pointer(context + CONTEXT_VIEWPORT) == Some(viewport) {
            return read_pointer(context + GAME_INSTANCE);
        }
    }

    None
}

fn read_engine_pointer() -> Option<usize> {
    let base = executable_base_address()?;

    // An update can move the engine slot even when the calendar is unchanged.
    if read_bytes::<7>(base + ENGINE_LOAD_OFFSET)? != ENGINE_LOAD {
        return None;
    }

    read_pointer(base + ENGINE_SLOT)
}
