# Rust cheatsheet

My own notes from the course, checked by running them on Rust 1.100.0.

## Integer types: range and sign

- `iN` is signed, `uN` is unsigned. `N` is the bit count: 2^N patterns. The letters: `i` is
  "integer", which is signed by default as in maths; `u` is "unsigned". There is no `s16`.
- Only the LEFTMOST bit's worth differs between `u16` and `i16` (+32768 vs -32768); every
  other bit is worth the same, and no bit flips. `65535` is all 1s: 32768 + 32767 = 65535 as
  `u16`, -32768 + 32767 = -1 as `i16`.
- `iN`: -2^(N-1) to 2^(N-1)-1. `uN`: 0 to 2^N-1.
- "Unsigned" means no sign, so no negatives. It does not mean either sign.
- Same bits, two readings: `11001000` is 200 as `u8`, -56 as `i8`.
- Two concepts, read off the name: the NUMBER decides storage, the LETTER decides reading.

  | Concept | `u16` | `i16` |
  |---------|-------|-------|
  | storage (bits, patterns) | 16 bits, 65,536 | 16 bits, 65,536 (same) |
  | reading (left bit worth) | +32768 | -32768 (differs) |
  | range (every reading) | 0..=65535 | -32768..=32767 |

- `uN` and `iN` read the SAME bits differently: only the left bit's worth changes (`u8` +128,
  `i8` -128; `u16` +32768, `i16` -32768).
- Range vs one value: `u8` labels the 256 patterns 0..=255 and `i8` labels the same 256
  patterns -128..=127. That is the range. Converting ONE value keeps its pattern.
- `x as i8` / `raw as i16` moves no bits. A value with the left bit 0 (`u8` 0..=127) stays
  the same; one with the left bit 1 (`u8` 128..=255) turns negative: 128 → -128, 200 → -56,
  255 → -1. Same for 16 bits: 32767 stays, 32768 → -32768, 65535 → -1.
- A number outside a type's range can never be stored in it: `let x: i8 = 129;` fails with
  `literal out of range for i8` (the `i8` maximum is 127). Use the next size up, `i16`. There
  is no `i9`: sizes double (8, 16, 32, 64, 128) because memory comes in whole bytes.
  Converting a `u8` 129 with `as i8` does compile, but gives -127 (same bits), not 129.
- By hand: `11111111` is 128+64+32+16+8+4+2+1 = 255 as `u8`, and -128+64+32+16+8+4+2+1 = -1
  as `i8`.
