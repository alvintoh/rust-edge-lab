# Rust course — from zero to an edge telemetry gateway

- **Learner:** new to Rust; experienced software engineer (TypeScript, Go-familiar,
  event-driven integrations).
- **Goal:** by **2027-03-31**, write a Rust program that reads a solar charge controller
  over Modbus and reports what it sees, then move on to embedded Rust on an ESP32.
- **Pace:** about 5–7 hours a week from 2026-11-17; the holiday weeks are buffer.
- **Toolchain:** Rust 1.100.0 (rustup, with the `rust-analyzer` component) in WSL and on
  Windows, and on the Mac in Ghostty; Zed in WSL mode on Windows, native on the Mac.
- **Hardware:** none needed before Module 9 (Jan–Feb purchase).

## How this course works

1. **You write every line.** The tutor gives the shape (signatures, a flow diagram,
   leading questions) and reviews what you wrote; the bodies are yours.
2. **Each module runs one loop:** learn (the Book section is named when its Rustlings group
   starts), drill (Rustlings), RETRIEVE (a closed-book quiz of about 5 questions, no
   cheatsheet), BUILD (one exercise crate in this workspace, from a blank file), REVIEW.
3. **Every exercise has an oracle**: a hand-computed fixture, a simulator with known
   values, or an existing program to diff against. The borrow checker accepting your code
   proves it is memory-safe, not that it is right.
4. **Small on purpose:** each crate stays under about 500 lines.
5. **One module is reviewed before the next starts**, and each ends in a commit.
   **Build before drilling ahead:** a module's build (the crate and its oracle) comes before
   the next module's Rustlings group, and a group finished early waits for its module's turn.
   *(Owner's instruction 2026-11-17: drilling ran ahead of building, so the build is the
   checkpoint that sets the pace.)*
6. **Study by testing and spacing, not rereading.** Each session opens with 3 questions from
   EARLIER modules, taken from the cheatsheet headings; each build opens with the 5-question
   quiz. *(Established: Dunlosky et al. 2013 rated practice testing and distributed practice
   highest utility and rereading low; the question counts are a judgment call.)*
   **The tutor asks each quiz question ONE at a time** (the code in the message text, the
   answer by letter in chat) and **grades each answer with real compiler output before asking
   the next**, then gives a running score. *(Owner's instructions 2026-11-17 and 2026-11-19:
   one question per prompt is easier to answer, and checking after every question is easier to
   learn from than a grade at the end; a judgment call.)* **The tutor shuffles the options so
   the correct letter cannot be guessed from a pattern, and checks the letters afterwards: a
   run of the same correct letter is a defect in the quiz, not a skill.** *(Owner's catch
   2026-11-19: the first four retake answers were all B; a judgment call.)*
   **Explain and done-when questions are multiple choice too**, answered by letter in the
   picker, with wrong options built from real mistakes. *(Owner's instruction 2026-12-05:
   easier to answer than an open prompt; a judgment call. Short-answer tests aid retention a
   little more when feedback follows (Kang, McDermott & Roediger 2007), while plausible wrong
   options keep most of the benefit (Little, Bjork et al. 2012).)* **Weak spots are
   re-asked first.** ~~An idea answered wrongly in a quiz goes into
   the "Weak spots" table and is asked at the start of every session until it is answered
   correctly in two different sessions.~~ *Updated (2026-12-09):* a miss gets the principle
   explained (with real output and a cheat-sheet entry) and ONE twin question, then the quiz
   moves on. A weak spot missed in an earlier session is asked once at the next session's
   start; a right answer closes it, a miss gets one twin and closes it either way. Favour
   principles over repeated near-identical questions. *(Owner's instruction 2026-12-09: "1
   more time after i miss it its fine"; trades some spacing benefit for less repetition, a
   judgment call.)*
7. **Oracle first:** write the `assert_eq!` before the function body. *(Judgment call.)*
   **The tutor scaffolds each build file:** the signatures, structs and `impl` blocks with
   `todo!()` bodies, a comment on each item carrying its decision and leading question, and
   the hand-computed cases listed as comments in `main`. The `assert_eq!` checks and every
   body stay yours. *(Owner's instruction 2026-11-19: the shape is easier to follow in the
   file than in chat; a judgment call.)*
   **Before you write each item, the tutor explains it in full, in this order:** what the
   real-world thing is (a register, a scale), why the item exists, a run example with its
   real output pasted, what the item does read straight off that output, what is already in
   your file and what it does, then numbered steps that name the file and line. No item is
   handed over as a signature alone. *(Owner's instruction 2026-11-19, after
   `combine_registers` was confusing as a signature plus a formula and clear once explained
   this way; a judgment call.)*
8. **Hint ladder:** question, hint, shape, reveal. The Record table notes the highest rung
   used per module; a build finished at "shape" or below is a pass, and one that needed
   "reveal" is repeated smaller. *(Judgment call.)*

## General

**Mode:** tutor

### Modules

