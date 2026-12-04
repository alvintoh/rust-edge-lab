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
    // Expected values are hand-computed (worked out on paper), so the code is checked against
    // something other than itself.

    // 1. parse_address: hex text to a register number.
    assert_eq!(parse_address(2, "0x3100"), Ok(12544));
    println!(
        "parse_address(\"0x3100\") = {:?}",
        parse_address(2, "0x3100")
    );
    assert_eq!(
        parse_address(7, "0xZZ00"),
        Err(ParseError::BadAddress {
            line_nr: 7,
            text: String::from("0xZZ00"),
        })
    );
    println!(
        "parse_address(\"0xZZ00\") = {:?}",
        parse_address(7, "0xZZ00")
    );

    // 2. parse_map: 3 good rows and 3 errors from FIXTURE.
    let (defs, errors) = parse_map(FIXTURE);
    assert_eq!(defs.len(), 3);
    assert_eq!(defs[0].address, 12544); // line 2, 0x3100
    assert_eq!(defs[1].address, 12545); // line 3, 0x3101
    assert_eq!(defs[2].address, 12570); // line 5, 0x311A
    for def in &defs {
        println!(
            "good row: {} at {:#x} ({})",
            def.name, def.address, def.address
        );
    }
    assert_eq!(
        errors,
        vec![
            ParseError::WrongFieldCount {
                line_nr: 6,
                found: 3
            },
            ParseError::BadAddress {
                line_nr: 7,
                text: String::from("0xZZ00"),
            },
            ParseError::ZeroDivisor { line_nr: 8 },
        ]
    );
    for error in &errors {
        println!("error: {error}");
    }

    // 3. find: lend back the row with that name, or None.
    let pv_voltage = find(&defs, "pv_voltage");
    assert_eq!(pv_voltage, Some(&defs[0]));
    println!("find(\"pv_voltage\") = {pv_voltage:?}");
    assert_eq!(find(&defs, "nope"), None);
    println!("find(\"nope\") = {:?}", find(&defs, "nope"));

    // 4. decode: raw / divisor. 1263 / 100 = 12.63 V.
    if let Some(def) = pv_voltage {
        assert_eq!(def.decode(1263), 12.63);
        println!("pv_voltage raw 1263 = {} {}", def.decode(1263), def.unit);
    }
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
                write!(f, "line {line_nr} expected 4 fields, found {found}")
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
    let bad = || ParseError::BadAddress {
        line_nr,
        text: text.to_string(),
    };

    let Some(digits) = text.strip_prefix("0x") else {
        return Err(bad());
    };

    match u16::from_str_radix(digits, 16) {
        Ok(addr) => Ok(addr),
        Err(_) => Err(bad()),
    }
}

/// Turns one CSV row into a `RegisterDef`, or the first reason it is bad.
fn parse_line(line_nr: usize, text: &str) -> Result<RegisterDef, ParseError> {
    match text.split(',').collect::<Vec<_>>().as_slice() {
        [raw_address, raw_name, raw_divisor, raw_unit] => {
            let address = parse_address(line_nr, raw_address.trim())?;
            let name = raw_name.trim().to_string();
            let divisor = match raw_divisor.trim().parse::<u16>() {
                Ok(0) => return Err(ParseError::ZeroDivisor { line_nr }),
                Ok(value) => value,
                Err(_) => {
                    return Err(ParseError::BadDivisor {
                        line_nr,
                        text: raw_divisor.trim().to_string(),
                    });
                }
            };
            let unit = raw_unit.trim().to_string();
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
    let mut defs = Vec::new();
    let mut errors = Vec::new();

    for (i, row) in text.lines().enumerate() {
        let line_nr = i + 1;
        if row.trim().is_empty() || row.trim_start().starts_with('#') {
            continue;
        }
        match parse_line(line_nr, row) {
            Ok(def) => defs.push(def),
            Err(err) => errors.push(err),
        }
    }

    (defs, errors)
}

/// Looks a register up by name.
fn find<'a>(defs: &'a [RegisterDef], name: &str) -> Option<&'a RegisterDef> {
    defs.iter().find(|def| def.name == name.trim())
}

impl RegisterDef {
    /// Scales a raw register value into real units: raw / divisor, as in m2-registers.
    fn decode(&self, raw: u16) -> f64 {
        f64::from(raw) / f64::from(self.divisor)
    }
}