- In an `iN` the leftmost bit is worth -2^(N-1) (`i8`: -128) and the other bits keep their
  normal weights: `10000000` is -128, `11111111` is -1, `01111111` is 127. No minus sign is
  stored (two's complement), and a `u8` with the same bits reads them as 128, 255 and 127.
- The range is lopsided (`-128..=127`) because zero takes one of the non-negative slots.
  `127i8 + 1` overflows: a debug build panics, a release build wraps to `-128`
  (`01111111` + 1 = `10000000`).
- `i8` -128..127 | `i16` -32768..32767 | `u8` 0..255 | `u16` 0..65535.
- Ask the compiler: `i8::MIN`, `i8::MAX`.
- The default for `let x = 5` is `i32`, and for `1.5` it is `f64`. Which type for which job:
  see the table after this section.
- A literal like `8` has no fixed type: it becomes whichever integer type is expected (`u8`,
  `u32`, `i64`), and `300` into a `u8` is a compile error (`literal out of range`). It never
  turns into a float, in a struct field or a `let`: `12` into an `f64` field and
  `let ratio: f64 = 3;` both fail with `expected f64, found integer`; write `12.0` and `3.0`.
- How to check a value going into an `f64` by eye: ask what TYPE it has. A literal with no
  point, or any integer variable, is an integer type and does not fit an `f64`. Add the point
  (`7.0`) or convert in writing (`n as f64`, `f64::from(n)`).

## Which number type for which job

| Job | Type | Why |
|-----|------|-----|
| count, length, index | `usize` | `v.len()` is a `usize` and `v[i]` needs one (an `i32` index is `E0277`); it cannot go below 0, so `2usize - 5` is an overflow |
| a whole number with no other constraint | `i32` | the default |
| whole numbers beyond about 2 billion, or sums that grow | `i64` | an `i32` stops at 2,147,483,647 |
| a known small range (a percentage, a byte, a register) | the smallest `uN` that fits (`u8`, `u16`) | the range is in the type |
| a measurement (volts, temperature, physics) | `f64` | the default float; a tiny rounding error is harmless |
| money | whole cents as an integer, or an exact decimal type | an `f64` stores `0.1` as a close neighbour |
| signed AND unsigned values in one list | a signed type holding both ranges: `u8`+`i8` → `i16`, `u16`+`i16` → `i32` | `.into()` only converts when every value fits: `Vec<u16>` taking an `i16` is `E0277: u16: From<i16>` (`generics1`) |

- Unsure? `i32` (the Book's default, chosen in RFC 0212). Smallest-that-fits (`i16`) is a
  judgment call: worth it for big buffers, a microcontroller, or when the type documents a real
  range (a 16-bit register).
- Widen with `From`/`.into()`, not `as`: `as` can silently become lossy if a type changes later
  (Clippy `cast_lossless`, off by default; Effective Rust Item 5). Example, `m4-regmap`
  `decode`:

  ```rust
  f64::from(raw) / f64::from(self.divisor)   // preferred: compiles only if it can't lose data
  raw as f64 / self.divisor as f64           // same 12.63 today, but always compiles
  ```

  `f64::from` exists only where every value fits (`u16` → `f64` yes, `u64` → `f64` no), so if
  `raw` later became a `u64` the build stops and points at it; `as` would silently round. Use
  `as` only where you WANT a lossy or wrapping cast and say so in a comment.
- Narrow with `TryFrom`/`.try_into()`: a RUN-TIME check that returns a `Result`. The program
  compiles; a value that does not fit comes back as `Err` for you to handle, with no crash.
  The compiler only rejects a value it can SEE (a literal). Three ways to put 300 in a `u8`
  (range `0..=255`), real output:

  | Code | When it is checked | Result |
  |---|---|---|
  | `let d: u8 = 300;` | compile time (a literal) | `error: literal out of range for u8` |
  | `u8::try_from(300u16)` | run time | `Err(TryFromIntError(PosOverflow))` |
  | `300u16 as u8` | never | `44` (wraps: 300 − 256), silently |

  Why 256 and not 255: a `u8` has 256 DIFFERENT values (`0..=255`), so it counts like an
  odometer with 256 positions: 255, then back to 0. `as u8` keeps the remainder after
  dividing by 256 (`n % 256`), i.e. take 256 off as many times as needed. Real output:
  `256 → 0`, `257 → 1`, `300 → 44`, `512 → 0`, `1000 → 232` (1000 − 3×256).
  This `% 256` rule is for `as` ONLY. Arithmetic that overflows (`x + 1` with `x: u8 = 255`)
  PANICS in a debug build (`cargo run`: `attempt to add with overflow`) and wraps to `0` only in
  a release build (`cargo run --release`), real output. Want wrapping on purpose? Say so:
  `x.wrapping_add(1)`; want to catch it? `x.checked_add(1)` returns an `Option`.

  `From` is only written where the conversion CANNOT fail (`u8` → `u16`), so it returns the
  bare value; `TryFrom` is for one that CAN fail (`u16` → `u8`), so it returns `Result`. Handle
  it like any `Result`: `match u8::try_from(raw) { Ok(v) => ..., Err(_) => ... }`, or `?`.
- Hardware rule (edge work): smaller is NOT automatically better; the right width is what the
  hardware or the value really is. MATCH THE HARDWARE at the boundary (a register is
  `u16`/`i16`, a byte off RS-485 is `u8`, a 32-bit value across two registers is `u32`/`i32`),
  keep STORED data no wider than its range (a ring buffer of `u16` is half the RAM of
  `i32`), and WIDEN FOR MATH (`u32`/`i64`, or `f64` once scaled), because sums of `u16`s
  overflow fast (`combine_registers` widened to `u32`). Smaller saves memory, not speed: a
  32-bit chip (ESP32) works in 32-bit registers natively. (Judgment call, not a cited rule.)
- **`f64` has no `Ord`, so `.max()`, `.min()` and `.sort()` won't compile on floats**
  (`E0277: f64: Ord is not satisfied`). `f64` follows the IEEE 754 float standard, which
  includes a special error value, NaN ("not a number", e.g. `0.0 / 0.0`). Comparing NaN with
  anything, even itself, is `false`. `Ord` promises that EVERY pair of values can be ordered,
  and NaN breaks that promise, so floats only get `PartialOrd`, where a comparison can come
  back with no answer:

  | Expression | Result |
  |---|---|
  | `nan == nan` | `false` |
  | `nan < 1.0`, `nan > 1.0` | `false`, `false` |
  | `nan.partial_cmp(&1.0)` | `None` (no answer) |
  | `1.0_f64.partial_cmp(&2.0)` | `Some(Less)` |

  The fix is to fold with the float's own method: `v.iter().copied().fold(f64::NEG_INFINITY, f64::max)`
  (`m5-summary` `summarize`). `f64::max` skips a NaN rather than failing.

## Number bases: decimal, hex, binary

- A RADIX (base) is how many digits a number system has. The VALUE is the same; only the way
  it is WRITTEN changes. Hex is general maths, not a Modbus thing; device manuals (Modbus
  register maps included) just print addresses in hex because 4 bits = 1 hex digit.

  | Base | Digits | 12544 written as | Rust literal |
  |---|---|---|---|
  | 10 decimal | 0-9 | `12544` | `12544` |
  | 16 hex | 0-9, A-F (A=10 … F=15) | `3100` | `0x3100` |
  | 2 binary | 0-1 | `11000100000000` | `0b11000100000000` |

- Each base differs only in how many symbols one position holds, which sets what each position
  is worth (right to left):

  | Base | One position is called | Positions worth |
  |---|---|---|
  | 10 decimal | a digit | 1, 10, 100, 1000 |
  | 16 hex | a hex digit | 1, 16, 256, 4096 |
  | 2 binary | a BIT | 1, 2, 4, 8, 16 |

  So a "bit" is just one binary digit. 12544 is 5 decimal digits, 4 hex digits, or 16 bits.
- The PREFIX is a label for the reader (and for Rust), not part of the number: `0x` = "hex
  follows", `0b` = "binary follows". It tells the code how to INTERPRET the digits, because
  the same digits mean different numbers:

  | Written | Read as | Value |
  |---|---|---|
  | `11` | decimal (no prefix) | eleven |
  | `0b11` | binary | 2 + 1 = 3 |
  | `0x11` | hex | 16 + 1 = 17 |

  The leading `0` is there so Rust sees a number starting, not a variable name; the letter
  names the base. Decimal is the default, so it has no prefix.
- One hex digit = exactly 4 bits: `0x3` = `0b0011`, `0x1` = `0b0001`, `0x0` = `0b0000`, so
  `0x3100` = `0b0011_0001_0000_0000`. A `u16` (16 bits) is always 4 hex digits, which is why
  manuals print register addresses in hex.
- `m4-regmap` only converts hex TEXT to a number (decimal is just how `println!` shows it);
  binary is here for the bit/hex link above.
- Reading hex by place value: each DIGIT place is worth 16× the place to its right. These are
  hex-digit places, not bits.

  | Digit of `0x3100` | `3` | `1` | `0` | `0` |
  |---|---|---|---|---|
  | Place worth | 4096 (16³) | 256 (16²) | 16 | 1 |
  | Adds | 12288 | 256 | 0 | 0 |

  3×4096 + 1×256 + 0×16 + 0×1 = 12544. `0x3100 == 12544` is `true`: same number, two spellings.
- TEXT to number, two steps:
  1. Remove the label: `"0x3100"` → `"3100"`, with `text.strip_prefix("0x")` (`Some(rest)` or
     `None`) or `text.trim_start_matches("0x")` (returns the text, minus any leading `0x`).
     `from_str_radix` does not understand `0x` and rejects it.
  2. Read the digits in base 16: `u16::from_str_radix("3100", 16)` is `Ok(12544)`; the same text
     in base 10 is `Ok(3100)`. It returns a `Result` because reading can fail:
     `u16::from_str_radix("ZZ00", 16)` is `Err(ParseIntError { kind: InvalidDigit })`, since
     `Z` is not a hex digit (only 0-9, A-F). That error says WHAT went wrong, not WHERE, so
     `parse_address` replaces it with its own `BadAddress { line_nr, text }`.
  `.parse::<u16>()` is always base 10.
- `1 << n` is 2 to the power of n. `<<` is a LEFT SHIFT: it moves every bit n places left and
  fills the right with 0s. In binary each place is worth 2× the one to its right, so one shift
  doubles the number, and n shifts of 1 give 2ⁿ (real output, from `tests2`):

  | Code | Value | Binary |
  |---|---|---|
  | `1 << 0` | 1 | `0b000000001` |
  | `1 << 1` | 2 | `0b000000010` |
  | `1 << 3` | 8 | `0b000001000` |
  | `1 << 8` | 256 | `0b100000000` |

  - `1 << 0` is 1, not 0: zero shifts leave the 1 where it is (2⁰ = 1).
  - `x << n` is x × 2ⁿ for any x: `3 << 2` = 3 × 4 = 12. `>>` shifts right and halves,
    dropping the remainder: `13 >> 1` = 6.
  - Why it matters for Modbus: `m2-registers` joins two 16-bit registers as
    `high * 65536 + low` (`m2-registers/src/main.rs:43`); 65536 is 2¹⁶, so that is the same
    as `(high << 16) | low`, the form vendor C code uses. One bit of a status register is
    tested with `value & (1 << bit) != 0`.
- Number to TEXT: `{n}` decimal, `{n:#x}` → `0x3100`, `{n:#b}` → `0b11000100000000`.
- These are Rust standard library (`u16::from_str_radix`), used in `m4-regmap`'s `parse_address`.
- Where hex shows up in industrial automation: the layers in `/docs/notes/industrial-automation/overview.md`, Modbus bytes and function codes in `/docs/notes/industrial-automation/modbus.md`.

## Shadowing vs `mut`

- `let number = 3;` again makes a new variable that reuses the name, so its type can differ.
- `mut` overwrites the same variable, whose type was fixed at the first `let`.
- `mut` allows any change to what the variable holds: replacing an item (`a[0] = 9`) or
  growing a `Vec` (`v.push(4)`). Without it: `error[E0594]: cannot assign to a[_], as a is
  not declared as mutable`.
- An array can only replace items (its length is in its type); a `Vec` can replace and
  grow. Both need `mut`.

## Return value: the last expression

- A block's value is its last expression, written WITHOUT a trailing `;`.
- A `;` discards the value, so the block gives `()` instead.
- `fn f() -> i32 { n * n; }` fails: expected `i32`, found `()`.
- No `-> T` in the signature means the function returns `()`.

## Printing: `println!` and `{}`

- `println!` is a macro (the `!`): at compile time it pairs each `{}` with the next value after
  the text, in order. `println!("{} {}", 10 + 1, f(2))` evaluates each value, then prints it.
- `{name}` prints a variable by name, with no value after the comma.
- The count is checked when compiling: two `{}` and one value fails with
  `2 positional arguments in format string, but there is 1 argument`.
- A value in `{}` must implement `Display`. Numbers and text do; your own struct does not
  (`E0277: Reading doesn't implement std::fmt::Display`).
- A type is not a value: `f(65535, u32)` fails with `E0423: cannot find value u32`.
- `{}` is the clean, user-facing form and needs `Display`; `{:?}` is the developer form that
  shows the structure and needs `Debug`.

  | Value | `{}` | `{:?}` |
  |-------|------|--------|
  | number, text | `12.4` | `12.4` |
  | `Option` (what `map.get(k)` returns) | `E0277: Option<&f64> doesn't implement Display` | `Some(12.4)` or `None` |
  | a `HashMap` or `Vec` | does not compile | `{"battery_v": 12.4}` |
  | your own struct or enum | does not compile, unless you write `Display` | works after `#[derive(Debug)]` |

- The two traits are INDEPENDENT: an `impl Display for ParseError` gives `{}` only, and `{:?}`
  on it is still `E0277: ParseError doesn't implement Debug` until `#[derive(Debug)]` is added.
  `Display` can NEVER be derived (`#[derive(Display)]` is `cannot find derive macro Display`):
  the message a person reads is yours to write. `Debug` is a structural dump, so the compiler
  can generate it. Error enums usually have both (weak spot 10).

  | | `Debug` (`{:?}`) | `Display` (`{}`) |
  |---|---|---|
  | Reader | a programmer (logs, `assert_eq!` failures, debugging) | a person using the program (reports, UI) |
  | Setup | `#[derive(Debug)]`, generated | `impl fmt::Display for T`, written by hand |
  | Output | exact structure: field names, quotes on text (`"battery_v"`) | whatever text you write (`battery_v`) |
  | Std types | almost all (`Vec`, `Option`, `HashMap`) | only plain values (numbers, text, `bool`, `char`) |

- A lookup can fail, so `get` returns `Some(value)` or `None`, not the bare value. To print
  just the number, unwrap it first (`map.get(k).unwrap()`), or handle both cases with `match`
  (`options1-3`).

## Comments: `//`, `///`, `//!`

| Kind | For | Shown by |
|------|-----|----------|
| `//` | notes for whoever edits the code | nobody; tools ignore it |
| `///` | documents the item below it (fn, struct, field) | `cargo doc` and the editor's hover |
| `//!` | documents the whole file, crate or module | `cargo doc`, as the front page |

- A `///` opens with a one-sentence summary of what the item does, then details, then
  sections where they apply: `# Examples`, `# Panics`, `# Errors` (rustdoc book; Rust API
  Guidelines). Questions and to-do notes go in `//`, never `///`. The shape, from
  `m5-summary` `summarize_windows`:

  ```rust
  /// Summarizes each run of `size` readings in order; the last window may be shorter.
  ///
  /// # Panics
  ///
  /// Panics if `size` is zero.
  fn summarize_windows(values: &[f64], size: usize) -> Vec<Summary> {
  ```

  - The FIRST line is the summary: `cargo doc` shows it in lists and the editor shows it on
    hover, so a placeholder there shows up everywhere.
  - A bare `///` is a blank line. It separates paragraphs, so put one after the summary and
    on each side of a `# Heading`.
  - Which sections to add:

    | Section | Add it when | Example |
    |---|---|---|
    | `# Panics` | some input crashes it | `chunks(0)`, a divisor of 0 |
    | `# Errors` | it returns `Result`: list each `Err` and when | `m4-regmap` `parse_line` |
    | `# Examples` | for public library code; a fenced example there runs as a test (a doctest) in a library crate | not in our binary crates |

  - Wrap code names in backticks (`` `size` ``) so the docs show them as code.
- An "oracle" is a testing word, not a Rust one: the source of the expected answer, worked
  out without the code under test (by hand, a device display, another program). In
  `assert_eq!(f(1, 0), 65536)` the `65536` is the oracle.
- `///` must sit directly above an item. Inside a function body there is no item below it, so it
  is a compile error: `E0658` "attributes on expressions are experimental", with the help "for a
  plain comment, use `//`".
- A note on WHY a line is written the way it is (a `>` chosen over `>=`, an arm order) is a `//`
  on the line above it, inside the function. The `///` above the `fn` says what the function
  does, so hover shows it to callers.

## Unfinished code: `todo!()`

- `todo!()` fits any return type, so the file compiles; calling it panics with
  `not yet implemented` at that line. The std docs: "a placeholder to let your code pass type
  analysis".
- `todo!()` means "I will write this"; `unimplemented!()` means "not provided", maybe on
  purpose.
- Use it only while writing. Finished code has none: it always panics. Clippy's opt-in
  `clippy::todo` lint finds leftovers.

## Where to look things up

- The std reference: https://doc.rust-lang.org/std/index.html (search box at the top).
- A method sits on its type's page: `char::is_alphabetic` is at
  https://doc.rust-lang.org/std/primitive.char.html#method.is_alphabetic
- Offline, matching the installed Rust: `rustup doc --std`
- In Zed: hover a method for its doc comment, or go to definition.

## Slices and `&`

- `&a[1..4]` is a view into `a`: a pointer to the first element plus a length. No copy is made.
- `a[1..4]` alone has type `[i32]`, whose length is not in the type, so a local variable cannot
  hold it. `&` makes it `&[i32]`, always 16 bytes on a 64-bit machine (8 for the address, 8 for the length).
- The `&` does not tell the compiler how long the block is; the length is stored inside the
  reference at runtime.
- The length is `end - start`: `1..4` is 3, `1..5` is 4, `..` is the whole array. It is not `n`
  and not the array's size.
- `1..4` starts at index 1 and stops before index 4: indexes 1, 2, 3.
- An end past the array's length panics at runtime: `range end index 9 out of range for slice of length 5`.
- A slice is a VIEW of BORROWED items: a pointer to the first item plus a count, nothing copied.
  It is not only for `Vec`; anything stored as one continuous row has slices:

  | # | Owner | Slice of it |
  |---|---|---|
  | 1 | an array `[i16; 3]` | `&arr`, `&arr[1..]` |
  | 2 | a `Vec<f64>` | `&v`, `&v[1..3]` |
  | 3 | a `String` | `&str` is a slice of text |

- Its main job is a FUNCTION PARAMETER that only reads: `values: &[f64]` accepts an array, a
  vec, or part of either. Real output, one `show(slice: &[i16])`:

  ```
  show(&arr)      →  slice [183, 65, 14] has 3 items
  show(&v[..])    →  slice [183, 65, 14, 99] has 4 items
  show(&v[1..3])  →  slice [65, 14] has 2 items
  show(&v[..0])   →  slice [] has 0 items
  ```

  Take `&[T]` (or `&str`), not `&Vec<T>` (or `&String`). Clippy `ptr_arg`: ``writing `&Vec`
  instead of `&[_]` involves a new object where a slice will do``.
- WHERE THE LENGTH LIVES decides who checks it:

  | # | Type | Length known | Wrong length possible? |
  |---|---|---|---|
  | 1 | tuple `(i16, i16, i16)` | in the type: always 3 | no, the compiler checks |
  | 2 | array `[i16; 3]` | in the type: the `3` | no, the compiler checks |
  | 3 | slice `&[i16]` | in the value, at runtime | yes: YOUR code checks (`BadLen` in Rustlings `try_from_into`) |

  A slice pattern checks the length and names the items in one step: `[a, b, c] => ...`
  matches exactly 3 (`m4-regmap` `parse_line` matches 4).
- `*` to take a value OUT of the view, `&` to LEND a value to a function that only reads. Both
  from Rustlings `try_from_into`:

  | # | Code | Why |
  |---|---|---|
  | 1 | `let [r, g, b] = slice else { ... };` then `(*r, *g, *b)` | the slice is a view, so a pattern on it names ARROWS into it: `r` is `&i16` (real: ``expected `()`, found `&i16` ``). `*` follows each arrow to copy the `i16` out, because the tuple version takes values |
  | 2 | `!(0..=255).contains(&r)` | `contains` only READS the item: `fn contains<U>(&self, item: &U) -> bool`. It asks for a borrow, so pass `&r`. A plain `r` is ``E0308: expected `&_`, found `i16` `` with "help: consider borrowing here" |

  Same rule as `.cloned()`: read the signature of the NEXT function. Takes a value → give a
  value (`*`). Takes `&` → lend it (`&`).

## `vec!` and `[ ]`

- `x[1]` is indexing: the item at position 1. `vec[a]` fails with `cannot find value 'vec'`,
  because it reads as indexing a variable named `vec`.
- `vec![...]` (with the `!`) is a macro that builds a `Vec`, one item per comma-separated thing.
- `vec![b]` with `b = [1, 2, 3]` is `[[1, 2, 3]]`: a list of ONE item, the array.
  `vec![1, 2, 3]` has three items.
- The compiler's hint `use !` fixes the first error but can lead to a type error on the next line.
  Read the next error before trusting a hint.

## References and borrowing

- `let y = &mut x;` makes `y` a note (an address, 8 bytes on a 64-bit machine) pointing at
  `x`'s data. `y.push(42)` changes the list `x` owns, not `y`.
- At any moment a value has many `&` readers or ONE `&mut` writer, never both and never two
  writers (`E0502`, `E0499`). A growing `Vec` can move to a new block, which would leave a
  second pointer at the old spot.
- A borrow lives from its `let` to its last use, so two `&mut` are fine if the first is
  finished before the second starts.
- A function BORROWS when its parameter has `&` AND the caller writes `&` (`f(&word)`); it
  OWNS when neither does (`f(word)`, which moves `word` away). The two must agree.
- `&` is for reading. To change a borrowed value you need `&mut`. Pass `&` to a function that
  only reads: `&mut` compiles only if the variable is declared `mut` (`E0596` otherwise) and
  asks for write permission the function never uses.
- A reader that is still used later blocks a writer, even a `push` on the very same variable:
  `let r = &s; s.push('b'); println!("{r}");` fails with `E0502` (`push` itself is fine; the
  reader `r` is alive across it). Finish with the reader before the write.
- How to check any `&` by eye: write down the line that creates it and the line that uses it
  LAST. If a write (`push`, `&mut`, an assignment) sits between those two lines, it fails with
  `E0502`. Fixes: use the reader before the write, take the reader after the write, or copy
  the value out (`let copy = v[1];`) so nothing is borrowed.
- `let b = a;` MOVES an owned value such as a `String` or `Vec`: `a` is dead afterwards
  (`E0382`, `borrow of moved value`). Numbers, bools and chars are copied instead, so both
  names stay usable; an owned value needs `.clone()` to be copied.
- `&` = a REFERENCE: a pointer (an arrow) to a value someone else owns, which the compiler
  guarantees still points at something valid. `*` FOLLOWS the arrow to the value. In a type,
  `&f64` is "an arrow to an `f64`"; on a value, `*r` is "the `f64` it points at".
- Read a method's RETURN TYPE to know what you get back. `slice::last` is
  `pub fn last(&self) -> Option<&T>`: it borrows the list (`&self`) and returns maybe an arrow
  to one item. Peel each layer off:

  | # | Return type has | Remove it with |
  |---|---|---|
  | 1 | `Option<...>` | `unwrap`, `?`, `match`, let-else |
  | 2 | `&T` | `*`, `.copied()`, or a `&x` pattern |
  | 3 | plain `T` | nothing: use it |

  `*values.last().unwrap()` peels both, and the `*` applies to the WHOLE chain (methods run
  first, like `*(values.last().unwrap())`). Real output for `values = [12.0, 12.4, 12.5]`:

  ```
  values.last()             →  Some(12.5)   Option<&f64>
  values.last().unwrap()    →  12.5         &f64   (panics on an empty list:
  *values.last().unwrap()   →  12.5         f64     "called Option::unwrap() on a None value")
  ```

  `{:?}` prints `&12.5` and `12.5` the same way, so the TYPE, not the printout, tells them
  apart. Hover the method in Zed or read doc.rust-lang.org to see it.

## No classes: data and functions live apart

- Rust has no classes. A type is a `struct` or an `enum` (the data), and its functions go in a
  separate `impl` block (`impl FunctionCode { fn from_byte(..) }` in `m3-signals`).
- An enum's VARIANTS are not types: in `enum ParsePosNonzeroError { Creation(CreationError),
  ParseInt(ParseIntError) }`, `Creation` and `ParseInt` are variants, and each HOLDS a type.
  `CreationError` is the exercise's own enum; `ParseIntError` is the standard library's,
  brought in with `use std::num::ParseIntError;` (`errors6`).
- Find any type's definition, standard library included, with F12 or Cmd-click in Zed.
  `ParseIntError` is a struct with one private field `kind: IntErrorKind` (read it with
  `.kind()`), in rustup's `.../library/core/src/num/error.rs`.

## Structs: three kinds

- Regular: `struct Reading { volts: f32 }`, made with `Reading { volts: 12.6 }`, read as
  `r.volts`.
- Tuple: `struct Range(i32, i32)`, made with `Range(10, 20)`, read by position as `span.0`.
- Unit: `struct Marker;` has no fields, so it is made by its name alone (`let m = Marker;`).
  It takes 0 bytes and can still implement a trait.
- `..template` (struct update) fills in the fields you leave out: simple ones are copied, an
  owned one like a `String` is MOVED, so the template's field is unusable afterwards unless you
  gave your own value.

## Enums: one choice out of a fixed list

- A struct is AND: every field, every time (leaving one out is `E0063: missing field`).
  An enum is OR: exactly one variant at a time.

  | | `struct` | `enum` |
  |---|----------|--------|
  | holds | all its fields at once | exactly one variant |
  | reads as | volts and amps | Resize or Move or Quit |

- A variant can carry data in the three struct shapes: none (`Quit`), by position
  (`Echo(String)`, `ChangeColor(u8, u8, u8)`), or named (`Resize { width: u64, height: u64 }`).
  Copy the shape `main` uses to make it, with each value replaced by its type.
- Pick one with `Type::Variant`; a name not in the list is `E0599: no variant ... found`.
- `#[derive(Debug)]` lets `{:?}` print it; `{}` does not work on an enum.
- Use a struct when the thing always has all its parts, an enum when it is one of several
  kinds.
- Rust's enum is a "sum type" (one of several shapes); a struct is a "product type" (all of
  its fields). Compared with other languages:

  | Language | What "enum" means | Data per choice? | Every case checked? |
  |----------|-------------------|------------------|---------------------|
  | TypeScript `enum` | named constants (`Red = 0`) | no | no |
  | TypeScript union (`{ kind: "fault"; code: number } \| ...`) | not called enum | yes | only with a `never` check |
  | Go | no enum: `iota` constants, or an interface plus one struct per kind | interface only | no |
  | Rust `enum` | one of several shapes | yes | yes: `match` fails with `E0004` |

