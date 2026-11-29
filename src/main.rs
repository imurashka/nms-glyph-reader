use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use nms_glyph_reader::Reading;

mod answer;

use answer::{CSV_HEADER, csv, json, text};

const USAGE: &str = "Usage: nms-glyph-reader [-f text|json|csv] <screenshot>...\nOr drag a screenshot onto nms-glyph-reader.exe.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
    Csv,
}

fn main() -> ExitCode {
    let (format, paths) = match parse(std::env::args_os().skip(1)) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if paths.is_empty() {
        println!("{USAGE}");
        wait_if_opened_from_explorer();
        return ExitCode::from(2);
    }
    if format == Format::Csv {
        println!("{CSV_HEADER}");
    }
    let mut code = 0;
    for path in &paths {
        let file = path.display().to_string();
        let reading = std::fs::read(path)
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::NotFound => "file not found".to_owned(),
                _ => error.to_string(),
            })
            .and_then(|bytes| nms_glyph_reader::read(&bytes).map_err(|error| error.to_string()));
        code = code.max(match &reading {
            Ok(Reading {
                address: Some(_), ..
            }) => 0,
            Ok(_) => 1,
            Err(_) => 2,
        });
        let line = match format {
            Format::Text => text(&file, &reading, paths.len() > 1),
            Format::Json => json(&file, &reading),
            Format::Csv => csv(&file, &reading),
        };
        println!("{line}");
    }
    wait_if_opened_from_explorer();
    ExitCode::from(code)
}

fn parse(mut args: impl Iterator<Item = OsString>) -> Result<(Format, Vec<PathBuf>), String> {
    let mut format = Format::Text;
    let mut paths = Vec::new();
    while let Some(arg) = args.next() {
        let name = match arg.to_str() {
            Some("-f" | "--format") => args.next().ok_or("-f needs a format: text, json or csv")?,
            Some(option) if option.starts_with("--format=") => option["--format=".len()..].into(),
            Some(option) if option.starts_with('-') && option.len() > 1 => {
                return Err(format!("unknown option {option}"));
            }
            _ => {
                paths.push(PathBuf::from(arg));
                continue;
            }
        };
        format = match name.to_str() {
            Some("text") => Format::Text,
            Some("json") => Format::Json,
            Some("csv") => Format::Csv,
            _ => {
                return Err(format!(
                    "unknown format {}: use text, json or csv",
                    name.to_string_lossy()
                ));
            }
        };
    }
    Ok((format, paths))
}

#[cfg(windows)]
fn wait_if_opened_from_explorer() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
    }
    let mut processes = [0u32; 2];
    if unsafe { GetConsoleProcessList(processes.as_mut_ptr(), 2) } == 1 {
        println!();
        println!("Press Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}

#[cfg(not(windows))]
fn wait_if_opened_from_explorer() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<(Format, Vec<PathBuf>), String> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn the_format_is_chosen_with_an_option() {
        let one = vec![PathBuf::from("a.png")];
        assert_eq!(parsed(&["a.png"]), Ok((Format::Text, one.clone())));
        assert_eq!(
            parsed(&["-f", "json", "a.png"]),
            Ok((Format::Json, one.clone()))
        );
        assert_eq!(
            parsed(&["a.png", "--format", "csv"]),
            Ok((Format::Csv, one.clone()))
        );
        assert_eq!(parsed(&["--format=text", "a.png"]), Ok((Format::Text, one)));
        assert!(parsed(&["-f", "xml", "a.png"]).is_err());
        assert!(parsed(&["-f"]).is_err());
        assert!(parsed(&["-x", "a.png"]).is_err());
    }
}
