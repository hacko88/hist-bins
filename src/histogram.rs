//! Bucketing and rendering for integer samples.

/// A single bucket covering `[low, high)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Bin {
    pub low: f64,
    pub high: f64,
    pub count: usize,
}

/// Bucketed samples plus the summary numbers printed in the header.
#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    pub bins: Vec<Bin>,
    pub min: i64,
    pub max: i64,
    pub total: usize,
}

/// Split `text` into integers, rejecting any token that is not an i64.
pub fn parse_samples(text: &str) -> Result<Vec<i64>, String> {
    let mut samples = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for token in line.split_whitespace() {
            let value = token
                .parse::<i64>()
                .map_err(|_| format!("line {}: not an integer: {}", index + 1, token))?;
            samples.push(value);
        }
    }
    if samples.is_empty() {
        return Err("input contains no integers".to_string());
    }
    Ok(samples)
}

/// Place every sample into one of `bin_count` equal-width buckets.
pub fn build(samples: &[i64], bin_count: usize) -> Result<Histogram, String> {
    if samples.is_empty() {
        return Err("no samples to plot".to_string());
    }
    if bin_count == 0 {
        return Err("bin count must be at least 1".to_string());
    }

    let min = *samples.iter().min().expect("non-empty");
    let max = *samples.iter().max().expect("non-empty");
    let span = (max - min) as f64;
    let step = if span == 0.0 { 1.0 } else { span / bin_count as f64 };

    let mut bins: Vec<Bin> = (0..bin_count)
        .map(|slot| Bin {
            low: min as f64 + step * slot as f64,
            high: min as f64 + step * (slot + 1) as f64,
            count: 0,
        })
        .collect();

    for &value in samples {
        let slot = if span == 0.0 {
            0
        } else {
            (((value - min) as f64) / step).floor() as usize
        };
        let slot = slot.min(bin_count - 1);
        bins[slot].count += 1;
    }

    Ok(Histogram {
        bins,
        min,
        max,
        total: samples.len(),
    })
}

/// Render the histogram with bars no wider than `width` characters.
pub fn render(hist: &Histogram, width: usize) -> String {
    let peak = hist.bins.iter().map(|bin| bin.count).max().unwrap_or(0);
    let mut out = format!(
        "samples: {}  min: {}  max: {}\n",
        hist.total, hist.min, hist.max
    );
    for bin in &hist.bins {
        let filled = if peak == 0 {
            0
        } else {
            (bin.count * width + peak - 1) / peak
        };
        let bar = "#".repeat(filled);
        out.push_str(&format!(
            "[{:>8.2}, {:>8.2}) {:>5} {}\n",
            bin.low, bin.high, bin.count, bar
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_whitespace_separated_numbers() {
        let samples = parse_samples("1 2\n3\t4\n").expect("valid");
        assert_eq!(samples, vec![1, 2, 3, 4]);
    }

    #[test]
    fn rejects_non_numeric_token() {
        let err = parse_samples("1 two 3").unwrap_err();
        assert!(err.contains("line 1"));
    }

    #[test]
    fn rejects_empty_input() {
        assert!(parse_samples("   \n").is_err());
    }

    #[test]
    fn every_sample_lands_in_one_bin() {
        let samples = [4, 8, 15, 16, 23, 42];
        let hist = build(&samples, 5).expect("built");
        let counted: usize = hist.bins.iter().map(|bin| bin.count).sum();
        assert_eq!(counted, samples.len());
        assert_eq!(hist.min, 4);
        assert_eq!(hist.max, 42);
    }

    #[test]
    fn last_bin_keeps_the_maximum() {
        let hist = build(&[0, 10], 4).expect("built");
        assert_eq!(hist.bins.last().expect("bins").count, 1);
    }

    #[test]
    fn identical_samples_fill_one_bin() {
        let hist = build(&[7, 7, 7], 3).expect("built");
        assert_eq!(hist.bins[0].count, 3);
    }

    #[test]
    fn render_keeps_bars_within_width() {
        let hist = build(&[1, 2, 3, 4], 2).expect("built");
        let text = render(&hist, 8);
        for line in text.lines().skip(1) {
            assert!(line.chars().filter(|c| *c == '#').count() <= 8);
        }
    }

    #[test]
    fn zero_bins_is_rejected() {
        assert!(build(&[1, 2], 0).is_err());
    }

    #[test]
    fn single_sample_uses_first_bin() {
        let hist = build(&[5], 4).expect("built");
        assert_eq!(hist.bins.len(), 4);
        assert_eq!(hist.bins[0].count, 1);
    }

    #[test]
    fn negative_values_are_bucketed() {
        let hist = build(&[-10, -5, 0, 5, 10], 5).expect("built");
        assert_eq!(hist.min, -10);
        assert_eq!(hist.max, 10);
        assert_eq!(hist.bins.first().expect("bins").count, 1);
        assert_eq!(hist.bins.last().expect("bins").count, 1);
    }
}
