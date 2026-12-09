//! Module 5: m5-summary. Turn many readings into the few numbers a dashboard shows: count,
//! min, max, average and last value, for the whole series or per window.
//!
//! Run the checks from the repo root: `cargo test -p m5-summary`

fn main() {
    let readings = [12.0, 12.4, 12.8, 13.6, 12.5];
    println!("whole: {:?}", summarize(&readings));
    for window in summarize_windows(&readings, 2) {
        println!("window: {window:?}");
    }
}

/// The numbers a dashboard shows for one window of readings.
#[derive(Debug, PartialEq)]
struct Summary {
    count: usize,
    min: f64,
    max: f64,
    avg: f64,
    last: f64,
}

/// Summarizes a slice of readings, or `None` when there are none.
fn summarize(values: &[f64]) -> Option<Summary> {
    if values.is_empty() {
        return None;
    }
    let count = values.len();
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = values.iter().sum();
    let avg = sum / count as f64;
    let last = *values.last().unwrap();
    Some(Summary {
        count,
        min,
        max,
        avg,
        last,
    })
}

/// Summarizes each run of `size` readings in order; the last window may be shorter.
///
/// # Panics
///
/// Panics if `size` is zero.
fn summarize_windows(values: &[f64], size: usize) -> Vec<Summary> {
    values.chunks(size).filter_map(summarize).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Battery voltage, one reading per second. Expected values are hand-computed.
    const FIXTURE: [f64; 5] = [12.0, 12.4, 12.8, 13.6, 12.5];

    #[test]
    fn whole_fixture() {
        // count 5, min 12.0, max 13.6, last 12.5, avg 12.66 (compare avg within 1e-9)
        let expected = Summary {
            count: 5,
            min: 12.0,
            max: 13.6,
            avg: (12.0 + 12.4 + 12.8 + 13.6 + 12.5) / 5.0,
            last: 12.5,
        };
        assert_eq!(summarize(&FIXTURE), Some(expected));
    }

    #[test]
    fn empty_is_none() {
        assert_eq!(summarize(&[]), None);
    }

    #[test]
    fn windows_of_two() {
        // [12.0, 12.4] [12.8, 13.6] [12.5]: three summaries, the last one short
        let expected = vec![
            Summary {
                count: 2,
                min: 12.0,
                max: 12.4,
                avg: (12.0 + 12.4) / 2.0,
                last: 12.4,
            },
            Summary {
                count: 2,
                min: 12.8,
                max: 13.6,
                avg: (12.8 + 13.6) / 2.0,
                last: 13.6,
            },
            Summary {
                count: 1,
                min: 12.5,
                max: 12.5,
                avg: 12.5,
                last: 12.5,
            },
        ];
        assert_eq!(summarize_windows(&FIXTURE, 2), expected);
    }
}
