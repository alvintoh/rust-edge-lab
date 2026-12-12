use m5_summary::{summarize, summarize_windows};

fn main() {
    let readings = [12.0, 12.4, 12.8, 13.6, 12.5];
    println!("whole: {:?}", summarize(&readings));
    for window in summarize_windows(&readings, 2) {
        println!("window: {window:?}");
    }
}