## `match`: pick one arm

- `match` looks at a value and runs exactly ONE arm, the first whose pattern fits. In a loop it
  chooses again for every item.
- An arm is `pattern => result,`. For an enum the pattern has the shape that makes the value,
  with NEW variable names where the data goes: `Event::Fault(code) => ...` unpacks the `u16`
  into `code`; `Event::Reading { volts, amps } => ...` unpacks named fields.
- It must cover EVERY case: a missing variant fails with `E0004: non-exhaustive patterns`.
  For numbers or text, finish with `_ => ...` to catch the rest.
- On a number `_` is needed (a `u8` has 256 values). On your OWN enum, avoid `_` and name
  every variant: adding a variant then fails with `E0004` until each `match` decides what it
  means, instead of falling silently into `_` (`m3-signals` `is_write`).
- `match` is an expression: it produces a value, so `let result = match op { ... };` works. An
  arm's last line has no `;` (the last-expression rule), and EVERY arm must give the same type
  (`E0308: match arms have incompatible types`).
- A typical shape (`quiz2`): `for (text, cmd) in input { let r = match cmd { A => ..., B(n) => ... };
  out.push(r); }`.
- Methods that return `&str` (like `trim`) need `.to_string()` in an arm whose siblings return
  `String`, so the types agree.
