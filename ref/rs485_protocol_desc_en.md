# Shanghai Lingkong Technology — Motor RS485 Communication Protocol

**Version:** V2.36

---

## Table of Contents

- Disclaimer
- RS485 Bus Parameters
- Single-Motor Commands
  1. Read motor status 1 and error flags
  2. Clear motor error flags
  3. Read motor status 2
  4. Read motor status 3
  5. Motor off
  6. Motor run
  7. Motor stop
  8. Brake state control / read
  9. Open-loop control (MS motors only)
  10. Torque closed-loop control (MF/MH/MG motors only)
  11. Speed closed-loop control
  12. Multi-turn position closed-loop control 1
  13. Multi-turn position closed-loop control 2
  14. Single-turn position closed-loop control 1
  15. Single-turn position closed-loop control 2
  16. Incremental position closed-loop control 1
  17. Incremental position closed-loop control 2
  18. Read control parameters
  19. Write control parameters
  20. Read encoder
  21. Set current position as motor zero (write to ROM)
  22. Read multi-turn angle
  23. Read single-turn angle
  24. Set current position as zero (write to RAM)

---

## Disclaimer

Thank you for purchasing the integrated motor-drive control system from Shanghai Lingkong Technology Co., Ltd. Before use, please read this disclaimer carefully. Once you use the product, you are deemed to have acknowledged and accepted all of its content. Strictly observe the product manual, control protocol, and the relevant laws, regulations, policies, and guidelines when installing and using the product. While using the product, the user undertakes responsibility for their own actions and all consequences arising from them. Lingkong Technology assumes no legal responsibility for any losses caused by the user's improper use, installation, or modification.

"Lingkong Technology" is a trademark of Shanghai Lingkong Technology Co., Ltd. and its affiliates. The product names and brands referred to in this document are trademarks or registered trademarks of their respective companies.

This product and its manual are copyrighted by Shanghai Lingkong Technology Co., Ltd. They may not be reproduced or reprinted in any form without permission. The right of final interpretation of this disclaimer belongs to the company.

---

## RS485 Bus Parameters

- **Bus interface:** RS485
- **Baud rate (normal mode, single-motor commands):**
  - 9600 bps
  - 19200 bps
  - 38400 bps
  - 57600 bps
  - 115200 bps (default)
  - 230400 bps
  - 460800 bps
  - 1 Mbps
  - 2 Mbps
  - 4 Mbps
- **Baud rate (broadcast mode, multi-motor commands):**
  - 1 Mbps
  - 2 Mbps
  - 4 Mbps
- **Data bits:** 8
- **Parity:** None
- **Stop bit:** 1

---

## Single-Motor Commands

Up to 32 drives may be attached to the same bus (depending on bus loading). To prevent bus collisions, each drive must be assigned a unique ID in the range 1–32.

The host sends a single-motor command frame on the bus. The motor with the matching ID executes the command on receipt and, within a short time (≤ 0.25 ms), sends a reply frame with the same ID back to the host.

The command and reply frames have the same format: **frame command + frame data (optional)**.

| Field | Length (bytes) | Description |
| --- | --- | --- |
| **Frame header** | 1 | Frame header identifier, `0x3E` |
| **Command** | 1 | `CMD` |
| **ID** | 1 | 1–32, motor ID |
| **Data length** | 1 | Length of the data appended to the frame command (depends on command) |
| **Frame command checksum** | 1 | `CMD_SUM`: sum of all frame-command bytes; keep low 8 bits, discard high bits |
| **Data** | 0–100 | Data appended to the frame command |
| **Frame data checksum** | 0 or 1 | `DATA_SUM`: sum of all frame-data bytes; keep low 8 bits, discard high bits |

---

### 1. Read motor status 1 and error flags

Reads the motor's current temperature, voltage, and error-status flags.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9A` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** The motor replies to the host. The reply data contains:

