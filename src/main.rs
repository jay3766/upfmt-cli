use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use upfmt::{format_duration, parse_seconds, read_uptime};

const USAGE: &str =
    "usage: upfmt [SECONDS]\n\nWith no argument the value is read from /proc/uptime.";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let first = match args.next() {
        Some(value) if value == "-h" || value == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some(value) => value,
        None => return match read_from_proc() {
            Ok(seconds) => {
                println!("{}", format_duration(seconds));
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("upfmt: could not read /proc/uptime: {err}");
                ExitCode::FAILURE
            }
        },
    };

    match parse_seconds(&first) {
        Ok(seconds) => {
            println!("{}", format_duration(seconds));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("upfmt: {err}");
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn read_from_proc() -> io::Result<u64> {
    let file = File::open("/proc/uptime")?;
    read_uptime(BufReader::new(file))
}
