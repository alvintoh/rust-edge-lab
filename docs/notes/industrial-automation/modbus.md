# Modbus: the language on the cable

The protocol layer only. For where it sits among sensors, PLCs and SCADA, see `overview.md`.

Source: MODBUS Application Protocol Specification V1.1b3 (2012),
<https://www.modbus.org/file/secure/modbusprotocolspecification.pdf>

## One request and reply on the wire (Modbus RTU, hex bytes)

```
question:  01   04   31 00   00 01   CRC CRC
           │    │    │       │       └ checksum (catches noise on the cable)
           │    │    │       └ how many registers: 1
           │    │    └ start address: 0x3100
           │    └ function code: 0x04 = Read Input Registers
           └ which device on the cable: unit 1

answer:    01   04   02   04 EF   CRC CRC
           │    │    │    └ the value: 0x04EF = 1263
           │    │    └ 2 bytes of data follow
           │    └ same function code echoed back = success
           └ unit 1 replying
```

- The FUNCTION CODE (2nd byte) says what kind of request it is and so which table: `0x04`
  reads input registers (live readings), `0x03` holding registers (settings).
- A register is 16 bits, so its value travels as TWO bytes, high byte first: 1263 = `0x04EF`
  → `04 EF`. In Rust: `1263u16.to_be_bytes()` is `[0x04, 0xEF]`; `u16::from_be_bytes([0x04,
  0xEF])` is `1263`.
- Trap: the `04` in `04 EF` is NOT the function code, just 1263's high byte. Position decides:
  function code is always byte 2; the value comes after the byte count.
- The CRC is computed from the other bytes; how is a later topic.

## Four tables (spec 4.3)

| Table | Size | Access | Example |
|---|---|---|---|
| Discrete Inputs | 1 bit | read-only | alarm flag |
| Coils | 1 bit | read-write | contactor on/off |
| Input Registers | 16-bit word | read-only | measured voltage |
| Holding Registers | 16-bit word | read-write | charge-power limit |

## Function codes (spec 6.1-6.6)

| Code | Name |
|---|---|
| 01 (0x01) | Read Coils |
| 02 (0x02) | Read Discrete Inputs |
| 03 (0x03) | Read Holding Registers |
| 04 (0x04) | Read Input Registers |
| 05 (0x05) | Write Single Coil |
| 06 (0x06) | Write Single Register (a holding register) |

One READ per table, one WRITE per writable table. Read-only tables have no write code. The spec
gives no reason for the numbering order, so treat the codes as fixed labels, like HTTP 404.

## Error replies (spec 4.1)

An exception reply sets the top bit, so the code is exactly 0x80 higher. 0x83 means "your 0x03
failed".
