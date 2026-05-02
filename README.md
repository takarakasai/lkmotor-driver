# lkmotor-rs

Rust driver for the **LKMTech V3 servo motor family** — covers MG (e.g.
MG4005, MG5010, MG8016), MS, and RMD-X series, all of which share the same
V3 RS485 protocol.

The workspace is split in two:

| Crate              | Purpose                                                                                | `no_std` |
| ------------------ | -------------------------------------------------------------------------------------- | -------- |
| `lkmotor-protocol` | Pure protocol layer — frame encode/decode, command codes, response parsers.            | yes      |
| `lkmotor-driver`   | Synchronous RS485 driver wrapping `serialport` for Linux/Windows/macOS USB-RS485.      | no       |

The protocol crate performs no I/O and no allocation, so it can be reused on
embedded targets (STM32, RP2040, etc.) by pairing it with whatever serial HAL
the project uses.

## Wire format (V3 RS485, single-motor command)

```
| 0x3E | cmd | id | len | hdr_sum | data[..len] | data_sum |
   1     1    1     1       1          N             0 or 1
```

- `hdr_sum  = (0x3E + cmd + id + len) & 0xFF`
- `data_sum = (sum of data bytes)     & 0xFF`  (omitted when `len == 0`)

Command codes follow the LK-Tech V3 RS485 protocol — see the table in
[`lkmotor-protocol/src/command.rs`](crates/lkmotor-protocol/src/command.rs).

## Quick start

```rust
use std::time::Duration;
use lkmotor_driver::{Rs485Driver, MotorId};

let mut motor = Rs485Driver::open("/dev/ttyUSB0", 115_200, Duration::from_millis(100))?;
let id = MotorId::new(1).unwrap();

let s = motor.read_state2(id)?;
println!("speed = {} deg/s, current ≈ {:.2} A", s.speed_deg_per_s, s.current_amps());

motor.speed_control(id, 36_000)?;       // 360 deg/s
std::thread::sleep(Duration::from_secs(1));
motor.motor_stop(id)?;
```

CLI probe:

```bash
cargo run -p lkmotor-driver --example probe -- --device /dev/ttyUSB0 --baud 115200 --id 1
```

## Status

- [x] Frame encode/decode + checksums (with unit tests)
- [x] Common command builders (motor on/off, speed, position, state reads)
- [x] State 1 / State 2 response parsers
- [x] Sync RS485 driver with timeout-based receive loop
- [ ] `MotorModel` enum + per-model scaling tables (MG4005, MG5010, MG8016, RMD-X6, …)
- [ ] PID read/write helpers
- [ ] Multi-turn angle / encoder-zero helpers
- [ ] V3-over-CAN transport (same protocol, different envelope)
- [ ] async runtime adapter (tokio)
- [ ] Bus broadcast / multi-drop convenience layer
- [ ] Hardware soak test against real motors

Verify command codes and payload layouts against your firmware manual before
deploying — older revisions occasionally renumber commands, and per-model
scaling (gear ratio, torque-per-LSB, encoder bits) varies.

## License

Copyright 2026 Takara Kasai

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or
<http://www.apache.org/licenses/LICENSE-2.0>).
