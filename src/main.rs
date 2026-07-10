mod cli;
mod histogram;

use std::env;
use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{}", cli::USAGE);
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("hist: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let options = cli::parse(args.iter().cloned())?;
    let text = fs::read_to_string(&options.input)
        .map_err(|err| format!("cannot read {}: {err}", options.input.display()))?;
    let samples = histogram::parse_samples(&text)?;
    let hist = histogram::build(&samples, options.bins)?;
    Ok(histogram::render(&hist, options.width))
}