- A plain NAME as a pattern (`other => ...`) matches anything and BINDS it: the name holds the
  value you gave `match` (whatever sits between `match` and `{`). `other` is not a keyword; any
  name works. Use `_ =>` when you don't need the value, a name when you do.
- SLICE patterns check a list's length and name its items. `match` needs a slice (`&[T]`), not a
  `Vec`, hence `.as_slice()`:

  ```rust
  match text.split(',').collect::<Vec<_>>().as_slice() {
      [address, name, divisor, unit] => ...,  // exactly 4 items, each named
      other => ...,                           // any other count: other.len() says how many
  }
  ```

  For `"0x3104,battery_voltage,100"`: `text` is the whole string; `other` is the slice
  `["0x3104", "battery_voltage", "100"]`, `len = 3` (borrowed from the `Vec`, which owns the
  items). From `m4-regmap` `parse_line`.

## `Option`: a value that may be missing

| Term | Means | In `m3-signals` |
|------|-------|-----------------|
| `Some(v)` | a box with a value inside | `from_byte(0x03)` is `Some(ReadHoldingRegisters)` |
| `None` | an empty box, Rust's null | `from_byte(0x83)` is `None` |
| `Unknown` | a fake value that looks real (NOT in the code) | the rejected design for `from_byte` |
| `_ =>` | the catch-all arm: every case not named above it | `from_byte`'s `_ => None` |

- `Option<T>` is an enum with two variants: `Some(value)` (a value is there) and `None`
  (nothing). A function returns it when "no answer" is a normal outcome (`HashMap::get`, a
  lookup, a reading that may not exist). `HashMap::get` and `Vec::pop` ALWAYS return one, even
  when the key or item is there. `Some(5)` and `5` are different types, so
  `assert_eq!(opt, 5)` fails with `E0308: expected Option<u16>, found integer`.
- `None` is Rust's null; `Some(v)` means "not null, and here is `v`". Unlike null, only an
  `Option` can be `None`, and you cannot use the value until you open it with `match` or
  `if let`: calling the inner type's method on the `Option` is `E0599` (`no method named
  is_write found for enum Option`). `Some(last) =>` opens it and names the value `last`.
- The CALLER opens the box; `is_write` only ever gets a real `FunctionCode`. The check is on
  the TYPE, at compile time, so even `Some(x).is_write()` is `E0599`: nothing runs. Comparing
  two boxes needs no opening: `assert_eq!(FunctionCode::from_byte(0x83), None)`.
- Prefer `Option` to a stand-in value (an `Unknown` variant, a `0.0`). A stand-in looks like
  a real answer, so a caller who forgets the missing case compiles and gets a silent wrong
  result: `FunctionCode::Unknown.is_write()` is `false`, and a missing register read as `0.0`
  looks like a panel reading 0. With `Option`, `get` gives `Some(0.0)` for a real 0 and
  `None` for a missing register (`m3-signals` `from_byte`).
- Get the value out with `.unwrap()`: `Some(4).unwrap()` is `4`, but `None.unwrap()` PANICS
  (`called Option::unwrap() on a None value`). Use it only where `None` cannot happen.
- Make one with `Some(...)` or `None` as the function's last expression, like any other
  value (`options1`).
- Handle both cases with `match` (every case must be covered, as for any enum), or use the
  short forms below when you only care about the `Some` case.

  | Form | Runs | Stops |
  |------|------|-------|
  | `if let Some(v) = opt { ... }` | the block once, if `opt` is `Some` | skips it on `None` |
  | `while let Some(v) = opt_source() { ... }` | the block again and again | the first time it gives `None` |

- The pattern is as deep as the value: `Vec::pop()` on a `Vec<Option<i8>>` returns
  `Option<Option<i8>>`, so the pattern is `Some(Some(n))`. A stored `None` is `Some(None)`,
  which does not match, so the loop stops there (`options2`).

## `Result`: a value or the reason it failed

- `Result<T, E>` has `Ok(value)` and `Err(reason)`. The order is fixed: the FIRST type is what
  `Ok` holds, the SECOND what `Err` holds (`Result<u16, String>`: `Ok(100)` or an `Err`
  holding a `String`; in `errors1` both are `String`).
- `None` says "no answer"; `Err(reason)` says WHY. Use `Result` when the caller needs the
  reason (a bad register-map row: which line, what was wrong).
- `&str` to `String`: `.to_owned()`, `String::from` and `.to_string()` always work and are
  equally fast (`from` calls `to_owned` inside); `.into()` works only where the target type is
  already fixed (a return type, the `Err` slot), else `E0283: type annotations needed`. Why:
  `.into()` takes its target FROM THE CONTEXT, while the others state it themselves. No official
  winner (`to_owned()` states intent most exactly; Clippy's opt-in `str_to_string` suggests it).
  `?` uses the same `From` machinery as `.into()`.
- THIS REPO'S CHOICE (a convention, for consistency): a literal is `String::from("...")` (names
  the type, the Book's form, and fixed-capacity embedded strings are built the same
  `Type::from`/`try_from` way); a number or other value is `.to_string()`; combining values is
  `format!(...)`.
- `?` after a `Result`: on `Ok(v)` it unwraps to `v` and the function carries on; on `Err(e)`
  it RETURNS `Err(e)` from the whole function at once. One `?` replaces `is_ok` + `unwrap` +
  `unwrap_err` (clippy `unnecessary_unwrap`) (`errors2`).
- `?` works only inside a function that itself returns a `Result` (or `Option`) whose `Err`
  type fits; in a function returning `()` it is `E0277: the ? operator can only be used in a
  function that returns Result` (`errors3`).
- `main` may return `Result<(), E>`: `()` means "nothing", so success is `Ok(())`. An `Err` out
  of `main` prints `Error: ...` and exits with code 1, which a supervisor can see.
- The compiler checks EVERY path, not just today's input: with `"8"` the `?` never fails, but
  `"beep"` could, so the `Err` path still needs a place to go. That is why `main` needs
  `-> Result<(), E>` whose `E` is the error the `?` passes up (the callee's `Err` type, here
  `ParseIntError`), and why it must end with `Ok(())` (`errors3`).
- `Box<dyn Error>` means "any value whose type implements the `Error` trait". Use it when one
  function's `?`s fail with DIFFERENT error types: `main() -> Result<(), Box<dyn Error>>` takes
  both a `ParseIntError` and a `CreationError` (`errors5`). Your own type joins in with
  `impl Display` plus `impl Error for T {}`.
- Its limit: a caller cannot simply `match` on which error it was; it can print it. For that,
  wrap each error in a variant of your own enum (`ParseInt(ParseIntError)`,
  `Creation(CreationError)`), with a small wrapper per variant used via `.map_err(...)`
  (`errors6`; `m4-regmap`'s `ParseError`).
- `.map_err(f)` NEVER returns from your function: it only changes the error inside the box (on
  `Ok` it does nothing). The RETURN is done by the `?` after it. So
  `s.parse().map_err(Wrap::from_parse_int)?` is the short form of
  `match s.parse() { Ok(n) => n, Err(e) => return Err(Wrap::from_parse_int(e)) }`:
  `map_err` does the wrapping, `?` does the `return` (`errors6`).
- Pass the function's NAME to `map_err`, with no `()`: `map_err(Wrap::from_parse_int)`.
  `map_err` calls it for you, only when there is an error.
- Two lines, two ways out (`errors6` `parse`):
  `let x: i64 = s.parse().map_err(Wrap::from_parse_int)?;` has `?`, so a bad text LEAVES
  here; a good one puts the plain number (`i64`, not `Self`) in `x`.
  `Self::new(x).map_err(Wrap::from_creation)` has no `?` and no `;`: it is the last
  expression, so its whole `Result` (`Ok(Self)`, or `Err` wrapped) IS what `parse` returns.
  `"42"` gives `Ok(..(42))`, `"abc"` `Err(ParseInt(..))` from line 1, `"-5"`
  `Err(Creation(Negative))` from line 2.
- When to write `?`: when you need the value INSIDE the box to keep working with (`x` on the
  next line). On the last line, when the box is already the type the function promises, hand
  the box back as it is: a `?` there opens it and gives `E0308: ? operator has incompatible
  types ... expected Result<..>, found PositiveNonzeroInteger`, and `Ok(...)` would only undo it.
- A `Result` is ALWAYS exactly one of the two: `Ok(..)` or `Err(..)`, never both, never
  neither. So a `match` on it needs exactly two arms (`m4-regmap` `parse_line`: a good row
  gives `Ok(RegisterDef)`, a bad one `Err(ParseError)`).
- Collect-all instead of stop-at-first: loop, `match` each `Result`, and push `Ok` values into
  one `Vec` and `Err`s into another; return both as a tuple. Such a function (`parse_map`,
  returning `(Vec<RegisterDef>, Vec<ParseError>)`) is not a `Result` itself: it never fails as
  a whole, it reports how many rows went each way (FIXTURE: 3 and 3).
- Skip lines that are not DATA before parsing (blank, or a `#` comment), with `continue`. They
  are not errors; parsing them would invent false ones (`"# address"` → `BadAddress`). Count
  `line_nr` BEFORE the skip, so later rows keep their real line numbers.