| # | Weeks | Read + drill | Build (crate) | Oracle |
|---|---|---|---|---|
| 1 | 1–2 | Book ch. 1–3; Rustlings intro, variables, functions, if, primitive_types | `m1-units`: unit conversions | known values, checked with `assert_eq!` |
| 2 | 3–4 | ch. 4–5; Rustlings move_semantics, structs | `m2-registers`: 32-bit values from two registers; a scaled `Reading` | hand-computed cases |
| 3 | 5–6 | ch. 6–8; Rustlings enums, strings, modules, hashmaps, quiz2, options (vecs done early) | `m3-signals`: Modbus function codes as an enum; a deadband filter; latest value per register | fixtures |
| 4 | 7–8 | ch. 9–10; Rustlings error_handling, generics, traits, quiz3, lifetimes | `m4-regmap`: parse a register map from CSV | a known map, including bad rows |
| 5 | 9–10 | ch. 11, 13; Rustlings tests, iterators | `m5-summary`: min/max/avg/last/count over a window | hand-computed |
| 6 | 11–12 | ch. 12 (the CLI project); Rustlings conversions, macros, clippy; MQTT basics (topics and wildcards, QoS 0 and 1, retained messages, last will) | `m6-publish`: take a broker address and device id on the command line, turn `m5-summary`'s window stats into MQTT messages (one topic per register, a JSON payload with value, unit and time) and publish them to a local Mosquitto | `mosquitto_sub -v` on the same topics prints exactly the hand-computed messages |
| 7 | 13–14 | ch. 15–16; Rustlings smart_pointers, threads; the Tokio tutorial | `m7-poller`: fake sensor every second → channel → deadband → summary | a deterministic fake sensor |
| 8 | 15–16 | `tokio-modbus` docs | `m8-modbus-tcp`: read and decode registers from a Modbus TCP simulator | the simulator's configured values |
| 9 | 17+ | The Embedded Rust Book (QEMU chapter first) | switch Module 8 to RTU over RS-485 on a real controller | the controller's own display |
| 10 | after 9 | read a vendor's C example (an INA226 driver or a Modbus RTU reference); learn to READ C, never write it | `m10-c-port`: port it to Rust | the C program's output on the same inputs |
| 11 | after 10 | read a C++ driver library (an Arduino/ESP32 sensor or Modbus library); learn to READ C++, never write it, by mapping each feature to Rust: class → struct + impl, template → generics, destructor → `Drop`, `const T&` → `&T`, smart pointers → `Box`/`Rc`, exceptions → `Result` | `m11-cpp-port`: port its core to Rust | the C++ library's output on the same inputs |

### Module 1 — `m1-units`

**Drill:** Rustlings `intro`, `variables`, `functions`, `if`, `quiz1`, `primitive_types`.
The tutor names the matching Book section as each group starts, and you read it then:
`variables` → 3.1, `functions` → 3.3, `if` → 3.5, `primitive_types` → 3.2. There is no
separate reading step. Book ch. 1 and ch. 2 stay optional, and `cargo new guessing_game`
is still there if you want it.

**Build:** a binary crate whose `main` checks each function against known values with
`assert_eq!` and prints a line per check.