1. `temperature` — motor temperature (`int8_t`, 1 °C/LSB)
2. `voltage` — bus voltage (`int16_t`, 0.01 V/LSB)
3. `current` — bus current (`int16_t`, 0.01 A/LSB)
4. `motorState` — motor state (`uint8_t`; each bit represents a distinct motor state)
5. `errorState` — error flags (`uint8_t`; each bit represents a distinct error state)

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9A` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (8 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Motor temperature | `*(uint8_t *)(&temperature)` |
| `DATA[1]` | Bus voltage low byte | `*(uint8_t *)(&voltage)` |
| `DATA[2]` | Bus voltage high byte | `*((uint8_t *)(&voltage)+1)` |
| `DATA[3]` | Bus current low byte | `*(uint8_t *)(&current)` |
| `DATA[4]` | Bus current high byte | `*((uint8_t *)(&current)+1)` |
| `DATA[5]` | Motor state | `motorState` |
| `DATA[6]` | Error state | `errorState` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[6]` |

**Notes:**

1. `motorState = 0x00` → motor is on; `motorState = 0x10` → motor is off.
2. `errorState` bits:

| Bit | Meaning | `0` | `1` |
| --- | --- | --- | --- |
| 0 | Low-voltage state | Normal | Low-voltage protection |
| 1 | High-voltage state | Normal | High-voltage protection |
| 2 | Drive temperature state | Normal | Drive over-temperature |
| 3 | Motor temperature state | Normal | Motor over-temperature |
| 4 | Motor current state | Normal | Motor over-current |
| 5 | Motor short-circuit state | Normal | Motor short circuit |
| 6 | Stall state | Normal | Motor stalled |
| 7 | Input-signal state | Normal | Input signal lost / timed out |

---

### 2. Clear motor error flags

Clears the motor's current error state. The motor returns a reply on receipt.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9B` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Same data layout as **Read motor status 1 and error flags** (only `CMD[1]` differs — here `0x9B`).

**Notes:**

1. The error flags cannot be cleared while the motor state has not yet returned to normal.

---

### 3. Read motor status 2

Reads the motor's temperature, torque current (`iq` for MF/MG) or output power (`power` for MS), speed, and encoder position.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9C` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:**

1. `temperature` — motor temperature (`int8_t`, 1 °C/LSB)
2. `iq` for MF/MG, or `power` for MS (`int16_t`).
   - MG: `iq` resolution = 66/4096 A/LSB
   - MF: `iq` resolution = 33/4096 A/LSB
   - MS: `power` range −1000 to 1000