## Closures: `|x| ...` is a tiny unnamed function

- The bars hold the PARAMETERS, like `( )` in a normal function; the expression after them is
  the body. The same test both ways:

  ```rust
  fn is_pv(name: &str) -> bool { name.starts_with("pv") }   // named function
     |name: &str|                name.starts_with("pv")     // closure
  ```

  | Part | Named function | Closure |
  |---|---|---|
  | name | `is_pv` | none |
  | parameters | `(name: &str)` | `\|name: &str\|` |
  | return type | `-> bool` | worked out by Rust |
  | body | `{ ... }` | the expression after the bars |

- Types can be left out (`|def|`) when Rust can work them out from where the closure is used.
- Common use: hand a TEST to an iterator method. `m4-regmap` `find`:
  `defs.iter().find(|def| def.name == name)`. `iter()` walks the rows; `.find` puts each row
  into `def`, runs the body, stops at the first `true` and gives `Some(row)`, else `None`.
  Same result as a `for` loop with `return Some(def)` and a final `None`.
- A closure REMEMBERS variables around it, so `||` (no parameters) is common. Use one to build
  the same error from two exits instead of writing it twice (`m4-regmap` `parse_address`):

  ```rust
  let bad = || ParseError::BadAddress { line_nr, text: text.to_string() };
  let Some(digits) = text.strip_prefix("0x") else { return Err(bad()); };  // no 0x
  match u16::from_str_radix(digits, 16) { Ok(a) => Ok(a), Err(_) => Err(bad()) }  // not hex
  ```

  `bad` names the closure; `bad()` CALLS it and gives a fresh error. Change the error once and
  both exits stay identical.
- `let Some(x) = expr else { return ...; };` (let-else): keep going with `x` when it matches,
  otherwise leave. A short form of a `match` with one good arm and one exit.
- Pass a FUNCTION'S NAME where a closure would only forward its arguments:
  `.filter_map(summarize)`, not `.filter_map(|chunk| summarize(chunk))`. Clippy flags the
  closure as `redundant_closure` (`m5-summary` `summarize_windows`).
  - It works when the function takes the SAME NUMBER and types of arguments the step passes,
    not "only one parameter". `map`/`filter_map` pass 1 item; `fold` passes 2 (so far, item),
    so a 2-parameter function fits `fold`. Real output, `v = [2.0, 4.0]`:

    | Call | Function takes | Result |
    |---|---|---|
    | `.map(halve)` | 1 (`x`) | `[1.0, 2.0]` |
    | `.fold(1.0, scale)` | 2 (`x`, `by`) | `8` |
    | `.map(scale)` | 2 | `E0593: function is expected to take 1 argument, but it takes 2 arguments` |

  - Keep the closure when it does something extra: `|w| summarize(&w[1..])`.
- Book ch. 13 and Rustlings `iterators` (Module 5) cover the rest.

## `iter()` vs `into_iter()`: borrow the items or take them

- `iter()` LENDS each item (`&T`); the collection is still yours afterwards. `into_iter()`
  GIVES each item away (`T`); the collection is used up (except an array of `Copy` numbers,
  which is copied, so it stays usable).

  ```rust
  let numbers = [27, 297];
  let borrowed: Vec<&i32> = numbers.iter().collect();       // [27, 297], items are &i32
  let owned: Vec<i32> = numbers.into_iter().collect();      // [27, 297], items are i32

  let names = vec![String::from("pv"), String::from("soc")];
  for n in names.iter() { }       // n: &String, names still usable
  for n in names.into_iter() { }  // n: String, names is moved
  println!("{names:?}");          // E0382: borrow of moved value: `names`
  ```

- Pick by what the next function TAKES. `divide(a: i64, ...)` takes a value, so
  `numbers.iter().map(|n| divide(n, 27))` fails: `expected i64, found &{integer}` (Rustlings
  `iterators3`). Use `into_iter()`, or keep `iter()` and copy the value out with `*n`.
- `.cloned()` / `.copied()` sit between a BORROW and a function that wants VALUES. `iter()`
  hands out arrows (`&f64`); `f64::min` is `fn min(self, other: f64)`, plain numbers only. So
  `.cloned()` reads each arrow and passes on a COPY of the number. The collection is never
  changed: `iter()` only reads, `.cloned()` only copies out (`m5-summary` `summarize`).

  ```
  values.iter()                     →  &12.0  &12.4  &12.8   arrows into the list
         .cloned()                  →   12.0   12.4   12.8   copies of the numbers
         .fold(f64::INFINITY, f64::min)  →  12.0
  ```

  Without it (real output): `E0631: type mismatch in function arguments`, `expected function
  signature fn(_, &_) -> _`, `found fn(_, _) -> _` (fold passes an arrow, `min` takes numbers).
  - It is about the TYPE the next function takes, not about protecting the original.
  - `sum()` needs no copy step: it accepts `&f64` directly. Check what the next function takes.
  - `.copied()` = `.cloned()` for `Copy` types (numbers, `bool`); `.copied()` says "cheap copy".
    `.cloned()` also works on `String`, where it is a real allocation. Same as writing
    `|m, v| m.min(*v)` yourself.
- Read-only work (`find`, `any`, printing) uses `iter()`, so the rows stay yours (`m4-regmap`
  `find`). Moving each item into something new uses `into_iter()`.
- A `for x in &v` loop is `v.iter()`; a `for x in v` loop is `v.into_iter()`.
- WHICH ONE INSIDE A FUNCTION depends on who owns the collection, not on being in a function:

  | The collection is | Use | Items | Rustlings example |
  |---|---|---|---|
  | a local the function OWNS and won't need again | `into_iter()` | `T` | `iterators3` `numbers` array |
  | a parameter BORROWED (`&[T]`, `&Vec<T>`, `&HashMap`) | `iter()` (or `.values()`) | `&T` | `iterators2` `words: &[&str]`, `iterators5` `map` |

  `into_iter()` on a borrow can't take the items (you don't own them), so it quietly acts like
  `iter()` and still gives `&T`. Clippy flags it (`into_iter_on_ref`): "equivalent to `.iter()`
  and will not consume the `slice`". Write `iter()` there so the code says what happens.

## The pipeline: `iter` → `map` → `collect`

- Read left to right: walk the items → change each one → build a new collection.

  ```rust
  numbers.into_iter()          // walk: each n is i64
      .map(|n| divide(n, 27))  // change: each n becomes a Result<i64, DivisionError>
      .collect()               // build: whatever the RETURN TYPE says
  ```

- `map` and the other steps are LAZY: `.map(...)` returns a PLAN (a `Map` value), not
  numbers. Nothing runs until a CONSUMER asks for items (`collect`, `sum`, `count`, `find`, a
  `for` loop, or `next()`). A chain with no consumer does nothing, and the compiler warns:
  `warning: unused Map that must be used`.
  - Every consumer works by calling `next()`; each `next()` runs the closure ONCE, for ONE
    item. Items nobody asks for never run.
  - Items flow through the whole chain one at a time, not one stage at a time. Real output,
    each closure printing as it runs, `readings = vec![12.0, 12.4, 12.8]`:

    ```
    let plan = readings.iter().map(...);   →  (prints nothing: only a plan)
    plan.collect()                         →  map sees 12 / map sees 12.4 / map sees 12.8
    step.next() then step.next()           →  map sees 12, Some(24.0) / map sees 12.4, Some(24.8)
    .map(...).filter(...).sum()            →  map 12, filter 24, map 12.4, filter 24.8, ...
    ```

  - Why: no wasted work (`find` stops at the first match), and no in-between `Vec` between
    `map` and `filter`. A summary can stream readings one at a time.
  - Rule: ADAPTERS (`map`, `filter`) build the plan; CONSUMERS run it.
- `collect` reads the type it must build from the function's return type (or a `let x: T`), so
  the `::<...>` turbofish is only needed when there is no type to read. Same items, two shapes:

  | Return type | Result for `27, 297, 38502, 81` | On the first `Err` |
  |---|---|---|
  | `Vec<Result<i64, DivisionError>>` | `[Ok(1), Ok(11), Ok(1426), Ok(3)]` | kept, one per item |
  | `Result<Vec<i64>, DivisionError>` | `Ok([1, 11, 1426, 3])` | stops, returns that `Err` |

  Don't check for errors yourself first and return your own error: `collect` already returns
  the REAL one (a hardcoded `NotDivisible` hid a `DivideByZero`).
- End the function on the chain itself; `let result = ...; result` adds nothing.
- CONSUMERS end the chain and make it run. Real output for `socs = vec![80, 15, 95, 15]`:

  | Call | Gives | Output |
  |---|---|---|
  | `socs.iter().count()` | how many items | `4` |
  | `socs.iter().filter(\|s\| **s == 15).count()` | how many match | `2` |
  | `socs.iter().sum::<i32>()` | all added | `205` |
  | `(1..=4).product::<i32>()` | all multiplied | `24` |
  | `socs.iter().any(\|s\| *s > 90)` | does ANY match? | `true` |
  | `socs.iter().find(\|s\| **s > 90)` | the FIRST match | `Some(95)` |
  | `socs.iter().max()` | the largest | `Some(95)` |
  | `socs.iter().filter(\|s\| **s < 20).collect::<Vec<_>>()` | ALL matches | `[15, 15]` |

  `filter` is not a consumer: like `map` it is a lazy step that keeps only the items passing
  the test. An empty range's product is 1, so `(1..=0).product()` is `1` and `factorial(0)`
  needs no special case (`iterators4`); an empty `sum` is 0.
- `**s` is TWO dereferences, one `*` per `&`. `iter()` items are `&i32`, and `filter`/`find`
  hand their closure a reference TO the item, so `s` is `&&i32`; `**s` is the plain `i32`.
  `any` and `map` get the item itself (`&i32`), so one `*`. Leave the stars off and it won't
  compile: `E0277: can't compare &&{integer} with {integer}`.
