# mg4005-rs

Rust driver for the LKMTech (MyActuator) **MG4005 servo motor over RS485**.

The workspace is split in two:

| Crate              | Purpose                                                                        | `no_std` |
| ------------------ | ------------------------------------------------------------------------------ | -------- |
| `mg4005-protocol`  | Pure protocol layer — frame encode/decode, command codes, response parsers.    | yes      |
| `mg4005`           | Synchronous driver wrapping `serialport` for Linux/Windows/macOS USB-RS485.    | no       |

The protocol crate performs no I/O and no allocation, so it can be reused on
embedded targets (STM32, RP2040, etc.) by pairing it with whatever serial HAL
the project uses.

## Wire format

Single-motor command frame:

```
| 0x3E | cmd | id | len | hdr_sum | data[..len] | data_sum |
   1     1    1     1       1          N             0 or 1
```

- `hdr_sum  = (0x3E + cmd + id + len)         & 0xFF`
- `data_sum = (sum of data bytes)             & 0xFF`  (omitted when `len == 0`)

Command codes follow the LK-Tech V3 RS485 protocol — see the table in
[`mg4005-protocol/src/command.rs`](crates/mg4005-protocol/src/command.rs).

## Quick start

```rust
use std::time::Duration;
use mg4005::{Mg4005, MotorId};

let mut motor = Mg4005::open("/dev/ttyUSB0", 115_200, Duration::from_millis(100))?;
let id = MotorId::new(1).unwrap();

let s = motor.read_state2(id)?;
println!("speed = {} deg/s, current ≈ {:.2} A", s.speed_deg_per_s, s.current_amps());

motor.speed_control(id, 36_000)?;       // 360 deg/s
std::thread::sleep(Duration::from_secs(1));
motor.motor_stop(id)?;
```

CLI probe:

```bash
cargo run -p mg4005 --example probe -- --device /dev/ttyUSB0 --baud 115200 --id 1
```

## Status

- [x] Frame encode/decode + checksums (with unit tests)
- [x] Common command builders (motor on/off, speed, position, state reads)
- [x] State 1 / State 2 response parsers
- [x] Sync driver with timeout-based receive loop
- [ ] PID read/write helpers
- [ ] Multi-turn angle / encoder helpers
- [ ] async runtime adapter (tokio)
- [ ] Bus broadcast / multi-drop convenience layer
- [ ] Hardware soak test against a real MG4005

Verify command codes and payload layouts against your firmware manual before
deploying — older revisions occasionally renumber commands.

## License

MIT OR Apache-2.0