**Set up (done 2026-11-14):** the `m1-units` crate exists and prints `Hello, world!`;
Rustlings 6.5.0 is in `rustlings/` (run `rustlings` from inside it). Replace the
`Hello, world!` in `m1-units/src/main.rs` with the functions below. Run from the repo
root with `cargo run -p m1-units`. For the Book's ch. 2 guessing game, `cargo new
guessing_game` at the repo root adds it to the workspace.

**Already answered while setting up:** `cargo new` adds the crate to the workspace's
`members` itself; `cargo run` compiles to `target/debug/m1-units` and then runs it, and
`target/` is gitignored; `println!` ends the line, `print!` does not.

Functions to create (bodies are yours):

    fn celsius_to_fahrenheit(c: f64) -> f64        // battery temperature in °F
    fn wh_to_kwh(wh: f64) -> f64                   // energy unit conversion
    fn power_w(volts: f64, amps: f64) -> f64       // P = V × I
    fn charge_state(percent: u8) -> &'static str   // "low" / "ok" / "full" bands

**Decisions left to you:**
1. Where the band edges of `charge_state` sit, and whether 100 is "full" or a separate case.
2. Whether to compare `f64` results exactly or within a tolerance, and why.
3. What `charge_state(150)` should do, given a `u8` allows it.

**Done when:** `cargo run -p m1-units` prints every check passing, and you can explain
why `f64` equality is risky.

### Module 2 — `m2-registers`

**Quiz first:** a closed-book check of about 5 questions (ownership, borrowing, struct kinds,
`&self`), one at a time, plus 3 spaced questions from Module 1. **Read:** Book 4.1, 4.2, 5.1
and 5.3, named when they matter; the matching Rustlings are done.

**Build:** `cargo new m2-registers` at the repo root; `main` checks each function against
hand-computed values with `assert_eq!` and prints a line per check.

**Set up (done 2026-11-18):** the empty `m2-registers` crate exists and prints
`Hello, world!`; `cargo new` added it to the workspace's `members` itself. Run it from the
repo root with `cargo run -p m2-registers`. Scaffolded 2026-11-19: `src/main.rs` holds every
signature below with a `todo!()` body and the cases as comments in `main`.

Functions to create (bodies are yours):

    fn combine_registers(high: u16, low: u16) -> u32   // two 16-bit registers, one 32-bit value
    fn as_signed(raw: u16) -> i16                      // the same 16 bits read as signed
    struct Reading { raw: u16, divisor: u16 }          // a whole number plus a scale
    impl Reading {
        fn new(raw: u16, divisor: u16) -> Self
        fn value(&self) -> f64                         // raw / divisor
    }

Pick hand-computed cases such as: registers that make 65536, the largest `u32`, `65535` read
as signed, and `1263` with divisor `100`.

**Decisions left to you:**
1. Which register is the high half. Modbus fixes byte order inside a register but not the
   order of two registers carrying a 32-bit value, which varies by device (secondary sources;
   confirm with the device manual). How does the name or a comment say which order you use?
2. What `Reading::new` does for a divisor of 0 (`Package::new` panicked; errors come in Module 4).
3. How you compare `value()`, and you write the tolerance check yourself (the repeat-smaller
   task from Module 1).
4. Whether `raw` is `u16` or `i16` when a value can be negative.

**Done when:** `cargo run -p m2-registers` prints every check passing, one tolerance check is
yours, and you can explain why `65535` can mean `-1` and why `value` takes `&self`.

### Module 3 — `m3-signals`

**Drill, in this order** (Rustlings, run from `rustlings/`); the tutor names the Book section
as each group starts:

| # | Group | Book |
|---|---|---|
| 1 | `enums1-3` | 6.1, 6.2 |
| 2 | `strings1-4` | 8.2 |
| 3 | `modules1-3` | 7.1–7.4 |
| 4 | `hashmaps1-3` | 8.3 |
| 5 | `quiz2` | (mixes the groups above) |
| 6 | `options1-3` | 6.1 (`Option`), 6.3 |

**Quiz first** (about 5, one at a time, after the drill): an enum with data and a `match`
that must cover every variant; `String` vs `&str` and why a `String` cannot be indexed;
`pub` and module privacy; `HashMap` `insert`/`get` and why `get` returns an `Option`;
handling an `Option` with `match` or `if let`. Plus 3 spaced from Modules 1–2, after the open
weak spots.

**Build:** `cargo new m3-signals` at the repo root; the tutor scaffolds and explains each item.

Functions to create (bodies are yours):

    enum FunctionCode { ReadHoldingRegisters, ReadInputRegisters, WriteSingleRegister }
    impl FunctionCode {
        fn from_byte(byte: u8) -> Option<FunctionCode>  // 0x03, 0x04, 0x06; anything else None
        fn to_byte(&self) -> u8
        fn is_write(&self) -> bool
    }
    struct Deadband { threshold: f64, last_sent: Option<f64> }
    impl Deadband {
        fn new(threshold: f64) -> Self
        fn should_send(&mut self, value: f64) -> bool   // the first value, then a big enough change
    }
    fn latest_by_register(readings: &[(u16, f64)]) -> HashMap<u16, f64>

Hand-computed cases: `from_byte(0x03)` is `Some(ReadHoldingRegisters)`, `from_byte(0x2B)` is
`None`, `to_byte` round-trips every variant; a deadband of 0.5 over
`12.0, 12.2, 12.6, 12.5, 13.2` sends `12.0, 12.6, 13.2`; `latest_by_register` over
`(100, 12.0), (101, 3.0), (100, 12.5)` gives `{100: 12.5, 101: 3.0}`. The function codes
come from the Modbus application protocol specification (0x03 read holding registers, 0x04
read input registers, 0x06 write single register; an error reply adds 0x80).

**Decisions left to you:**
1. What `from_byte` returns for an unknown byte, and for an error reply such as `0x83`.
2. Whether a change of exactly the threshold is sent (`>` or `>=`), with a check on each side
   of that edge (`12.0` then `12.5` is a difference of exactly 0.5).
3. Why `should_send` takes `&mut self` while `to_byte` takes `&self` (weak spot 7).
4. What `latest_by_register` keeps when one register appears twice.

**Done when:** `cargo run -p m3-signals` prints every check passing, the threshold edge has a
check on both sides, and you can explain why `from_byte` returns an `Option` and why
`should_send` needs `&mut self`.

### Module 4 — `m4-regmap`

**Drill, in this order** (Rustlings, run from `rustlings/`); the tutor names the Book section
as each group starts:

| # | Group | Book |
|---|---|---|
| 1 | `errors1-6` | 9.1–9.3 |
| 2 | `generics1-2` | 10.1 |
| 3 | `traits1-5` | 10.2 |
| 4 | `quiz3` | (mixes the groups above) |
| 5 | `lifetimes1-3` | 10.3 |

**Quiz first** (about 5, one at a time, after the drill): `Result` vs `Option`, and when each
fits; what `?` does on an `Err` (an early return); `unwrap` vs `?` vs `match`; a trait and
`impl Display for` a type; why a function returning a reference into its input needs `'a`.
Plus 3 spaced from Modules 1–3, after the open weak spots.