- The stars can move into the PARAMETER instead: a `&` there is a pattern that unwraps one
  reference, like `Some(x)` unwraps an `Option`. All three count `2` for `socs`:

  | Closure | `s` inside is | Works for `String`? |
  |---|---|---|
  | `\|s\| **s == 15` | `&&i32` | yes |
  | `\|&s\| *s == 15` | `&i32` | yes |
  | `\|&&s\| s == 15` | `i32`, copied out | no: `E0507: cannot move out of a shared reference` |

  Unwrapping all the way COPIES the value out, which only a `Copy` type (numbers, `bool`, a
  `#[derive(Copy)]` enum) allows. A METHOD call needs no stars: `n.starts_with('p')` works on
  `&&String`, because `.method()` follows references for you and `==` does not.
- Which to write: Rust's own `Iterator::filter` docs call `|x| **x` "possibly confusing" and
  say "It's common to instead use destructuring on the argument": `|&x| *x` or `|&&x| x`. So
  `Copy` values take `|&&x| x` (or `|&x| *x`); anything else takes `|x|` and methods. Clippy
  enforces none of them: a style choice, not a correctness one.

## `map` vs `flat_map`, `count` vs `sum`

- Real output for two maps of `Progress` (Rustlings `iterators5`), `a = {vars1: Complete,
  vars2: None}` and `b = {iter1: Complete}`:

  ```
  map(len)         -> [2, 1]                          one result per map
  map(values)      -> [[Complete, None], [Complete]]  still one item per map: nested
  flat_map(values) -> [Complete, None, Complete]      every map's items in one stream
  count (items)    -> 3
  sum of [2, 1]    -> 3
  count Complete   -> 2
  ```

- `map` turns each item into ONE new item, so 2 maps in gives 2 things out. `flat_map` turns
  each item into SEVERAL and pours them all into one stream: use it when each item holds a list
  (a map's values, a line's fields) and you want to work on all of them together.
- `count` counts HOW MANY items there are and ignores their values; `sum` ADDS the values. For
  `readings = [12, 0, 7]`: `count()` is `3`, `sum()` is `19`. An empty `count` or `sum` is `0`.
- `count` always gives a `usize`. `sum` can make any number type, so it needs one from
  somewhere: the return type (`-> usize`), a `let s: i32 = ...`, or `.sum::<i32>()`. With none:
  `E0283: type annotations needed`.
- Two ways to count across several maps, same answer:

  ```rust
  collection.iter().flat_map(|m| m.values()).filter(|&&p| p == value).count()  // one stream
  collection.iter().map(|m| count_iterator(m, value)).sum()                   // reuse + add
  ```

  The second reuses the one-map function, so the match rule lives in one place (DRY).
- `flat_map` does NOT build one merged map: it is a lazy stream of the values, no keys, nothing
  stored. Speed is the same: 1,000 maps x 1,000 values in a release build took ~4 ms both ways
  (each won a round; noise). Both visit every value once and allocate nothing. Pick by clarity.

## Generics: one definition, any type

- `<T>` is a type placeholder; you already use it in `Vec<T>`, `Option<T>`, `Result<T, E>`.
  Each use fills it in: `Wrapper::new(42)` is a `Wrapper<i32>`, `Wrapper::new("Foo")` a
  `Wrapper<&str>` (`generics2`).
- INTRODUCE before you USE: `T` must appear in `<...>` right after `struct` or `impl` first,
  else `E0425: cannot find type T in this scope`.
- An `impl` needs it twice: `impl<T> Wrapper<T>` = introduce `T` for this block, then say the
  block is for `Wrapper` of that `T`.
- When nothing fixes `T` (an empty `Vec::new()` filled by `.into()`), annotate it:
  `let v: Vec<i16> = Vec::new();`, else `E0282: type annotations needed` (`generics1`).

## Traits: a shared promise (like an interface)

- A trait lists function SIGNATURES ending in `;` (the promise); `impl Trait for Type { ... }`
  repeats each signature EXACTLY and adds the body. A missing one is `E0046: not all trait
  items implemented` (`traits1`).
- Like a TypeScript/Go interface: different types share behaviour without inheritance (Rust
  has no classes). `impl Display for CreationError` (`errors5`) was keeping the `Display`
  trait's promise.
- Unlike most interfaces: you can implement YOUR trait for a type you did not write
  (`impl AppendBar for String`, `impl Describe for u16`). The limit (the orphan rule): someone
  else's trait for someone else's type is `E0117`, e.g. `impl Display for Vec<u16>`. One of
  the two must be yours.
- `Self` (capital) is the TYPE after `for` in the `impl` line: in `impl AppendBar for
  Vec<String>`, a trait's `fn append_bar(self) -> Self` reads `-> Vec<String>`. `self`
  (lowercase) is the VALUE. The method exists only on the type the `for` names, so match what
  the caller uses: `Vec<&str>` and `Vec<String>` are different types, and the wrong one is
  `E0599: no method named append_bar found for struct Vec<String>` (`traits2`).
- `impl Trait` as a PARAMETER type means "any type that implements this trait":
  `fn compare(a: impl Licensed, b: impl Licensed)` takes `SomeSoftware` and `OtherSoftware`;
  inside, you can call only what the trait promises. An exact type (`a: Counter`) refuses a
  `Voltage` (`E0308`) (`traits4`).
- Each `impl Trait` is its OWN hidden placeholder, so two parameters may be DIFFERENT types.
  The generic form with ONE `T` (`fn compare<T: Licensed>(a: T, b: T)`) forces both to be the
  SAME type: passing two different ones is `E0308: expected SomeSoftware, found
  OtherSoftware`. Two placeholders (`<A: Licensed, B: Licensed>`) matches `impl` again.
- A BOUND (`T: Display`) REQUIRES, it does not CAST: nothing is converted (`2.1` stays `f32`,
  `"A+"` stays `&str`); it only lets in types that already keep the promise. A bare `T` promises
  nothing, so `{}` on it is `E0277: T doesn't implement std::fmt::Display`; `impl<T: Display>
  ReportCard<T>` fixes it (`use std::fmt::Display;` at the top). A type without it (a `Vec`) is
  refused at compile time: `E0599: the method print exists ... but its trait bounds were not
  satisfied` (`quiz3`). Converting is `as` / `.into()` / `String::from`; a different job.

## Lifetimes: how long a borrow stays valid

- `&'a str` = borrowed (`&`) + lifetime (`'a`) + type (`str`). The `'` marks a LIFETIME name
  (a span of time), not a type; `a` is just the conventional name (`'x`, `'input` work too).
  Like `<T>`, INTRODUCE it first: `fn longest<'a>(...)`.
- Needed when a function RETURNS a borrow and the compiler cannot tell which input it came
  from: `fn longest(x: &str, y: &str) -> &str` is `E0106: missing lifetime specifier`
  (`lifetimes1`).
- `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`: one shared `'a` means the result lives
  no longer than the SHORTER-lived input (the time BOTH are alive), NOT the longer. The result
  may be either `x` or `y`, so it must be safe for whichever dies first.
  - Used while both are alive → compiles.
  - `y` dropped at the end of an inner `{ }`, result used after → `E0597: second does not live
    long enough`, even when the result was actually `x`: the compiler checks the SIGNATURE,
    not what happens at runtime. (If `'a` meant the longer one, this would compile and read
    freed memory.)
  - Separate `'a`/`'b` while returning either → `lifetime may not live long enough`.
- `'a` is not the data or the type: `x` and `y` can hold different text and still share one
  `'a`. The compiler fills `'a` in at each call from where your variables actually live.
- A lifetime NEVER makes a value live longer: `second` is dropped at its `}` no matter what
  `'a` says. `'a` only limits how long the RESULT may be used. To use the result after the
  block, move the value out of the block (declare it alongside `first`); the borrow follows
  where the value lives.
- A STRUCT that holds a borrow needs one too: `struct Book<'a> { author: &'a str, title: &'a
  str }` = a `Book` may live no longer than the text it borrows. Without it, `E0106: missing
  lifetime specifier` (`lifetimes3`). Same shape as a function: introduce `<'a>` after the
  name, put `'a` on each `&`.
- Why it is not automatic: a struct does own its fields, but a `&str` field only POINTS at
  text owned by a variable OUTSIDE the struct. The struct cannot know how long that outside
  owner lives. `Owned { name: line.clone() }` survives `line` being dropped; `Borrowed {
  name: &line }` used after that is `E0597: line does not live long enough`. Lifetimes are
  never inferred inside a TYPE definition (elision covers only function signatures), so the
  type itself states the rule for every place it is used.
- `String` field vs `&'a str` field: `String` = the struct owns a copy, no lifetime, can be
  returned and stored freely (the default for `RegisterDef`). `&'a str` = no copy, but the
  struct is tied to its source (worth it when parsing a big buffer and discarding the
  structs before the buffer).
- String literals (`"1984"`) live for the whole program (`&'static str`), so a `Book` built
  from them is always fine.

## HashMap: look up by key

- `HashMap<K, V>` finds a value by a key (`"battery_v"` → `12.4`); a `Vec` finds by position.
  `use std::collections::HashMap;`, then `HashMap::new()`. `insert` changes the map, so the
  variable needs `mut` (`E0596` otherwise).
- `insert` on an existing key REPLACES the value; the size does not grow.
- `get(&key)` ALWAYS returns an `Option`: `Some(value)` or `None`, never the bare value, because
  a lookup can fail. Printing it with `{:?}` shows the wrapper (`Some(12.5)`), and `{}` does not
  compile (`Option` has no Display, `E0277`). To use the number, take it out of the `Some`
  (`unwrap`, `if let`, `match`). `contains_key(&key)` is the plain yes/no.
- Add only if missing: `map.entry(key).or_insert(v)` (an existing key is left alone).
- Update from the old value: `*map.entry(key).or_insert(0) += n;`. `or_insert` returns a
  `&mut V`, a borrow of the value inside the map, so `*` reaches the number
  (`E0368: += cannot be applied to &mut u32` without it).
- A struct value that implements `Default` starts at zero with `or_default()`, and its fields
  are changed directly: `map.entry(team).or_default().goals_scored += n;` (no `*` needed).
