//! Module 6: m6-publish. A gateway publishes each register's window summary to an MQTT
//! broker, where a dashboard subscribes.
//!
//! Run the checks from the repo root: `cargo test -p m6-publish`

use m5_summary::Summary;

/// Where to publish and who we are, read from the command line.
#[derive(Debug, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub device: String,
}

impl Config {
    /// Builds a `Config` from the program's arguments: `<host:port> <device>`.
    /// The first item is the program name (Book 12.3 shape).
    pub fn build(args: impl Iterator<Item = String>) -> Result<Config, String> {
        todo!()
    }
}

/// The topic one register's summary goes to, e.g. `edge/gw1/battery_v`.
pub fn topic(device: &str, register: &str) -> String {
    todo!()
}

/// One summary as a JSON object, built with `format!`.
pub fn payload(s: &Summary, unit: &str, time: u64) -> String {
    todo!()
}

/// Sends each `(topic, payload)` to the broker. The only part that talks to the network,
/// so the tests below leave it out.
pub fn publish(config: &Config, messages: &[(String, String)]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Oracle first: write each assert_eq! before the body it checks.
    // Cases (from the plan's hand-computed example):
    // - Config::build: ["prog", "localhost:1883", "gw1"] is Ok, port 1883;
    //   a missing device is Err; "localhost:99999" is Err (does not fit a u16)
    // - topic("gw1", "battery_v") is "edge/gw1/battery_v"
    // - payload of [12.0, 12.4, 12.8, 13.6, 12.5], unit "V", time 1765238400 is
    //   {"count":5,"min":12,"max":13.6,"avg":12.66,"last":12.5,"unit":"V","time":1765238400}
}