3. `speed` — motor speed (`int16_t`, 1 dps/LSB)
4. `encoder` — encoder value (`uint16_t`)
   - 14-bit encoder: 0–16383
   - 15-bit encoder: 0–32767
   - 16-bit encoder: 0–65535

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9C` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (8 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Motor temperature | `*(uint8_t *)(&temperature)` |
| `DATA[1]` | Torque current low byte (or output power low byte for MS) | `*(uint8_t *)(&iq)` / `*(uint8_t *)(&power)` |
| `DATA[2]` | Torque current high byte (or output power high byte for MS) | `*((uint8_t *)(&iq)+1)` / `*((uint8_t *)(&power)+1)` |
| `DATA[3]` | Motor speed low byte | `*(uint8_t *)(&speed)` |
| `DATA[4]` | Motor speed high byte | `*((uint8_t *)(&speed)+1)` |
| `DATA[5]` | Encoder position low byte | `*(uint8_t *)(&encoder)` |
| `DATA[6]` | Encoder position high byte | `*((uint8_t *)(&encoder)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[6]` |

---

### 4. Read motor status 3

MS motors do not sample phase currents, so this command has no effect on MS motors.

Reads the motor's temperature and three-phase current data.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9D` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply (13 bytes):**

1. `temperature` — motor temperature (`int8_t`, 1 °C/LSB)
2. `iA`, `iB`, `iC` — phase currents (`int16_t`)
   - MG resolution: 66/4096 A/LSB
   - MF resolution: 33/4096 A/LSB

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x9D` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (8 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[5]` | Motor temperature | `*(uint8_t *)(&temperature)` |
| `DATA[6]` | Phase A current low byte | `*(uint8_t *)(&iA)` |
| `DATA[7]` | Phase A current high byte | `*((uint8_t *)(&iA)+1)` |
| `DATA[8]` | Phase B current low byte | `*(uint8_t *)(&iB)` |
| `DATA[9]` | Phase B current high byte | `*((uint8_t *)(&iB)+1)` |
| `DATA[10]` | Phase C current low byte | `*(uint8_t *)(&iC)` |
| `DATA[11]` | Phase C current high byte | `*((uint8_t *)(&iC)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[6]` |

---

### 5. Motor off

Switches the motor from the on state (the default after power-up) to the off state. The LED changes from solid on to slow blink. While off, the motor still replies to commands but does not perform any motion.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x80` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Same as the host frame.

---

### 6. Motor run

Switches the motor from the off state to the on state. The LED changes from slow blink to solid on. Subsequent control commands will then drive the motor.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x88` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Same as the host frame.

---

### 7. Motor stop

Stops the motor without clearing its run state. A subsequent control command will resume motor motion.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x81` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Same as the host frame.

---

### 8. Brake state control and read

Controls engagement/release of the brake or reads the current brake state.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x8C` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x01` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |
| `DATA[0]` | Brake control / read byte | `0x00`: brake de-energized, brake engaged<br>`0x01`: brake energized, brake released<br>`0x10`: read brake state |
| `DATA_SUM` | Data checksum | `DATA[0]` |

**Drive reply (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x8C` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x01` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |
| `DATA[0]` | Brake state byte | `0x00`: brake de-energized, brake engaged<br>`0x01`: brake energized, brake released |
| `DATA_SUM` | Data checksum | `DATA[0]` |

---

### 9. Open-loop control (MS motors only)

Sets the open-loop voltage applied to the motor. The control value `powerControl` is `int16_t` in the range −850 to 850 (motor current and torque vary by motor).

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA0` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x02` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (3 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Open-loop control low byte | `*(uint8_t *)(&powerControl)` |
| `DATA[1]` | Open-loop control high byte | `*((uint8_t *)(&powerControl)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[1]` |

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA0`).

---

### 10. Torque closed-loop control (MF / MH / MG motors only)

Sets the motor's torque-current output. The control value `iqControl` is `int16_t` in the range −2048 to 2048.

- For MF motors, this corresponds to a torque-current range of −16.5 A to 16.5 A.
- For MG motors, the torque-current range is −33 A to 33 A.

The bus current and the actual motor torque vary by motor.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA1` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x02` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (3 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Torque current control low byte | `*(uint8_t *)(&iqControl)` |
| `DATA[1]` | Torque current control high byte | `*((uint8_t *)(&iqControl)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[1]` |

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA1`).

---

### 11. Speed closed-loop control

Sets the motor speed. The control value `speedControl` is `int32_t`, with units 0.01 dps/LSB. This command has two lengths; the data-length-6 form additionally carries a torque limit.

**Speed control 1**

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA2` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x04` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (5 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Motor speed low byte | `*(uint8_t *)(&speedControl)` |
| `DATA[1]` | Motor speed | `*((uint8_t *)(&speedControl)+1)` |
| `DATA[2]` | Motor speed | `*((uint8_t *)(&speedControl)+2)` |
| `DATA[3]` | Motor speed high byte | `*((uint8_t *)(&speedControl)+3)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[3]` |

**Speed control 2 (with torque limit)**

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA2` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x06` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (7 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Motor speed low byte | `*(uint8_t *)(&speedControl)` |
| `DATA[1]` | Motor speed | `*((uint8_t *)(&speedControl)+1)` |
| `DATA[2]` | Motor speed | `*((uint8_t *)(&speedControl)+2)` |
| `DATA[3]` | Motor speed high byte | `*((uint8_t *)(&speedControl)+3)` |
| `DATA[4]` | Torque current limit low byte | `*(uint8_t *)(&iqControl)` |
| `DATA[5]` | Torque current limit high byte | `*((uint8_t *)(&iqControl)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[5]` |

**Notes:**

1. `speedControl` is bounded by the upper-computer **Max Speed** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA2`).

---

### 12. Multi-turn position closed-loop control 1

Sets the motor's multi-turn position. The control value `angleControl` is `int64_t`, with units 0.01 deg/LSB (so 36000 represents 360°). Direction is determined by the sign of the difference between the target and current position.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA3` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x08` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (9 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Position control byte 1 (low) | `*(uint8_t *)(&angleControl)` |
| `DATA[1]` | Position control byte 2 | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[2]` | Position control byte 3 | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[3]` | Position control byte 4 | `*((uint8_t *)(&angleControl)+3)` |
| `DATA[4]` | Position control byte 5 | `*((uint8_t *)(&angleControl)+4)` |
| `DATA[5]` | Position control byte 6 | `*((uint8_t *)(&angleControl)+5)` |
| `DATA[6]` | Position control byte 7 | `*((uint8_t *)(&angleControl)+6)` |
| `DATA[7]` | Position control byte 8 (high) | `*((uint8_t *)(&angleControl)+7)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[7]` |

**Notes:**

1. `angleControl` is bounded by the upper-computer **Max Angle** value.
2. Maximum speed is bounded by the upper-computer **Max Speed** value.
3. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
4. For MF/MH/MG motors, the maximum torque current is bounded by the upper-computer **Max Torque Current** value; for MS motors, the maximum power is bounded by the upper-computer **Max Power** value.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA3`).

---

### 13. Multi-turn position closed-loop control 2

Sets the motor's multi-turn position with a speed cap.

1. `angleControl` (`int64_t`, 0.01 deg/LSB; 36000 = 360°) determines target position; direction follows the sign of the target/current delta.
2. `maxSpeed` (`uint32_t`, 0.01 dps/LSB; 36000 = 360 dps) caps the maximum motor speed.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA4` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x0C` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (13 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Position control byte 1 (low) | `*(uint8_t *)(&angleControl)` |
| `DATA[1]` | Position control byte 2 | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[2]` | Position control byte 3 | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[3]` | Position control byte 4 | `*((uint8_t *)(&angleControl)+3)` |
| `DATA[4]` | Position control byte 5 | `*((uint8_t *)(&angleControl)+4)` |
| `DATA[5]` | Position control byte 6 | `*((uint8_t *)(&angleControl)+5)` |
| `DATA[6]` | Position control byte 7 | `*((uint8_t *)(&angleControl)+6)` |
| `DATA[7]` | Position control byte 8 (high) | `*((uint8_t *)(&angleControl)+7)` |
| `DATA[8]` | Speed limit byte 1 (low) | `*(uint8_t *)(&maxSpeed)` |
| `DATA[9]` | Speed limit byte 2 | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA[10]` | Speed limit byte 3 | `*((uint8_t *)(&maxSpeed)+2)` |
| `DATA[11]` | Speed limit byte 4 (high) | `*((uint8_t *)(&maxSpeed)+3)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[11]` |

**Notes:**

1. `angleControl` is bounded by the upper-computer **Max Angle** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
3. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA4`).

---

### 14. Single-turn position closed-loop control 1

Sets the motor's single-turn position.

1. `spinDirection` (`uint8_t`) — `0x00`: clockwise; `0x01`: counterclockwise.
2. `angleControl` (`uint32_t`, but only 3 bytes used; unit 0.01 deg/LSB).
   - Direct-drive motors: 0–35999.
   - Geared motors: 0 – (36000 × gear ratio − 1).

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA5` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x04` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (5 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Spin direction byte | `spinDirection` |
| `DATA[1]` | Position control byte 1 | `*(uint8_t *)(&angleControl)` |
| `DATA[2]` | Position control byte 2 | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[3]` | Position control byte 3 | `*((uint8_t *)(&angleControl)+2)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[3]` |

**Notes:**

1. Maximum speed is bounded by the upper-computer **Max Speed** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
3. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA5`).

---

### 15. Single-turn position closed-loop control 2

Same as 14 but with an explicit speed cap.

1. `spinDirection` (`uint8_t`): `0x00` clockwise; `0x01` counterclockwise.
2. `angleControl` (`uint32_t`, 3 bytes used; 0.01 deg/LSB).
3. `maxSpeed` (`uint32_t`, 0.01 dps/LSB; 36000 = 360 dps).

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA6` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x08` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (9 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Spin direction byte | `spinDirection` |
| `DATA[1]` | Position control byte 1 | `*(uint8_t *)(&angleControl)` |
| `DATA[2]` | Position control byte 2 | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[3]` | Position control byte 3 | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[4]` | Speed limit byte 1 (low) | `*(uint8_t *)(&maxSpeed)` |
| `DATA[5]` | Speed limit byte 2 | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA[6]` | Speed limit byte 3 | `*((uint8_t *)(&maxSpeed)+2)` |
| `DATA[7]` | Speed limit byte 4 (high) | `*((uint8_t *)(&maxSpeed)+3)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[7]` |

**Notes:**

1. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
2. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA6`).

---

### 16. Incremental position closed-loop control 1

Sets the motor's incremental position.

`angleIncrement` (`int32_t`, 0.01 deg/LSB; 36000 = 360°). Direction is determined by the sign.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA7` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x04` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (5 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Incremental position control byte 1 (low) | `*(uint8_t *)(&angleIncrement)` |
| `DATA[1]` | Incremental position control byte 2 | `*((uint8_t *)(&angleIncrement)+1)` |
| `DATA[2]` | Incremental position control byte 3 | `*((uint8_t *)(&angleIncrement)+2)` |
| `DATA[3]` | Incremental position control byte 4 (high) | `*((uint8_t *)(&angleIncrement)+3)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[3]` |

**Notes:**

1. Maximum speed is bounded by the upper-computer **Max Speed** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
3. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA7`).

---

### 17. Incremental position closed-loop control 2

Same as 16 but with an explicit speed cap.

1. `angleIncrement` (`int32_t`, 0.01 deg/LSB; 36000 = 360°). Direction determined by sign.
2. `maxSpeed` (`uint32_t`, 0.01 dps/LSB; 36000 = 360 dps).

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xA8` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x08` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (9 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Incremental position control byte 1 (low) | `*(uint8_t *)(&angleIncrement)` |
| `DATA[1]` | Incremental position control byte 2 | `*((uint8_t *)(&angleIncrement)+1)` |
| `DATA[2]` | Incremental position control byte 3 | `*((uint8_t *)(&angleIncrement)+2)` |
| `DATA[3]` | Incremental position control byte 4 (high) | `*((uint8_t *)(&angleIncrement)+3)` |
| `DATA[4]` | Speed limit byte 1 | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA[5]` | Speed limit byte 2 | `*((uint8_t *)(&maxSpeed)+2)` |
| `DATA[6]` | Speed limit byte 3 (high) | `*((uint8_t *)(&maxSpeed)+3)` |
| `DATA[7]` | Speed limit byte 4 | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[7]` |

> **Note:** the byte mapping in the original document for this command is inconsistent (re-uses `+1` and skips `+0`). It is reproduced verbatim — verify against firmware before use.

**Notes:**

1. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
2. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `CMD[1]` differs — here `0xA8`).

---

### 18. Read control parameters

Reads a control parameter from the motor. The parameter to read is selected by `controlParamID`. See the **Motor Control Parameter Table** below.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xC0` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (8 bytes incl. checksum):**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Parameter ID | `controlParamID` |
| `DATA[1]` | Parameter byte 1 | `0x00` |
| `DATA[2]` | Parameter byte 2 | `0x00` |
| `DATA[3]` | Parameter byte 3 | `0x00` |
| `DATA[4]` | Parameter byte 4 | `0x00` |
| `DATA[5]` | Parameter byte 5 | `0x00` |
| `DATA[6]` | Parameter byte 6 | `0x00` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[6]` |

**Drive reply:** The reply data contains the read parameter value. See the **Motor Control Parameter Table**.

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xC0` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (8 bytes incl. checksum):**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Parameter ID (`controlParamID`) |
| `DATA[1]`–`DATA[6]` | Control parameter bytes |
| `DATA_SUM` | Sum of `DATA[0]`–`DATA[6]` |

---

### 19. Write control parameters

Writes a control parameter into RAM. Effective immediately, but lost on power-down. Parameter ID and content come from the **Motor Control Parameter Table**.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xC1` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (8 bytes incl. checksum):**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Parameter ID (`controlParamID`) |
| `DATA[1]`–`DATA[6]` | Control parameter bytes |
| `DATA_SUM` | Sum of `DATA[0]`–`DATA[6]` |

**Drive reply:** The reply contains the parameter value after the write. See the **Motor Control Parameter Table**.

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0xC1` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (8 bytes incl. checksum):**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Parameter ID (`controlParamID`) |
| `DATA[1]`–`DATA[6]` | Control parameter bytes |
| `DATA_SUM` | Sum of `DATA[0]`–`DATA[6]` |

#### Motor Control Parameter Table

**Position-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x0A` |
| `DATA[1]` | Position-loop Kp bits 7:0 |
| `DATA[2]` | Position-loop Kp bits 15:8 |
| `DATA[3]` | Position-loop Ki bits 7:0 |
| `DATA[4]` | Position-loop Ki bits 15:8 |
| `DATA[5]` | Position-loop Kd bits 7:0 |
| `DATA[6]` | Position-loop Kd bits 15:8 |

**Speed-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x0B` |
| `DATA[1]` | Speed-loop Kp bits 7:0 |
| `DATA[2]` | Speed-loop Kp bits 15:8 |
| `DATA[3]` | Speed-loop Ki bits 7:0 |
| `DATA[4]` | Speed-loop Ki bits 15:8 |
| `DATA[5]` | Speed-loop Kd bits 7:0 |
| `DATA[6]` | Speed-loop Kd bits 15:8 |

**Current-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x0C` |
| `DATA[1]` | Current-loop Kp bits 7:0 |
| `DATA[2]` | Current-loop Kp bits 15:8 |
| `DATA[3]` | Current-loop Ki bits 7:0 |
| `DATA[4]` | Current-loop Ki bits 15:8 |
| `DATA[5]` | Current-loop Kd bits 7:0 |
| `DATA[6]` | Current-loop Kd bits 15:8 |

**Torque limit** — type `int16`, range 0–850 (MS) or 0–2000 (MF, MHF, MG)

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x1E` |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | Torque limit bits 7:0 |
| `DATA[4]` | Torque limit bits 15:8 |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |

**Speed limit** — type `int32`, range 0–600000, unit 0.01 dps

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x20` |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | Speed limit bits 7:0 |
| `DATA[4]` | Speed limit bits 15:8 |
| `DATA[5]` | Speed limit bits 23:16 |
| `DATA[6]` | Speed limit bits 31:24 |

**Angle limit** — type `int32`, range 0 – (2³¹ − 1), unit 0.01 deg

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x22` |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | Angle limit bits 7:0 |
| `DATA[4]` | Angle limit bits 15:8 |
| `DATA[5]` | Angle limit bits 23:16 |
| `DATA[6]` | Angle limit bits 31:24 |

**Current ramp** — type `int32`, range 0–30000

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x24` |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | Current ramp bits 7:0 |
| `DATA[4]` | Current ramp bits 15:8 |
| `DATA[5]` | Current ramp bits 23:16 |
| `DATA[6]` | Current ramp bits 31:24 |

**Speed ramp** — type `int32`, range 0–600000, unit 1 dps/s

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x26` |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | Speed ramp bits 7:0 |
| `DATA[4]` | Speed ramp bits 15:8 |
| `DATA[5]` | Speed ramp bits 23:16 |
| `DATA[6]` | Speed ramp bits 31:24 |

---

### 20. Read encoder

Reads the current encoder position.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x90` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (5 bytes incl. checksum):**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Encoder data type — `0`: encoder data; `1`: raw encoder data |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | `0x00` |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |
| `DATA_SUM` | Sum of `DATA[0]`–`DATA[6]` |

**Drive reply:**

1. Encoder data type — `DATA[0] = 0`: encoder data (zero offset removed); `DATA[0] = 1`: raw encoder data (zero offset not removed).
2. Encoder value (`uint32`).

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x90` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (7 bytes incl. checksum):**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Encoder data type — `0`: encoder data; `1`: raw encoder data |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | Encoder byte 1 — `encoder` bits 7:0 |
| `DATA[4]` | Encoder byte 2 — `encoder` bits 15:8 |
| `DATA[5]` | Encoder byte 3 — `encoder` bits 23:16 |
| `DATA[6]` | Encoder byte 4 — `encoder` bits 31:24 |
| `DATA_SUM` | Sum of `DATA[0]`–`DATA[6]` |

**Notes:**

1. 14-bit encoder: 0–16383; 15-bit: 0–32767; 18-bit: 0–262143.

---

### 21. Set current position as motor zero (write to ROM)

Sets the encoder's current raw value at this position as the motor's power-on zero point.

> **Caution:** This command writes the zero point to the drive's flash. Repeated writes will affect the chip's lifespan; do not call this frequently.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x19` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Contains the current raw encoder zero value `encoderZero`.

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x19` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x02` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (3 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Zero raw encoder low byte | `*(uint8_t *)(&encoderZero)` |
| `DATA[1]` | Zero raw encoder high byte | `*((uint8_t *)(&encoderZero)+1)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[1]` |

---

### 22. Read multi-turn angle

Reads the motor's current multi-turn absolute angle.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x92` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Contains `motorAngle` (`int64_t`, 0.01°/LSB). Positive values are clockwise accumulated angle; negative values are counterclockwise.

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x92` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x08` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (9 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Angle byte 1 (low) | `*(uint8_t *)(&motorAngle)` |
| `DATA[1]` | Angle byte 2 | `*((uint8_t *)(&motorAngle)+1)` |
| `DATA[2]` | Angle byte 3 | `*((uint8_t *)(&motorAngle)+2)` |
| `DATA[3]` | Angle byte 4 | `*((uint8_t *)(&motorAngle)+3)` |
| `DATA[4]` | Angle byte 5 | `*((uint8_t *)(&motorAngle)+4)` |
| `DATA[5]` | Angle byte 6 | `*((uint8_t *)(&motorAngle)+5)` |
| `DATA[6]` | Angle byte 7 | `*((uint8_t *)(&motorAngle)+6)` |
| `DATA[7]` | Angle byte 8 (high) | `*((uint8_t *)(&motorAngle)+6)` *(verbatim from source — likely a typo for `+7`)* |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[7]` |

---

### 23. Read single-turn angle

Reads the motor's current single-turn absolute angle.

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x94` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x00` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Drive reply:** Contains `circleAngle` (`uint32_t`, 0.01°/LSB; range 0 to 36000−1). Origin is the encoder's zero point; increases clockwise; rolls back to 0 when the zero point is reached again.

**Reply frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x94` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x04` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Reply frame data (5 bytes incl. checksum):**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Single-turn angle byte 1 (low) | `*(uint8_t *)(&circleAngle)` |
| `DATA[1]` | Single-turn angle byte 2 | `*((uint8_t *)(&circleAngle)+1)` |
| `DATA[2]` | Single-turn angle byte 3 | `*((uint8_t *)(&circleAngle)+2)` |
| `DATA[3]` | Single-turn angle byte 4 (high) | `*((uint8_t *)(&circleAngle)+3)` |
| `DATA_SUM` | Data checksum | Sum of `DATA[0]`–`DATA[3]` |

---

### 24. Set current position as zero (write to RAM)

Sets the motor's current position as the multi-turn zero point. The zero point is written to RAM only (temporary; lost on power-down).

**Frame command (5 bytes incl. checksum):**

| Byte | Value | Description |
| --- | --- | --- |
| `CMD[0]` | `0x3E` | Frame header |
| `CMD[1]` | `0x95` | Command |
| `CMD[2]` | `0x01`–`0x20` | ID |
| `CMD[3]` | `0x07` | Data length |
| `CMD_SUM` | — | Sum of `CMD[0]`–`CMD[3]` |

**Frame data (8 bytes incl. checksum):**

| Byte | Value |
| --- | --- |
| `DATA[0]` | `0x00` |
| `DATA[1]` | `0x00` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | `0x00` |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |
| `DATA_SUM` | Data checksum (sum of `DATA[0]`–`DATA[3]` per source — likely should be `DATA[0]`–`DATA[6]`) |

**Drive reply (8 bytes):** Same as the host frame.