- A key type must derive `Hash`, `PartialEq` and `Eq` (a key enum, as in `hashmaps2`).
- A map's order is not fixed: sort the entries before printing or comparing.

## Modules: `pub` and `use`

- Everything in a `mod` is private by default. `pub` makes one item visible from outside;
  calling a private one fails with `E0603: function ... is private`. Code in the same module
  can always use its private items. Only add `pub` to what the outside needs.
- A struct's fields are private ONE BY ONE: `pub struct` lets other crates name the type, and
  each field needs its own `pub` to be read or written from outside.

  ```rust
  pub struct Reading {
      pub value: f64, // other crates may read and write it
      count: usize,   // only this crate may touch it
  }
  ```

  | # | In another crate | Result |
  |---|---|---|
  | 1 | `r.value = 13.0;` | OK |
  | 2 | `r.count()` (a `pub fn` that returns `self.count`) | OK, read-only |
  | 3 | `r.count = 99;` | `E0616: field count of struct Reading is private` |
  | 4 | `Reading { value: 1.0, count: 5 }` | `E0451: field count of struct Reading is private` |

  A private field protects a rule (like `String`'s bytes staying valid UTF-8); a plain data
  struct such as `Summary` makes every field `pub`. The other way round fails too: a `pub fn`
  returning a private struct gives `type Summary is more private than the item summarize`.
- A nested module must be `pub` too, or its path is blocked (`E0603: module solar is private`).
- `use` brings a path into scope so you write the short name: `use power::battery::percent;`
  then `percent()` instead of `power::battery::percent()`.
  - `as` renames: `use power::solar::watts as pv_watts;`
  - `{}` groups one path on one line: `use std::time::{SystemTime, UNIX_EPOCH};`
- A `use` only counts inside the module (or file) it is written in: using `percent()` in
  `main` when only `mod panel` has the `use` fails with `E0425: cannot find function`.
- `pub use` re-exports: the name becomes reachable from outside, as `delicious_snacks::fruit`
  in `modules2`. Without the `pub`, `E0603: constant import fruit is private`.
- A module does not see what is outside it unless it asks. An enum written at the top of the
  file and used inside `mod my_module` needs `use super::Command;` there, or it fails with
  `E0425`/`E0433: cannot find type Command in this scope`.
- Paths start from a place:

  | Path | Starts from |
  |------|-------------|
  | `super::Op` | the level ABOVE this module (like `..`) |
  | `self::fruits::PEAR` | this module's own child |
  | `crate::power::battery::percent` | the root of the program (the file), from anywhere |
  | `labels::describe` | a module reached by name from the level it sits in |

  A test module reaches a function in a sibling module through the parent:
  `use super::my_module::transformer;`.
- `use` is not a copy and not a call: it adds a second name for the same item. The standard
  library works the same way: `use std::time::Duration;` brings in `Duration`.

## Tests: `#[cfg(test)]`, `#[test]` and `use super::*`

Tests move checks out of `main`: `cargo test` runs each one on its own and names the one that
failed, where an `assert_eq!` in `main` stops at the first failure.

```rust
fn is_positive(n: i64) -> bool { n > 0 }

#[cfg(test)]                 // compile this module only for `cargo test`
mod tests {
    use super::*;            // bring in everything from the file above

    #[test]                  // this function is a test
    fn positive_works() {
        assert!(is_positive(5));      // true, passes
        assert!(!is_positive(-3));    // `!` flips false to true, passes
    }
}
```

What `#[cfg(test)]` does: `cfg` is CONDITIONAL COMPILATION. The module is compiled only when
you run `cargo test`; `cargo run` and `cargo build` throw it away before compiling, so the
shipped program carries no test code and stays smaller.

- It is not "skipped at run time": in a normal build `mod tests` does not exist at all, so
  `main` calling `tests::helper()` fails to compile (real output):
  `error[E0433]: cannot find module or crate tests in this scope`.
- Who decides: the COMMAND, through a compiler flag, before your code is read. `cargo test`
  calls `rustc ... --test`, which makes `cfg(test)` TRUE; `cargo build` and `cargo run` leave
  the flag out, so it is FALSE (seen with `cargo test -v` vs `cargo build -v`). `#[test]` does
  not switch it on: it only marks a function for the test runner to call.

  | Command | flag passed to `rustc` | `cfg(test)` |
  |---|---|---|
  | `cargo test` | `--test` | true |
  | `cargo build` / `cargo run` | none | false |

- It works on ANY item, not only `mod tests`: a function, a `use`, a `const`. A plain
  `#[cfg(test)] fn scale` called from `main` fails `cargo run` (real output):
  `error[E0425]: cannot find function scale in this scope` with the note
  `found an item that was configured out`. Rule: if anything outside the tests calls it, it
  gets no `#[cfg(test)]`.
- `cargo test` compiles `main` too, but swaps in the test runner as the entry point, so `main`
  never runs and prints nothing.
- One direction only: tests reach your code through `use super::*`; your code can never reach
  test code.
- Everything is IN by default; `#[cfg(test)]` is the opt-OUT. `#[derive(...)]` looks similar
  (both are `#[...]` attributes) but has nothing to do with inclusion: it writes trait code.

  | Attribute | `cargo run` / `cargo build` | `cargo test` |
  |---|---|---|
  | none | compiled | compiled |
  | `#[cfg(test)]` | left out | compiled |
  | `#[test]` | (inside `cfg(test)`) | called by the test runner |
  | `#[derive(Debug)]` | generates `Debug` code | generates `Debug` code |

Why `use super::*` is needed: the test module sits INSIDE the file, and a module sees nothing
outside it unless it asks.

```
the file (outer module)
├─ fn is_positive      ◄── lives here
└─ mod tests           ◄── cannot see is_positive yet
     └─ fn positive_works
```

- `super` = the module one level up (here, the file). `::*` = everything in it (a wildcard).
- `use super::is_positive;` imports just one item; `use super::*;` is the usual way to start a
  test module.
- `assert!(x)` passes when `x` is `true`; `assert_eq!(a, b)` passes when `a == b` and prints
  both values when it fails.
- To check something is FALSE, flip it with `!` ("not"): `assert!(!is_even(1))` reads "assert
  1 is NOT even". `!` runs after the function returns and flips what came back (real output):

  ```
  is_even(1)  = false
  !is_even(1) = true     ◄── assert! gets true, passes
  is_even(2)  = true
  !is_even(2) = false
  ```

  Without the `!`, `assert!(is_even(1))` fails with `assertion failed: is_even(1)`: the
  function was right (1 is odd), the test asked the wrong question.

Testing that code PANICS: use `#[should_panic]`, not `assert!`.

- Why `assert!` cannot: the panic stops the test function on that line, so an `assert!` below
  it never runs. Only the test runner, outside your function, sees the panic;
  `#[should_panic]` tells it "a panic means pass this time".
- `assert!` itself works by panicking when a check fails, so a panic is how every test fails;
  `#[should_panic]` flips that rule for one test.

```rust
#[test]
#[should_panic]                                  // passes on ANY panic
fn zero_panics() { divisor(0); }

#[test]
#[should_panic(expected = "must not be zero")]   // passes only if the message contains this
fn zero_panics_with_message() { divisor(0); }
```

Real output, with a third test expecting the wrong message:

```
test tests::zero_panics - should panic ... ok
test tests::zero_panics_with_message - should panic ... ok
test tests::wrong_message - should panic ... FAILED
note: panic did not contain expected string
 expected substring: "something else"
```

- Without the marker, a panicking test FAILS; with the marker, a test that does NOT panic
  fails (`note: test did not panic as expected`).
- Prefer `expected = "..."`: plain `#[should_panic]` also passes on an unrelated panic (an
  index out of bounds), so the message proves it panicked for the reason you meant.
- Code that returns `Result` instead of panicking (Module 4's `parse_map`) is tested with
  `assert_eq!(..., Err(...))`, no marker needed.

A failing test reports which one and where (real output):

```
test tests::positive_works ... ok
test tests::this_one_fails ... FAILED
panicked at demo_test.rs:19:9:
assertion failed: is_positive(0)
test result: FAILED. 1 passed; 1 failed
```

## Macros: `macro_rules!` and the `!`

- A macro is code that WRITES code. The compiler replaces each call with the code the macro
  stands for, then compiles the result. A function runs while the program runs; a macro is
  expanded before compiling (Book 20.5). That is how `println!` can take any number of values.
- Define one with `macro_rules!`. Each rule is `(what the call looks like) => { code to put there }`:

  ```rust
  macro_rules! my_macro {
      () => {                              // called with nothing inside ( )
          println!("Check out my macro!"); // ...becomes this line
      };
  }
  ```

- CALL it with `!` after the name: `my_macro!()`. The `!` is how Rust tells a macro call from a
  function call (`println!`, `vec!`, `assert_eq!`, `todo!` all have it). Without it, Rust looks
  for a function. Real output, a macro `greet` called as `greet();` (Rustlings `macros1`):

  ```
  warning: unused macro definition: `greet`
  error[E0423]: cannot find function `greet` in this scope
  ```

  Both messages are the same mistake: no function `greet` exists, and the macro was never called.
  `greet!();` prints `hello from greet`.
- Must it be defined ABOVE the call? A macro yes, a function no. A `macro_rules!` macro
  exists only from its definition DOWNWARD (the Rust Reference calls this textual scope), while
  a `fn` is visible everywhere in its module, above or below. Real output:

  | # | Defined below `main` | Result |
  |---|---|---|
  | 1 | `fn greet()` | runs: `fn defined below main: ok` |
  | 2 | `macro_rules! my_macro` | ``error: cannot find macro `my_macro` in this scope`` (Rustlings `macros2`) |

- A macro's reach also ENDS at the closing `}` of the `mod` it is defined in. `#[macro_use]` on
  the `mod` line keeps its macros usable AFTER that `}` (Rustlings `macros3`). `pub`/`use` is how
  functions leave a module; `macro_rules!` macros use this attribute instead. The compiler's own
  hint names it: `help: have you added the #[macro_use] on the module/import?`
  - "After" is literal: the top-to-bottom rule still holds. Real output, a macro in a
    `#[macro_use] mod tools`:

    | # | Call placed | Result |
    |---|---|---|
    | 1 | in `main`, BELOW the `mod` | `hello from greet` |
    | 2 | in a `fn` ABOVE the `mod` | ``error: cannot find macro `greet` in this scope`` |

- A macro can have SEVERAL rules, separated by `;`. Rust uses the FIRST rule whose left side
  matches the call, like `match` arms. `$val:expr` captures any expression as `$val`
  (Rustlings `macros4`):

  ```rust
  macro_rules! my_macro {
      () => { println!("Check out my macro!"); };            // my_macro!()
      ($val:expr) => { println!("Look: {}", $val); };        // my_macro!(7777)
  }
  ```

  Missing the `;` between rules: ``error: expected `;`, found `(` ``.

## Text: `&str` vs `String`

- `"text"` is a `&str`: borrowed text in the program (16 bytes: address + length). A `String`
  field owns its text (24 bytes: address, length, capacity).
- Rust will not convert silently (`expected String, found &str`). Write `String::from("text")`,
  `"text".to_string()` or `"text".into()`; each copies the text into memory the `String` owns.
- A text literal is always a `&str` (it does not adapt the way `8` does), and a number is free
  to make while a `String` has to allocate and copy, which is why Rust makes you write it.
- A `String` can grow (`push_str`); a `&str` cannot (`no method named push_str`).
- A function that only reads text takes `&str`, and accepts a literal or a `&String`
  (`f(&word)`): Rust turns `&String` into `&str` for you (deref coercion, Book 15.2).
- A reading function never changes the original; its result comes back as a NEW value:
  `let loud = shout(&word);` leaves `word` as `green` and gives `loud` = `GREEN`.

  | Parameter | Changes the caller's value? | Result comes back as |
  |-----------|-----------------------------|----------------------|
  | `&str` / `&T` | no, read only | a new return value |
  | `&mut String` / `&mut T` | yes, in place | often nothing; the original IS the result |

- Which one to use, by the job (parameters: Book 4.3, established; fields and returns follow
  from ownership):

  | Where | Use | Why |
  |-------|-----|-----|
  | function PARAMETER that only reads | `&str` | takes a literal, a `&String` or a slice; a `String` parameter would refuse a literal and take ownership |
  | struct FIELD that keeps the text | `String` | the struct owns it; a `&str` field fails with `E0106: missing lifetime specifier` until lifetimes (Module 4) |
  | RETURN, text built inside the function | `String` | new text has to be owned by whoever receives it |
  | RETURN, a piece of an input | `&str` | a view into the input, nothing copied (`trim`, `&s[0..1]`) |

- Deciding a value's type by eye (`strings4`): does the expression MAKE new text (`to_string`,
  `String::from`, `to_owned`, `format!`, `replace`, `to_lowercase`) or POINT at existing text
  (a literal, `.trim()`, `&s[a..b]`)? New is `String`, pointing is `&str`, and `.into()` is
  whichever the receiver asks for. Do not pick by length or content: the type is fixed when
  compiling.
- Default: take `&str`, store `String`, return `String` when you built it.
- The flow for a `String` (you pick a METHOD; its prefix tells you the cost):

  | Step | Use | Cost | Original after |
  |------|-----|------|----------------|
  | make it from a literal | `String::from("pv_voltage")` | one copy (unavoidable for a literal) | n/a |
  | look at it / pass to a reader | `&name` or an `as_` method (`as_str`) | free: a view | still yours |
  | a changed copy, keep the original | a `to_` method (`to_uppercase`) | a new allocation | still yours |
  | done with it, hand it over | an `into_` method (`into_bytes`) or a plain move | free: memory reused | gone |

  Fastest choice = the cheapest row that does the job: ask "do I still need the original?"
  No: `into_`/move. Yes and only reading: `&`/`as_`. Yes and need a new value: `to_`. For edge
  parsing: split a line into `&str` views, and copy (`String::from`) only the fields you KEEP
  (`m4-regmap`'s `RegisterDef.name`).
- `Vec<&str>` is a list of VIEWS into text that lives elsewhere: right for a short look
  (`let fields: Vec<&str> = line.split(',').collect();` copies nothing), wrong to return when
  the text was made inside the function: the local `String` is dropped at the end, the views
  would dangle, and Rust refuses with `E0515: cannot return value referencing local variable`.
  Return owned copies instead: `Vec<String>` via `.map(|p| p.to_string()).collect()`. The `Vec`
  itself moves out fine; it is the `&str` elements that cannot.

## Methods: what `self` means

- A method lives in `impl Type { ... }`. Its first parameter says how it uses the value:
  `&self` borrows to read, `&mut self` borrows to change, `self` takes ownership and uses it up.
- No `self` at all makes an associated function, called as `Type::new(...)`; `new` is the
  convention for a constructor.
- After a `self` method the original variable is gone (`borrow of moved value`); after `&self`
  or `&mut self` it is still yours.
- `&mut self` is ONE thing, "borrow to write": it changes the caller's value without moving
  ownership. Plain `self` does not write; it TAKES the value.

  | Signature | Meaning | Caller's variable after |
  |-----------|---------|-------------------------|
  | `&self` | borrow to read | still yours |
  | `&mut self` | borrow to read and write | still yours, maybe changed |
  | `self` | take it | gone |
  | `mut self` | take it AND be allowed to change it | gone (return it to hand it back) |

- OWNERSHIP comes from `self` (no `&`); `mut` is only PERMISSION TO CHANGE a value you already
  own. Owning without `mut` and then changing is `E0596: cannot borrow v as mutable, as it is
  not declared as mutable`. `fn f(mut self) -> Self` is the one-step form of
  `fn f(self) -> Self { let mut v = self; ... v }` (`traits1`). The `mut` is private to the
  `impl`: the trait can say `self` while the `impl` writes `mut self`.

- A `self` method is fine as the LAST use of the value. A number copied out before it survives:
  `let x = b.level(); b.recycle();` then `x` works but `b.level()` fails with `E0382`.
- Picking the signature: is the value used again after the call? Then borrow (`&…`). Does the
  method change a field? Then `&mut`.
- Calling: look at the first parameter. Any `self`: a value, a dot, the name
  (`code.to_byte()`). No `self`: the type, `::`, the name (`FunctionCode::from_byte(0x03)`).
  `code.to_byte()` is shorthand for `FunctionCode::to_byte(&code)`.
- METHOD vs ASSOCIATED FUNCTION: a method has `self` in some form and belongs to a VALUE
  (`some_software.licensing_info()`); an associated function has no `self` and belongs to the
  TYPE (`SomeSoftware::new()`, `FunctionCode::from_byte(0x03)`). Calling one the other way is
  `E0599: ... this is an associated function, not a method`.
- Naming tells you which kind it is (Rust API Guidelines, established): a CONSTRUCTOR is an
  associated function, `Type::new` or `Type::from_...` (C-CTOR: `String::from`,
  `FunctionCode::from_byte`); a CONVERSION of a value you already have is a method named by
  cost (C-CONV): `as_` a cheap view (`as_str`), `to_` a new copy and you keep the original
  (`to_string`, `to_owned`, `to_byte(&self)`), `into_` consumes it (`into_bytes(self)`).
  Implement `From`, never `Into` (C-CONV-TRAITS): `.into()` comes free from `From`.
- In a trait, keep `&self` even when the default body ignores it: it makes the dot call work,
  and the signature is the promise for EVERY impl, including overrides that read the value
  (`format!("v{}", self.version_number)`) (`traits3`).
- A `Copy` input is never lost. Numbers, `bool` and `char` are `Copy`, built into Rust. Passing
  one by value hands over a copy, so `from_byte(byte: u8)` takes nothing from the caller, and
  `&u8` would gain nothing. Your own type is `Copy` only if its `#[derive]` lists `Clone, Copy`,
  and only when every field is `Copy` (a `String` field gives `E0204`).
- For any input, ask: if I take it by value, does the caller lose it? `Copy`: no, so take it by
  value. Not `Copy` and only read: yes, so borrow (`to_byte(&self)`). Not `Copy` and meant to be
  used up: take it (`close(self)`).
- The return value never decides this. `from_byte` and `to_byte` both hand back a new value;
  they differ only because `u8` is `Copy` and `FunctionCode` is not.
- A `&mut self` method with NO `->` changes the value IN PLACE and gives back nothing (`()`,
  "unit"). `Vec::resize` is `fn resize(&mut self, new_len: usize, value: T)`: the result is
  left in the variable, not returned. Real output:

  ```
  let r = vec![1, 2, 3, 4, 5].resize(0, 5);   →  r is ()       (the vec is thrown away)
  let mut v = vec![1, 2, 3, 4, 5];
  v.resize(0, 5);                             →  v is []
  v = vec![1, 2]; v.resize(4, 5);             →  v is [1, 2, 5, 5]   (longer: pads with value)
  ```

  So call it on a `let mut` variable, then use the variable. Saving the `()` is Clippy's
  `let_unit_value`: "this let-binding has unit value". To empty a vec, `v.clear()` says it
  directly; `resize(0, _)` is Clippy's "emptying a vector with `resize`" (Rustlings `clippy3`).
- Swap two variables with `std::mem::swap(&mut a, &mut b)`: it takes both as `&mut` and
  exchanges them in place, returning `()`. By hand, the first assignment overwrites a value
  before it is saved. Real output, `a = 45`, `b = 66`:

  | # | Code | Result |
  |---|---|---|
  | 1 | `a = b; b = a;` | `a 66, b 66` (45 is lost; Clippy: "trying to swap") |
  | 2 | `std::mem::swap(&mut a, &mut b);` | `a 66, b 45` |

## Formatting and lints

- Indent is 4 spaces, never tabs; lines up to 100 wide (rustfmt's defaults). Never hand-format:
  `cargo fmt` does it, and Zed does it on save.
- Before every commit: `cargo fmt`, then `cargo clippy`. Zed runs clippy on save too.
- `rust-toolchain.toml` pins Rust 1.100.0 with rustfmt and clippy, so the Mac and WSL compile
  the same way.
