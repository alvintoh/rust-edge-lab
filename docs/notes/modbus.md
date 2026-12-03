# Modbus notes

Source: MODBUS Application Protocol Specification V1.1b3 (2012),
<https://www.modbus.org/file/secure/modbusprotocolspecification.pdf>

## What a register is

A REGISTER is a numbered slot inside a device that holds one piece of information: a reading
(panel voltage) or a setting (charge limit). The number is its ADDRESS; the value inside changes.
The device's firmware defines it, not a separate chip: a firmware update can move panel voltage
from `0x3100` to `0x3200` without touching hardware. (A CPU's "registers" ARE hardware cells;
Modbus only borrowed the word.)

Analogy: the device is an office building with numbered mailboxes (registers). The port is the
front door, Modbus is how you ask for a mailbox, and the register map is the directory.

## The layers: PLC, SCADA, Modbus

Bottom (physical) to top (people). Industry calls this the Purdue model, levels 0-3.

```
 ┌─────────────────────────────────────────────────────────────┐
 │ L3  PEOPLE                                                  │
 │     dashboards · alarms · history logs · reports            │
 └──────────────────────────────▲──────────────────────────────┘
                                │ shows 12.63 V
 ┌──────────────────────────────┴──────────────────────────────┐
 │ L2  SCADA / HMI  (supervisory software)                     │
 │     asks every device for values, decodes, displays         │
 │     ► the course's Rust reader is a tiny one of these       │
 │       uses m4-regmap: 0x3100 = pv_voltage, ÷100, V          │
 └──────────────────────────────▲──────────────────────────────┘
          question: "0x04, register 0x3100"  │  answer: 1263
 ┌──────────────────────────────┴──────────────────────────────┐
 │ ROAD  port + cable (stores nothing)                         │
 │     RS-485 (Modbus RTU)  or  Ethernet (Modbus TCP, 502)     │
 │     LANGUAGE on the road = Modbus                           │
 └──────────────────────────────▲──────────────────────────────┘
                                │
 ┌──────────────────────────────┴──────────────────────────────┐
 │ L1  CONTROLLER  (PLC or charge controller)                  │
 │     runs logic, keeps values in numbered REGISTERS:         │
 │       0x3100  [ 1263 ]   pv_voltage     (input register)    │
 │       0x3101  [  350 ]   pv_current     (input register)    │
 │       0x9000  [    1 ]   battery type   (holding register)  │
 └──────────────────────────────▲──────────────────────────────┘
                                │ measures
 ┌──────────────────────────────┴──────────────────────────────┐
 │ L0  FIELD DEVICES                                           │
 │     sensors (volts, amps, °C) · actuators (relays, valves)  │
 └─────────────────────────────────────────────────────────────┘
```

(`0x3101` and `0x9000` values are illustrative.)

| # | Piece | What it is | In this course |
|---|---|---|---|
| 1 | Sensor / actuator | measures or switches something physical | panel voltage sensor |
| 2 | PLC / controller | small computer: reads sensors, runs logic, stores registers | the charge controller |
| 3 | Register | numbered slot holding one value | `0x3100` = pv_voltage |
| 4 | Register map | address → name, scale, unit (from the manual) | `m4-regmap` |
| 5 | Port + cable | the road; stores nothing | RS-485, USB-to-RS485 adapter |
| 6 | Modbus | the request/answer language on that road | function code `0x04` |
| 7 | SCADA / HMI | software that asks, decodes, displays, alarms | the Rust reader |

One reading end to end: the sensor measures 12.63 V → the controller stores `1263` in register
`0x3100` → the reader sends `0x04` for `0x3100` over RS-485 → gets `1263` → the register map
says divisor 100, unit V → `decode` gives 12.63 V.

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
