use nms_glyph_reader::Reading;

pub const CSV_HEADER: &str = "file,address,coords,galaxy,galaxy_number,error,universal_address";

pub fn coords(address: &str) -> String {
    let digit = |range: std::ops::Range<usize>| u32::from_str_radix(&address[range], 16).unwrap();
    let x = (digit(9..12) + 0x7FF) & 0xFFF;
    let y = (digit(4..6) + 0x7F) & 0xFF;
    let z = (digit(6..9) + 0x7FF) & 0xFFF;
    format!("{x:04X}:{y:04X}:{z:04X}:{:04X}", digit(1..4))
}

pub fn text(file: &str, reading: &Result<Reading, String>, named: bool) -> String {
    let answer = match reading {
        Err(error) => format!("cannot open ({error})"),
        Ok(reading) => match (
            &reading.address,
            &reading.galaxy,
            reading.universal_address(),
        ) {
            (Some(address), Some(galaxy), Some(universal)) => {
                format!("{address} {} {universal} {galaxy}", coords(address))
            }
            (Some(address), _, _) => format!("{address} {}", coords(address)),
            (None, Some(galaxy), _) => format!("no address, {galaxy}"),
            (None, None, _) => "no address".to_owned(),
        },
    };
    if named {
        format!("{file}: {answer}")
    } else {
        answer
    }
}

pub fn json(file: &str, reading: &Result<Reading, String>) -> String {
    let reading = match reading {
        Ok(reading) => reading,
        Err(error) => {
            return format!(
                "{{\"file\":{},\"error\":{}}}",
                json_string(file),
                json_string(error)
            );
        }
    };
    let address = reading.address.as_deref();
    format!(
        "{{\"file\":{},\"address\":{},\"coords\":{},\"galaxy\":{},\"galaxy_number\":{},\"universal_address\":{}}}",
        json_string(file),
        json_or_null(address),
        json_or_null(address.map(coords).as_deref()),
        json_or_null(reading.galaxy.as_deref()),
        reading
            .galaxy_number()
            .map_or("null".to_owned(), |number| number.to_string()),
        json_or_null(reading.universal_address().as_deref()),
    )
}

pub fn json_or_null(value: Option<&str>) -> String {
    value.map_or("null".to_owned(), json_string)
}

pub fn json_string(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            control if control < ' ' => quoted.push_str(&format!("\\u{:04x}", control as u32)),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

pub fn csv(file: &str, reading: &Result<Reading, String>) -> String {
    let cells = match reading {
        Ok(reading) => [
            reading.address.clone(),
            reading.address.as_deref().map(coords),
            reading.galaxy.clone(),
            reading.galaxy_number().map(|number| number.to_string()),
            None,
            reading.universal_address(),
        ],
        Err(error) => [None, None, None, None, Some(error.clone()), None],
    };
    std::iter::once(csv_cell(file))
        .chain(
            cells
                .iter()
                .map(|cell| csv_cell(cell.as_deref().unwrap_or(""))),
        )
        .collect::<Vec<_>>()
        .join(",")
}

fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(address: Option<&str>, galaxy: Option<&str>) -> Result<Reading, String> {
        let mut reading = Reading::default();
        reading.address = address.map(str::to_owned);
        reading.galaxy = galaxy.map(str::to_owned);
        Ok(reading)
    }

    fn not_found() -> Result<Reading, String> {
        Err("file not found".to_owned())
    }

    #[test]
    fn coords_are_the_signal_booster_spelling() {
        assert_eq!(coords("217EB09D79D7"), "01D6:002F:01D6:017E");
        assert_eq!(coords("00380256EC6B"), "046A:0081:0D6D:0038");
        assert_eq!(coords("0079009D9690"), "0E8F:007F:01D8:0079");
    }

    #[test]
    fn text_names_what_was_found() {
        let address = Some("217EB09D79D7");
        assert_eq!(
            text("a.png", &reading(address, Some("Euclid")), false),
            "217EB09D79D7 01D6:002F:01D6:017E 00217E00B09D79D7 Euclid"
        );
        assert_eq!(
            text("a.png", &reading(address, Some("Hilbert Dimension")), false),
            "217EB09D79D7 01D6:002F:01D6:017E 00217E01B09D79D7 Hilbert Dimension"
        );
        assert_eq!(
            text("a.png", &reading(address, None), false),
            "217EB09D79D7 01D6:002F:01D6:017E"
        );
        assert_eq!(
            text("a.png", &reading(None, Some("Euclid")), false),
            "no address, Euclid"
        );
        assert_eq!(text("a.png", &reading(None, None), false), "no address");
        assert_eq!(
            text("c.png", &not_found(), false),
            "cannot open (file not found)"
        );
    }

    #[test]
    fn json_gives_every_field_and_null_for_a_missing_one() {
        assert_eq!(
            json("a.png", &reading(Some("217EB09D79D7"), Some("Euclid"))),
            r#"{"file":"a.png","address":"217EB09D79D7","coords":"01D6:002F:01D6:017E","galaxy":"Euclid","galaxy_number":1,"universal_address":"00217E00B09D79D7"}"#
        );
        assert_eq!(
            json("b.png", &reading(None, Some("Euclid"))),
            r#"{"file":"b.png","address":null,"coords":null,"galaxy":"Euclid","galaxy_number":1,"universal_address":null}"#
        );
        assert_eq!(
            json("b.png", &reading(Some("217EB09D79D7"), None)),
            r#"{"file":"b.png","address":"217EB09D79D7","coords":"01D6:002F:01D6:017E","galaxy":null,"galaxy_number":null,"universal_address":null}"#
        );
        assert_eq!(
            json("c.png", &not_found()),
            r#"{"file":"c.png","error":"file not found"}"#
        );
        assert_eq!(
            json_string("C:\\a \"b\"\n\u{1}"),
            r#""C:\\a \"b\"\n\u0001""#
        );
    }

    #[test]
    fn csv_leaves_a_missing_cell_empty_and_quotes_as_rfc_4180() {
        assert_eq!(
            csv("a.png", &reading(Some("217EB09D79D7"), Some("Euclid"))),
            "a.png,217EB09D79D7,01D6:002F:01D6:017E,Euclid,1,,00217E00B09D79D7"
        );
        assert_eq!(
            csv("b.png", &reading(None, Some("Euclid"))),
            "b.png,,,Euclid,1,,"
        );
        assert_eq!(
            csv("b.png", &reading(Some("217EB09D79D7"), None)),
            "b.png,217EB09D79D7,01D6:002F:01D6:017E,,,,"
        );
        assert_eq!(csv("c.png", &not_found()), "c.png,,,,,file not found,");
        assert_eq!(
            csv("a, \"b\".png", &reading(None, None)),
            "\"a, \"\"b\"\".png\",,,,,,"
        );
    }
}
