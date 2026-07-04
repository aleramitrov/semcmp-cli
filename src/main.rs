use semcmp::parse_version;
use std::cmp::Ordering;
use std::env;
use std::process::ExitCode;

const USAGE: &str = "usage: semcmp <version> <version>";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(first) = args.next() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if first == "-h" || first == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(second) = args.next() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let left = match parse_version(&first) {
        Ok(version) => version,
        Err(error) => {
            eprintln!("semcmp: invalid version {first:?}: {error}");
            return ExitCode::from(1);
        }
    };
    let right = match parse_version(&second) {
        Ok(version) => version,
        Err(error) => {
            eprintln!("semcmp: invalid version {second:?}: {error}");
            return ExitCode::from(1);
        }
    };
    let chosen = match left.cmp(&right) {
        Ordering::Greater | Ordering::Equal => &first,
        Ordering::Less => &second,
    };
    println!("{chosen}");
    ExitCode::SUCCESS
}
