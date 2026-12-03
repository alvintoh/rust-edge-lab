//! Module 4: m4-regmap. Parse a device's register map from CSV text, keep the good rows,
//! report every bad row with its line number, and look a register up by name.
//!
//! Run from the repo root: `cargo run -p m4-regmap`

use std::fmt;

/// The register map as it would come out of a device manual. Line numbers count from 1,
/// comment and blank lines included.
const FIXTURE: &str = "# address,name,divisor,unit
0x3100,pv_voltage,100,V
0x3101,pv_current,100,A

0x311A,battery_soc,1,%
0x3104,battery_voltage,100
0xZZ00,bad_address,100,V
0x3110,battery_temp,0,C";

fn main() {
    // Your checks go here: one `assert_eq!` plus one `println!` per case, as in m3-signals.
    //
    // Hand-computed cases (worked out on paper, so the code is checked against something other
    // than itself):
    //
    //   parse_address("0x3100")  is Ok(12544)
    //   parse_address("0xZZ00")  is Err(BadAddress { .. })
    //
    //   parse_map(FIXTURE) gives 3 good rows: 0x3100 (12544), 0x3101, 0x311A (12570)
    //   and 3 errors:   line 6 WrongFieldCount { found: 3 }
    //                   line 7 BadAddress "0xZZ00"
    //                   line 8 ZeroDivisor
    //
    //   find(&defs, "pv_voltage") is Some, find(&defs, "nope") is None
    //   pv_voltage decodes raw 1263 as 12.63
    println!("{FIXTURE}");
}

/// One row of the register map: where the register is, what it means, and how to scale it.
#[derive(Debug, PartialEq)]
struct RegisterDef {
    address: u16,
    name: String,
    divisor: u16,
    unit: String,
}

/// Why one row of the map was rejected. Each variant carries the line number, so the report
/// can point at the row to fix.
#[derive(Debug, PartialEq)]
enum ParseError {
    WrongFieldCount { line_nr: usize, found: usize },
    BadAddress { line_nr: usize, text: String },
    BadDivisor { line_nr: usize, text: String },
    ZeroDivisor { line_nr: usize },
}

impl fmt::Display for ParseError {
    /// One readable line per error, for a person fixing the map.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::WrongFieldCount { line_nr, found } => {
                write!(f, "line {line_nr}: expected 4 fields, found {found}")
            }
            ParseError::BadAddress { line_nr, text } => {
                write!(f, "line {line_nr} has bad address: {text}")
            }
            ParseError::BadDivisor { line_nr, text } => {
                write!(f, "line {line_nr} has bad divisor: {text}")
            }
            ParseError::ZeroDivisor { line_nr } => {
                write!(f, "line {line_nr} has zero divisor")
            }
        }
    }
}

/// Turns an address cell such as "0x3100" into the register number 12544.
fn parse_address(line_nr: usize, text: &str) -> Result<u16, ParseError> {
    match u16::from_str_radix(text.trim_start_matches("0x"), 16) {
        Ok(addr) => Ok(addr),
        Err(_) => Err(ParseError::BadAddress {
            line_nr,
            text: text.to_string(),
        }),
    }
}

/// Turns one CSV row into a `RegisterDef`, or the first reason it is bad.
fn parse_line(line_nr: usize, text: &str) -> Result<RegisterDef, ParseError> {
    match text.split(',').collect::<Vec<_>>().as_slice() {
        [raw_address, raw_name, raw_divisor, raw_unit] => {
            let address = parse_address(line_nr, raw_address)?;
            let name = raw_name.to_string();
            let divisor = match raw_divisor.parse::<u16>() {
                Ok(0) => return Err(ParseError::ZeroDivisor { line_nr }),
                Ok(value) => value,
                Err(_) => {
                    return Err(ParseError::BadDivisor {
                        line_nr,
                        text: raw_divisor.to_string(),
                    });
                }
            };
            let unit = raw_unit.to_string();
            Ok(RegisterDef {
                address,
                name,
                divisor,
                unit,
            })
        }
        other => Err(ParseError::WrongFieldCount {
            line_nr,
            found: other.len(),
        }),
    }
}

/// Parses the whole map: every good row, and every bad row's error.
fn parse_map(text: &str) -> (Vec<RegisterDef>, Vec<ParseError>) {
    todo!()
}

/// Looks a register up by name.
fn find<'a>(defs: &'a [RegisterDef], name: &str) -> Option<&'a RegisterDef> {
    todo!()
}

impl RegisterDef {
    /// Scales a raw register value into real units: raw / divisor, as in m2-registers.
    fn decode(&self, raw: u16) -> f64 {
        todo!()
    }
}
