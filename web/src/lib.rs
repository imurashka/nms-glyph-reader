use std::sync::Mutex;

use nms_glyph_reader::{Area, Reading};

#[path = "../../src/answer.rs"]
mod answer;

static ANSWER: Mutex<String> = Mutex::new(String::new());

/// Reserves `len` bytes in the module's memory for the page to copy a file name or a picture
/// file into, and returns where they start. [`read_picture`] and [`cannot_open`] take them back.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut bytes = Vec::<u8>::with_capacity(len);
    let pointer = bytes.as_mut_ptr();
    std::mem::forget(bytes);
    pointer
}

/// Reads the picture file at `pointer` named by the UTF-8 text at `name`, and keeps one line of
/// JSON, which [`answer()`] points at: the picture's TXT, JSON and CSV lines and the values its
/// card shows. Returns the line's length in bytes.
///
/// # Safety
///
/// Each pointer and its length must come from one call of [`alloc`] whose bytes the page has
/// filled, and are not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_picture(
    name: *mut u8,
    name_len: usize,
    pointer: *mut u8,
    len: usize,
) -> usize {
    let name = unsafe { string_at(name, name_len) };
    let bytes = unsafe { Vec::from_raw_parts(pointer, len, len) };
    keep(card(
        &name,
        nms_glyph_reader::read(&bytes).map_err(|error| error.to_string()),
    ))
}

/// Keeps the line of JSON, as [`read_picture`] does, for a picture named by the UTF-8 text at
/// `name` that the page could not open for the reason at `reason`.
///
/// # Safety
///
/// As for [`read_picture`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cannot_open(
    name: *mut u8,
    name_len: usize,
    reason: *mut u8,
    reason_len: usize,
) -> usize {
    let name = unsafe { string_at(name, name_len) };
    let reason = unsafe { string_at(reason, reason_len) };
    keep(card(&name, Err(reason)))
}

/// Keeps the CSV header line, which [`answer()`] points at; returns its length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn csv_header() -> usize {
    keep(answer::CSV_HEADER.to_owned())
}

/// Where the text the last call kept starts.
#[unsafe(no_mangle)]
pub extern "C" fn answer() -> *const u8 {
    ANSWER.lock().unwrap().as_ptr()
}

unsafe fn string_at(pointer: *mut u8, len: usize) -> String {
    String::from_utf8_lossy(&unsafe { Vec::from_raw_parts(pointer, len, len) }).into_owned()
}

fn keep(text: String) -> usize {
    let mut stored = ANSWER.lock().unwrap();
    *stored = text;
    stored.len()
}

fn card(name: &str, reading: Result<Reading, String>) -> String {
    let values = match &reading {
        Ok(found) => {
            let address = found.address.as_deref();
            format!(
                "\"address\":{},\"universal_address\":{},\"coords\":{},\"galaxy\":{},\"glyphs_area\":{},\"galaxy_area\":{}",
                answer::json_or_null(address),
                answer::json_or_null(found.universal_address().as_deref()),
                answer::json_or_null(address.map(answer::coords).as_deref()),
                answer::json_or_null(found.galaxy.as_deref()),
                box_of(found.glyphs_area),
                box_of(found.galaxy_area)
            )
        }
        Err(error) => format!("\"error\":{}", answer::json_string(error)),
    };
    format!(
        "{{\"lines\":{{\"txt\":{},\"json\":{},\"csv\":{}}},{values}}}",
        answer::json_string(&answer::text(name, &reading, true)),
        answer::json_string(&answer::json(name, &reading)),
        answer::json_string(&answer::csv(name, &reading)),
    )
}

fn box_of(area: Option<Area>) -> String {
    area.map_or("null".to_owned(), |a| {
        format!("[{},{},{},{}]", a.x, a.y, a.width, a.height)
    })
}