**Build:** `cargo new m4-regmap` at the repo root; the tutor scaffolds and explains each item.
A register map is the device manual's table as text: one row per register, saying where it
is, what it means and how to scale it. No CSV crate: `split(',')` and `trim` are enough here.

Functions to create (bodies are yours):

    struct RegisterDef { address: u16, name: String, divisor: u16, unit: String }
    enum ParseError {
        WrongFieldCount { line_nr: usize, found: usize },
        BadAddress { line_nr: usize, text: String },
        BadDivisor { line_nr: usize, text: String },
        ZeroDivisor { line_nr: usize },
    }
    impl fmt::Display for ParseError                 // one readable line per error
    fn parse_address(line_nr: usize, text: &str) -> Result<u16, ParseError>   // "0x3100" -> 12544
    fn parse_line(line_nr: usize, text: &str) -> Result<RegisterDef, ParseError>  // uses `?`
    fn parse_map(text: &str) -> (Vec<RegisterDef>, Vec<ParseError>)
    fn find<'a>(defs: &'a [RegisterDef], name: &str) -> Option<&'a RegisterDef>
    impl RegisterDef { fn decode(&self, raw: u16) -> f64 }    // raw / divisor, as in Module 2

Hand-computed case, the fixture (line numbers count from 1, comment and blank lines included):

    # address,name,divisor,unit
    0x3100,pv_voltage,100,V
    0x3101,pv_current,100,A

    0x311A,battery_soc,1,%
    0x3104,battery_voltage,100
    0xZZ00,bad_address,100,V
    0x3110,battery_temp,0,C

gives 3 good rows (`0x3100` = 12544, `0x3101`, `0x311A` = 12570) and 3 errors: line 6
`WrongFieldCount { found: 3 }`, line 7 `BadAddress "0xZZ00"`, line 8 `ZeroDivisor`.
`find(&defs, "pv_voltage")` is `Some`, `find(&defs, "nope")` is `None`, and `pv_voltage`
decodes raw `1263` as `12.63`. The addresses follow an EPEver Tracer layout but are only
a fixture here; confirm each against the manual before Module 9 relies on them.

**Decisions left to you:**
1. A bad row: stop the whole parse, or keep the good rows and collect every error? Which does
   a gateway starting on a site want, and which does a config check in CI want?
