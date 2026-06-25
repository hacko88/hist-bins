//! Argument parsing for the histogram CLI.

use std::path::PathBuf;

pub const DEFAULT_BINS: usize = 10;
pub const DEFAULT_WIDTH: usize = 40;

pub const USAGE: &str = "\
usage: hist <file> [--bins N] [--width N]

Reads whitespace-separated integers from <file> and prints a histogram.

options:
  --bins N    number of buckets (default 10)
  --width N   widest bar in characters (default 40)
  -h, --help  show this message";

/// Options collected from the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub input: PathBuf,
    pub bins: usize,
    pub width: usize,
}

/// Parse argv without the program name.
pub fn parse<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut input: Option<PathBuf> = None;
    let mut bins = DEFAULT_BINS;
    let mut width = DEFAULT_WIDTH;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--bins" => bins = take_number(&mut iter, "--bins")?,
            "--width" => width = take_number(&mut iter, "--width")?,
            flag if flag.starts_with('-') => return Err(format!("unknown flag: {flag}")),
            value => {
                if input.is_some() {
                    return Err(format!("unexpected extra argument: {value}"));
                }
                input = Some(PathBuf::from(value));
            }
        }
    }

    if bins == 0 {
        return Err("--bins must be at least 1".to_string());
    }
    if width == 0 {
        return Err("--width must be at least 1".to_string());
    }
    let input = input.ok_or_else(|| "missing input file".to_string())?;
    Ok(Options { input, bins, width })
}

fn take_number<I>(iter: &mut I, flag: &str) -> Result<usize, String>
where
    I: Iterator<Item = String>,
{
    let raw = iter.next().ok_or_else(|| format!("{flag} needs a value"))?;
    raw.parse::<usize>()
        .map_err(|_| format!("{flag} expects a positive integer, got {raw}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_apply() {
        let opts = parse(args(&["nums.txt"])).expect("valid");
        assert_eq!(opts.bins, DEFAULT_BINS);
        assert_eq!(opts.width, DEFAULT_WIDTH);
        assert_eq!(opts.input, PathBuf::from("nums.txt"));
    }

    #[test]
    fn flags_override_defaults() {
        let opts = parse(args(&["nums.txt", "--bins", "4", "--width", "12"])).expect("valid");
        assert_eq!(opts.bins, 4);
        assert_eq!(opts.width, 12);
    }

    #[test]
    fn rejects_zero_bins() {
        assert!(parse(args(&["nums.txt", "--bins", "0"])).is_err());
    }

    #[test]
    fn rejects_missing_file() {
        assert!(parse(args(&["--bins", "3"])).is_err());
    }

    #[test]
    fn rejects_unknown_flag() {
        assert!(parse(args(&["nums.txt", "--buckets", "3"])).is_err());
    }
}