2. Addresses in hex only (`0x3100`), or decimal too (`12544`)? Manuals use both.
3. A divisor of 0 is now an error at parse time (closing Module 2's decision 2): why is that
   better than a panic in `decode`?
4. Which lines are skipped (blank, `#` comments), and is whitespace around fields trimmed?
5. Why `find` returns `Option<&'a RegisterDef>` and not `Result`, and what `'a` promises.

**Done when:** `cargo run -p m4-regmap` prints every check passing, the fixture's three bad
rows each produce their own error with the right line number, and you can explain what `?`
does and why `find` needs `'a`.

### Module 5 — `m5-summary`

**Drill, in this order** (Rustlings, run from `rustlings/`); the tutor names the Book section
as each group starts:

| # | Group | Book |
|---|---|---|
| 1 | `tests1-3` | 11.1 |
| 2 | `iterators1-5` | 13.1–13.2 |

**Quiz first** (about 5, one at a time, after the drill, multiple choice): what
`#[cfg(test)]` and `#[test]` do; `assert_eq!` vs `assert!`; `iter()` vs `into_iter()` (borrow
vs take); a closure `|x| ...` and what it captures; why `.map(...)` alone does nothing until
`collect` or `sum` (iterators are lazy). Plus 3 spaced from Modules 1–4, after the open weak
spots.

**Build:** `cargo new m5-summary` at the repo root; the tutor scaffolds and explains each item.
A summary turns many readings into a few numbers a dashboard shows: a gateway samples a
register every second and reports min, max, average and last value per minute. This module's
checks are real tests, not `assert_eq!` in `main`: `cargo test -p m5-summary`.

Functions to create (bodies are yours):

    #[derive(Debug, PartialEq)]
    struct Summary { count: usize, min: f64, max: f64, avg: f64, last: f64 }
    fn summarize(values: &[f64]) -> Option<Summary>             // None for an empty slice
    fn summarize_windows(values: &[f64], size: usize) -> Vec<Summary>   // one per window, via `chunks`
    #[cfg(test)] mod tests { ... }                               // one #[test] per check below

Hand-computed case, the fixture (battery voltage, one reading per second):

    [12.0, 12.4, 12.8, 13.6, 12.5]

- whole slice: count 5, min 12.0, max 13.6, last 12.5, avg 12.66. The sum prints as
  `63.300000000000004`, so compare `avg` within a tolerance (`(a - b).abs() < 1e-9`), not with
  `==`.
- windows of 2: `[12.0, 12.4]` min 12.0 max 12.4 avg 12.2 last 12.4; `[12.8, 13.6]` min 12.8
  max 13.6 avg 13.2 last 13.6; `[12.5]` all 12.5.
- `summarize(&[])` is `None`.

`values.iter().max()` does not compile on `f64` (`E0277: the trait bound f64: Ord is not
satisfied`); that error is part of the lesson.

**Decisions left to you:**
1. An empty window: `None`, or a `Summary` of zeros? What would a dashboard show for each?
2. The last window is short (`[12.5]`): keep it, or drop it as incomplete?
3. `f64` has no `Ord`, so `max` needs a `fold` with `f64::max`. What should a `NaN` reading
   do to the result?
4. `count` is `usize`, and there is no `f64::from(usize)`. Why is `count as f64` acceptable
   here when Module 4 preferred `f64::from`?
5. Each test must be able to fail: break one line of `summarize` and name which test goes red.

**Done when:** `cargo test -p m5-summary` passes every test, breaking `summarize` on purpose
turns at least one test red, clippy is clean, and you can answer (multiple choice) why `max`
needs a `fold` on `f64` and what `iter()` vs `into_iter()` changes.

### Module 6 — `m6-publish`

**Drill, in this order** (Rustlings, run from `rustlings/`); the tutor names the Book section
as each group starts:

| # | Group | Book |
|---|---|---|
| 1 | `macros1-4` | 20.5 |
| 2 | `clippy1-3` | Appendix D |
| 3 | `using_as`, `from_into`, `from_str`, `try_from_into` | 10.2 (traits), std `From`/`FromStr` docs |
| 4 | Book ch. 12 read-through (the `minigrep` CLI), no Rustlings | 12.1–12.6 |

**Quiz first** (about 5, one at a time, after the drill, multiple choice): `From` vs `TryFrom`
(which can fail); what `.parse::<u16>()` returns and why it needs a type; `as` vs `.into()`;
reading `std::env::args()` (index 0 is the program name); why ch. 12 moves logic from
`main.rs` into `lib.rs`. Plus 3 spaced from Modules 1–5, after weak spot 11 (`#[cfg(test)]`).

**MQTT basics** (tutor explains before the build, with a live `mosquitto_sub`): a broker
routes messages by TOPIC (`edge/gw1/battery_v`); `+` matches one level and `#` the rest; QoS 0
(at most once) vs 1 (at least once, may repeat); a retained message is the last value a new
subscriber gets at once; a last will is what the broker publishes if the device drops.

**Build:** `cargo new m6-publish` at the repo root. A gateway publishes each register's window
summary to a broker, where a dashboard subscribes. Run:
`cargo run -p m6-publish -- localhost:1883 gw1`. Needs a local Mosquitto (`brew install
mosquitto` on the Mac, `apt install mosquitto mosquitto-clients` in WSL) and the `rumqttc`
crate (0.25 as of 2026-12-09); the tutor checks its sync `Client` API against docs.rs when
that item starts.

Functions to create (bodies are yours):

    struct Config { host: String, port: u16, device: String }
    impl Config {
        fn build(args: impl Iterator<Item = String>) -> Result<Config, String>  // Book 12.3 shape
    }
    fn topic(device: &str, register: &str) -> String                // "edge/gw1/battery_v"
    fn payload(s: &Summary, unit: &str, time: u64) -> String        // the JSON below, by format!
    fn publish(config: &Config, messages: &[(String, String)])       // the only part that talks to the network
    #[cfg(test)] mod tests { ... }                                  // build, topic, payload; not publish

Hand-computed case: device `gw1`, register `battery_v`, unit `V`, time `1765238400`, the
Module 5 fixture `[12.0, 12.4, 12.8, 13.6, 12.5]` as one window:

    topic:   edge/gw1/battery_v
    payload: {"count":5,"min":12,"max":13.6,"avg":12.66,"last":12.5,"unit":"V","time":1765238400}

`{}` prints `12.0_f64` as `12`; that is valid JSON, and part of the lesson. `Config::build`
cases: `["prog", "localhost:1883", "gw1"]` is `Ok` with port 1883; a missing device is `Err`;
`"localhost:99999"` is `Err` (does not fit a `u16`).

**Decisions left to you:**
1. Reuse `Summary` from `m5-summary`: give `m5-summary` a `lib.rs` (ch. 12's own move, and
   `Summary`'s fields become `pub`), or copy the struct into `m6-publish`?
2. JSON by hand with `format!`, or the `serde_json` crate? What breaks first by hand (a unit
   containing `"`)?
3. QoS 0 or 1 for a reading sent every minute? Retained or not?
4. `time` passed in as a parameter (testable) or read from the clock inside `payload`?
5. Each test must be able to fail: break one line of `payload` and name which test goes red.

**Done when:** `cargo test -p m6-publish` passes every test, clippy is clean,
`mosquitto_sub -v -t 'edge/#'` prints exactly the hand-computed topic and payload while
`cargo run` publishes, and you can answer (multiple choice) why `publish` is kept out of the
tests and what a retained message changes for a new subscriber.

### Later modules

Each later module's drill, quiz topics, blueprint, decisions and done-when are written here
when the previous module is reviewed, so the plan follows what you actually learned.

### Order from here (2026-11-24)

1. ✅ Build and review `m1-units` (2026-11-18).
2. ✅ Build and review `m2-registers` (2026-11-19).
3. Module 3:
   1. ✅ The drill above, `enums1` through `options3` (2026-11-24).
   2. ✅ The closed-book quiz (2026-11-24, 3 of 5; both misses closed by twins).
   3. ✅ The `m3-signals` build (2026-11-26) and review (2026-11-27).
4. Module 4:
   1. ✅ Blueprint written (2026-11-27).
   2. ✅ The drill above, `errors1` through `lifetimes3` (2026-12-03).
   3. ✅ The closed-book quiz (2026-12-03, 4 of 5 plus 3 of 3 spaced; missed `Display` vs
      `Debug`, weak spot 10).
   4. ✅ The `m4-regmap` build (2026-12-04): every check passes, clippy clean. Hint ladder:
      `main`'s checks were revealed on request; `find` used `iter().find` ahead of Module 5.
      Review found three things, all fixed: fields not trimmed, a decimal-looking address read
      as hex (now hex only, via `strip_prefix`), two message shapes.
   5. ✅ Review close (2026-12-05): explain 1.5/2 on `?` and `find`'s `'a`; weak spot 10
      re-asked and kept open; Record row filled.
   6. ✅ Module 5 blueprint written (2026-12-07).
5. Module 5:
   1. ✅ The drill above, `tests1` through `iterators5` (2026-12-07): every body yours, with
      hints on `iterators3` (`%` not `/` for "divides evenly"; `collect` returns the real
      `Err`, so no hand-written error check; `into_iter` vs `iter` on an owned array);
      `iterators5` part 2 went from `flat_map` to `map` + `sum` reusing `count_iterator`.
      Cheat sheet gained `iter`/`into_iter`, the pipeline, consumers, `**`/`|&&x|`, and
      `map`/`flat_map`, `count`/`sum`.
   2. ✅ The closed-book quiz (2026-12-08): weak spot 10 closed first; 4 of 5 (missed
      `#[cfg(test)]`: thought `main` could call `tests::helper()` in a normal build, weak spot
      11; right on the twin) plus 3 of 3 spaced (`?`, `HashMap` insert replaces, `u32` / 2).
   3. ✅ The `m5-summary` build and review (2026-12-09): 3 tests, clippy and fmt clean;
      review 3 of 3 (`f64` lacks `Ord` because of NaN, `into_iter` moves, `chunks(0)`
      panics); size 0 kept as a documented panic (`# Panics`).
   4. ✅ Module 6 blueprint written (2026-12-09).
6. Module 6:
   1. ✅ The drill above, `macros1` through `try_from_into` (2026-12-09): every body yours;
      hints on `macros3` (`#[macro_use]`), `clippy3` (`resize` returns `()`), slices; `from_str`
      used `map_err(ParsePersonError::ParseInt)?` unprompted; `try_from_into` refactored so the
      array and slice versions call the tuple version. Book ch. 12 still to read. `as_ref_mut`
      moves to Module 7: it uses `Box` (`as_ref_mut.rs:58`), a smart pointer taught there.
      Smart pointers and threads come in Module 7 because `m7-poller` needs them.
   2. ✅ Book ch. 12 read (2026-12-09), then the closed-book quiz (2026-12-09): 0 of 3 first
      answers, 3 of 3 twins (weak spot 11 missed again, `try_from` missed as weak spot 12,
      `parse` missed as weak spot 13). Owner stopped the drill after Q3: Q4 (`as` vs
      `.into()`), Q5 (`env::args` index 0) and Q6 (`lib.rs`) were explained as principles
      instead, and rule 6 was changed (one twin per miss). The spaced Modules 1–5 questions
      were skipped. Cheat sheet gained: who sets `cfg(test)`, `TryFrom` vs `as` vs a literal,
      why `as u8` is `% 256`, debug-panic vs release-wrap on `+`.
   3. 👈 Install Mosquitto on each device (WSL done 2026-12-09: 2.0.22, localhost:1883, MQTT basics shown live; Mac done 2026-12-11: 2.1.4 via Homebrew, run by hand with `mosquitto -v`, local only); the `m6-publish` build and review.

### Review checklist

A module is reviewed when every oracle passes, you explain the module's decisions aloud, the
compiler's surprises are in `docs/notes/rust-cheatsheet.md`, and the work is one commit.

### Weak spots (re-ask first)

| # | Idea | Missed | Status |
|---|------|--------|--------|
| 1 | a live reader (`&`) blocks a writer (`push`, `&mut`), error `E0502`: check the line it is created and the line of its LAST use, and look for a write between | 2026-11-18, three times; then right on a twin where the write came after the last use and on a loop that hides the reader (`for x in &v { v.push(*x); }`); 2026-11-19 right (a slice read across `clear`) | closed 2026-11-19 |
| 2 | an integer literal never becomes a float: `3` into an `f64` needs `3.0`, but `n as f64` is a cast you write, so it is fine | 2026-11-18, three times; the twin over-applied the rule to `n as f64`; then right on a two-argument call (`area(3.0, 4)`) and stated the cast rule himself; 2026-11-19 right (a struct field `amps: 3`) | closed 2026-11-19 |
| 3 | lend with `&`, not `&mut`, when a function only reads | 2026-11-18, partial, then right; 2026-11-19 right | closed 2026-11-19 |
| 4 | a value passed or assigned without `&` is moved | 2026-11-18, wrong first, then right twice; 2026-11-19 right (`len` then a move) | closed 2026-11-19 |
| 5 | `&self` borrows, plain `self` uses the value up | 2026-11-18, wrong first, then right twice; 2026-11-19 right | closed 2026-11-19 |
| 6 | `i8` holds -128..=127 | 2026-11-17, right in the 2026-11-18 review; 2026-11-19 right | closed 2026-11-19 |
| 7 | plain `self` MOVES the value (the caller's variable is gone); it does not write. Writing is `&mut self` | 2026-11-19, Module 2 explain question: "transfers ownership from read to write"; then right on a twin (`reset(&mut self)`, `retire(self)`, then a read); later 2026-11-19 wrong again (chose `self` for a method that does `+=` and is called twice; answer `&mut self`); 2026-11-23 right (`Counter`: `finish(self)` on line 3, then a use on line 4); 2026-11-26 framing slipped during the m3 build ("`&self` because I don't want to change self"), then right on a twin (`Meter::close(self)` then `m.kwh` is `E0382`); 2026-11-27 wrong (chose the move line B over the use-after-move line C on `Battery`), then right on a twin (`Meter`: `show`, `bump`, then `finish` last prints `2 3`) | closed 2026-11-27 |
| 8 | a `match` must cover every case, and a missing arm is a COMPILE error (`E0004`), not a runtime panic; a guard (`if n > 100`) does not count towards coverage | 2026-11-24, Module 3 quiz Q2: chose "panics at runtime" for a `match` on `Option<u16>` with no arm for `Some(1..)`; then right on a twin (`enum Mode` with no arm for `Off`) | closed 2026-11-24 |
| 9 | `HashMap::get` (and `Vec::pop`) ALWAYS return an `Option`; `{:?}` shows `Some(...)` and `{}` does not compile (`E0277`) | 2026-11-24, Module 3 quiz Q4: chose `2 12.5` (the bare value); then right on a twin (`println!("{}", m.get("a"))` is `E0277`) | closed 2026-11-24 |
| 10 | `{}` needs `Display`, written by hand (`impl fmt::Display for T`; there is no `#[derive(Display)]`); `{:?}` needs `Debug`, from `#[derive(Debug)]`; having one does not give the other (`E0277: doesn't implement Debug`) | 2026-12-03, Module 4 quiz Q4: chose "compile error on `{e}`, Display must be derived" for an enum with `impl Display` and no `Debug`; then right on a twin (a `#[derive(Debug)]` struct printed with `{}` is `E0277`); 2026-12-05 said "it needs Debug" (right reason) but picked "error on `{a}`" for an `Alarm` with only `impl Display` printed with `{a}` then `{a:?}` (the error is on `{a:?}`), then right on a twin (`#[derive(Debug)]` added prints the text, then `LowSoc`); 2026-12-07 picked "can't have both a derived `Debug` and a hand-written `Display`" for a `Reading` with both (answer: `12.6 V`, then `Reading { volts: 12.6 }`), then right on a twin (`Alarm` with only `Display` printed `{a}`, `Limit` with only `Debug` printed `{l:?}`); 2026-12-08 right first time (a `#[derive(Debug)]` enum printed `{m:?} / {m}`: error on `{m}`, "there is no derive Display") | closed 2026-12-08 |
| 11 | `#[cfg(test)]` is conditional compilation: `mod tests` exists only under `cargo test`; in `cargo run`/`cargo build` it is not compiled at all, so `main` calling `tests::helper()` is `E0433` (not "skipped at run time"); no attribute = always compiled | 2026-12-08, Module 5 quiz Q5: picked "prints helper ran"; then right on a twin (`cargo run` prints `8`, no test runs); 2026-12-09 Module 6 quiz Q1: picked "prints 12.6" for a plain `#[cfg(test)] fn scale` called from `main` (answer: `E0425`, "configured out"); then right on a twin (`cargo test` passes); cheat sheet now says the command's `--test` flag decides | open: ask once next session |
| 12 | `TryFrom`/`try_from` is a RUN-TIME check returning `Result`: `u8::try_from(300u16)` compiles and gives `Err(TryFromIntError(PosOverflow))`; only a LITERAL (`let d: u8 = 300;`) is a compile error; `as` wraps silently (`44`) | 2026-12-09, Module 6 quiz Q2: picked "does not compile"; then right on a twin (`try_from(1000)` → `too big for u8`, `as` → `232`) | open: ask once next session |
| 13 | `.parse::<T>()` always returns `Result<T, E>`, never the bare value; the turbofish (or a typed `let`) says which `T`; out of range is `Err(... PosOverflow)`, not a wrap | 2026-12-09, Module 6 quiz Q3: picked `502 70000`; then right on a twin (`503 Err(ParseIntError { kind: InvalidDigit })`) | open: ask once next session |

Retake 2026-11-19: 6 of 6. The first four questions all had B as the correct letter (a quiz
defect, since fixed); each idea also has a correct answer on an unbiased question.

## Record

| # | Module | Reviewed | Hints | Notes |
|---|---|---|---|---|
| 1 | m1-units | ✅ 2026-11-18 | shape; one reveal (the celsius f64 comment) | quiz 4/5 (missed the `i8` range); 17 checks, every band edge proven by breaking it; Q3 first answered "round to a whole number", corrected to a tolerance; repeat smaller: write the tolerance check yourself in Module 2 |
| 2 | m2-registers | ✅ 2026-11-19 | shape; every body yours; two small reveals (a `65335` typo, the type `u32` passed as an argument) | quizzes 2026-11-18 3/8 and 2/5, retake 2026-11-19 6/6; 8 checks pass, tolerance check yours (`0.0001`); decisions: high register first (documented), divisor 0 panics, `raw: i16`, `divisor` back to `u16` after review; explain 1.5/2 (65535 → -1 right; `self` called a write, weak spot 7) |
| 3 | m3-signals | ✅ 2026-11-27 | drill: every body yours; build: every body yours, checks partly applied by the tutor on request; review: 4 hints, all applied by the tutor on request | review 2026-11-27: 1 medium hint (`HashMap` printed in a different order between runs; now a `BTreeMap`) and 3 low (stale scaffold comment, question-style doc comments, an empty `///`); explain 1.5/2 (`&mut self` right first time; `Option` vs an `Unknown` variant needed several rounds, closed with the "box" framing: the caller opens it, `E0599` on the type, and two cheatsheet entries); weak spot 7 closed (missed the Battery question, picking the move line over the use-after-move line, then right on the Meter twin); | drill `enums1` through `options3` done 2026-11-24 (`vecs1-2` earlier); quiz 3/5 (missed `match` exhaustiveness and `get` returning `Option`, both closed by twins; Q3 `as i16` of 40000 right, with a 65536 typo, corrected); cheatsheet has Option, `if let`/`while let`, match and module-path notes; scaffold committed 2026-11-25; item 1 done 2026-11-26: `from_byte` and `to_byte` bodies yours and right first time, the checks applied by the tutor on request (a reveal), each caught a mutation; item 2 done 2026-11-26: `is_write` yours, a `_ => false` arm corrected twice (it hides a future write code), final match exhaustive with a `|` read arm, the two checks applied by the tutor on request (a reveal; `assert!` per clippy `bool_assert_comparison`), each caught a mutation; item 3 done 2026-11-26: `Deadband::new` and `should_send` yours and right first time (decision 2: `>`, exactly the threshold not sent), the checks and the `>` comment applied by the tutor on request (reveals); the scaffold trace missed two mutations (no `.abs()`, sent value not stored), so two extra readings (13.0, then 12.5 down) were added and now catch all four; item 4 done 2026-11-26: `latest_by_register` body and checks yours and right first time (`insert`, so the last value wins; `entry().or_insert` caught by `latest[&100]`), one stray `hash::Hash` import removed with `cargo fix`; the review and the explain questions still to do; |
| 4 | m4-regmap | ✅ 2026-12-05 | drill: every body yours; build: bodies yours, `main`'s checks revealed on request, `find` AI-assisted (`iter().find`, ahead of Module 5); review: 3 findings, all fixed | quiz 2026-12-03 4/5 plus 3/3 spaced (missed `Display` vs `Debug`, weak spot 10, still open after the 2026-12-05 retry); review: fields not trimmed, a decimal-looking address read as hex (now hex only via `strip_prefix`), two message shapes; explain 1.5/2 (`?` on `"0xZZ00"` right but named the type, not the exact `Err(BadAddress { line_nr: 7, .. })`; `find`'s `'a` first answered "keeps `defs` alive", then right on the elision twin `label(def: &RegisterDef) -> &str`); explain questions are multiple choice from 2026-12-05 |
| 5 | m5-summary | ✅ 2026-12-09 | drill: every body yours, hints on `iterators3`; build: signatures and `todo!()` stubs scaffolded by the tutor, every body yours; hints: field shorthand needs a local (`count`), clippy `redundant_closure` (`filter_map(summarize)`), hand-written oracle values, `# Panics` doc order, a `FIXTRUE` typo | quiz 2026-12-08 4/5 plus 3/3 spaced (missed `#[cfg(test)]`, weak spot 11, open); review 3/3 first time (NaN breaks `Ord`, `into_iter` moves, `chunks(0)` panics); decisions: empty slice → `None` (test `empty_is_none`), short last window kept (documented), NaN skipped by `f64::max`, size 0 a documented panic; cheat sheet gained `.cloned()`/`.copied()`, `&`/`*` and return types, passing a function name, `f64` and `Ord` |
