# Shanghai Lingkong Technology — Motor CAN Bus Communication Protocol

**Version:** V2.36

---

## Table of Contents

- Disclaimer
- CAN Bus Parameters
- Single-Motor Commands
  1. Read motor status 1 and error flags
  2. Clear motor error flags
  3. Read motor status 2
  4. Read motor status 3
  5. Motor off
  6. Motor run
  7. Motor stop
  8. Brake control and state read
  9. Open-loop control (MS motors only; no effect on others)
  10. Torque closed-loop control (MF / MH / MG motors only)
  11. Speed closed-loop control
  12. Multi-turn position closed-loop control 1
  13. Multi-turn position closed-loop control 2
  14. Single-turn position closed-loop control 1
  15. Single-turn position closed-loop control 2
  16. Incremental position closed-loop control 1
  17. Incremental position closed-loop control 2
  18. Read control parameters
  19. Write control parameters
  20. Read motor encoder data
  21. Calibrate encoder
  22. Set current position as motor zero (write to ROM, persistent)
  23. Read multi-turn angle
  24. Read single-turn angle
  25. Set current position as zero (write to RAM)
  26. Read setting parameters
  27. Write setting parameters
  28. Save setting parameters
  29. Motor restart

---

## Disclaimer

Thank you for purchasing the integrated motor-drive control system from Shanghai Lingkong Technology Co., Ltd. Before use, please read this disclaimer carefully. Once you use the product, you are deemed to have acknowledged and accepted all of its content. Strictly observe the product manual, control protocol, and the relevant laws, regulations, policies, and guidelines when installing and using the product. While using the product, the user undertakes responsibility for their own actions and all consequences arising from them. Lingkong Technology assumes no legal responsibility for any losses caused by the user's improper use, installation, or modification.

"Lingkong Technology" is a trademark of Shanghai Lingkong Technology Co., Ltd. and its affiliates. The product names and brands referred to in this document are trademarks or registered trademarks of their respective companies.

This product and its manual are copyrighted by Shanghai Lingkong Technology Co., Ltd. They may not be reproduced or reprinted in any form without permission. The right of final interpretation of this disclaimer belongs to the company.

---

## CAN Bus Parameters

- **Bus interface:** CAN
- **Baud rate (normal mode, single-motor commands):**
  - 1 Mbps (default)
  - 500 kbps
  - 250 kbps
  - 125 kbps
  - 100 kbps
- **Baud rate (broadcast mode, multi-motor commands):**
  - 1 Mbps
  - 500 kbps

---

## Single-Motor Commands

Up to 32 drives may be attached to the same bus (depending on bus loading). To prevent bus collisions, each drive must be assigned a unique ID.

The host sends a single-motor command on the bus. The motor with the matching ID executes the command on receipt and, within a short time (≤ 0.25 ms), sends a reply back to the host. The command and reply have the following format:

- **Command identifier:** `0x140 + ID` (ID = 1–32)
- **Reply identifier:** `0x140 + ID` (ID = 1–32)
- **Frame format:** Data frame
- **Frame type:** Standard frame
- **DLC:** 8 bytes

---

### 1. Read motor status 1 and error flags

Reads the motor's current temperature, voltage, and error-status flags.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9A` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | NULL | `0x00` |
| `DATA[5]` | NULL | `0x00` |
| `DATA[6]` | NULL | `0x00` |
| `DATA[7]` | NULL | `0x00` |

**Drive reply:** The motor replies to the host. The frame contains:

1. `temperature` — motor temperature (`int8_t`, 1 °C/LSB)
2. `voltage` — bus voltage (`int16_t`, 0.01 V/LSB)
3. `current` — bus current (`int16_t`, 0.01 A/LSB)
4. `motorState` — motor state (`uint8_t`; each bit represents a distinct motor state)
5. `errorState` — error flags (`uint8_t`; each bit represents a distinct error state)

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9A` |
| `DATA[1]` | Motor temperature | `*(uint8_t *)(&temperature)` |
| `DATA[2]` | Bus voltage low byte | `*(uint8_t *)(&voltage)` |
| `DATA[3]` | Bus voltage high byte | `*((uint8_t *)(&voltage)+1)` |
| `DATA[4]` | Bus current low byte | `*(uint8_t *)(&current)` |
| `DATA[5]` | Bus current high byte | `*((uint8_t *)(&current)+1)` |
| `DATA[6]` | Motor state byte | `motorState` |
| `DATA[7]` | Error state byte | `errorState` |

**Notes:**

1. `motorState = 0x00` → motor on; `motorState = 0x10` → motor off.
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

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9B` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Same data layout as **Read motor status 1 and error flags** (only `DATA[0]` differs — here `0x9B`).

**Notes:**

1. The error flags cannot be cleared while the motor state has not yet returned to normal.

---

### 3. Read motor status 2

Reads the motor's temperature, torque current (`iq` for MF/MG) or output power (`power` for MS), speed, and encoder position.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9C` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:**

1. `temperature` — motor temperature (`int8_t`, 1 °C/LSB)
2. `iq` for MF/MG, or `power` for MS (`int16_t`)
   - MG: `iq` resolution = 66/4096 A/LSB
   - MF: `iq` resolution = 33/4096 A/LSB
   - MS: `power` range −1000 to 1000
3. `speed` — motor speed (`int16_t`, 1 dps/LSB)
4. `encoder` — encoder value (`uint16_t`)
   - 14-bit encoder: 0–16383
   - 15-bit encoder: 0–32767
   - 16-bit encoder: 0–65535

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9C` |
| `DATA[1]` | Motor temperature | `*(uint8_t *)(&temperature)` |
| `DATA[2]` | Torque current low byte (or output power low byte for MS) | `*(uint8_t *)(&iq)` / `*(uint8_t *)(&power)` |
| `DATA[3]` | Torque current high byte (or output power high byte for MS) | `*((uint8_t *)(&iq)+1)` / `*((uint8_t *)(&power)+1)` |
| `DATA[4]` | Motor speed low byte | `*(uint8_t *)(&speed)` |
| `DATA[5]` | Motor speed high byte | `*((uint8_t *)(&speed)+1)` |
| `DATA[6]` | Encoder position low byte | `*(uint8_t *)(&encoder)` |
| `DATA[7]` | Encoder position high byte | `*((uint8_t *)(&encoder)+1)` |

---

### 4. Read motor status 3

MS motors do not sample phase currents, so this command has no effect on MS motors.

Reads the motor's temperature and three-phase current data.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9D` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:**

1. `temperature` — motor temperature (`int8_t`, 1 °C/LSB)
2. `iA`, `iB`, `iC` — phase currents (`int16_t`)
   - MG resolution: 66/4096 A/LSB
   - MF resolution: 33/4096 A/LSB

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x9D` |
| `DATA[1]` | Motor temperature | `*(uint8_t *)(&temperature)` |
| `DATA[2]` | Phase A current low byte | `*(uint8_t *)(&iA)` |
| `DATA[3]` | Phase A current high byte | `*((uint8_t *)(&iA)+1)` |
| `DATA[4]` | Phase B current low byte | `*(uint8_t *)(&iB)` |
| `DATA[5]` | Phase B current high byte | `*((uint8_t *)(&iB)+1)` |
| `DATA[6]` | Phase C current low byte | `*(uint8_t *)(&iC)` |
| `DATA[7]` | Phase C current high byte | `*((uint8_t *)(&iC)+1)` |

---

### 5. Motor off

Switches the motor from the on state (the default after power-up) to the off state. Clears the accumulated turn count and any previously received control commands. The LED changes from solid on to slow blink. While off, the motor still replies to commands but does not perform any motion.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x80` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Same as the host frame.

---

### 6. Motor run

Switches the motor from the off state to the on state. The LED changes from slow blink to solid on. Subsequent control commands will then drive the motor.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x88` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Same as the host frame.

---

### 7. Motor stop

Stops the motor without clearing its run state. A subsequent control command will resume motor motion.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x81` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply (1 frame):** Same as the host frame.

---

### 8. Brake control and state read

Controls engagement/release of the brake or reads the current brake state.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x8C` |
| `DATA[1]` | Brake control / read byte | `0x00`: brake de-energized, brake engaged<br>`0x01`: brake energized, brake released<br>`0x10`: read brake state |
| `DATA[2]`–`DATA[7]` | NULL | `0x00` |

**Drive reply (1 frame):**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x8C` |
| `DATA[1]` | Brake state byte | `0x00`: brake de-energized, brake engaged<br>`0x01`: brake energized, brake released |
| `DATA[2]`–`DATA[7]` | NULL | `0x00` |

---

### 9. Open-loop control (MS motors only; no effect on others)

Sets the open-loop voltage applied to the motor. The control value `powerControl` is `int16_t` in the range −850 to 850 (motor current and torque vary by motor).

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA0` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Open-loop control low byte | `*(uint8_t *)(&powerControl)` |
| `DATA[5]` | Open-loop control high byte | `*((uint8_t *)(&powerControl)+1)` |
| `DATA[6]` | NULL | `0x00` |
| `DATA[7]` | NULL | `0x00` |

**Notes:**

1. `powerControl` for this command is **not** bounded by the upper-computer **Max Power** value.

**Drive reply (1 frame):** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA0`).

---

### 10. Torque closed-loop control (MF / MH / MG motors only)

Sets the motor's torque-current output. The control value `iqControl` is `int16_t` in the range −2048 to 2048.

- For MF motors, this corresponds to a torque-current range of −16.5 A to 16.5 A.
- For MG motors, the torque-current range is −33 A to 33 A.

The bus current and the actual motor torque vary by motor.

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA1` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Torque current control low byte | `*(uint8_t *)(&iqControl)` |
| `DATA[5]` | Torque current control high byte | `*((uint8_t *)(&iqControl)+1)` |
| `DATA[6]` | NULL | `0x00` |
| `DATA[7]` | NULL | `0x00` |

**Notes:**

1. `iqControl` for this command is **not** bounded by the upper-computer **Max Torque Current** value.

**Drive reply:** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA1`).

---

### 11. Speed closed-loop control

Sets the motor speed with a torque limit.

- `speedControl` (`int32_t`, 0.01 dps/LSB)
- `iqControl` (`int16_t`, range −2048 to 2048; for MF: −16.5 A to 16.5 A; for MG: −33 A to 33 A). Bus current and actual motor torque vary by motor.

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA2` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | Torque current limit low byte | `*(uint8_t *)(&iqControl)` |
| `DATA[3]` | Torque current limit high byte | `*((uint8_t *)(&iqControl)+1)` |
| `DATA[4]` | Speed control low byte | `*(uint8_t *)(&speedControl)` |
| `DATA[5]` | Speed control | `*((uint8_t *)(&speedControl)+1)` |
| `DATA[6]` | Speed control | `*((uint8_t *)(&speedControl)+2)` |
| `DATA[7]` | Speed control high byte | `*((uint8_t *)(&speedControl)+3)` |

**Notes:**

1. `speedControl` is bounded by the upper-computer **Max Speed** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.

**Drive reply:** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA2`).

---

### 12. Multi-turn position closed-loop control 1

Sets the motor's multi-turn position. The control value `angleControl` is `int32_t`, with units 0.01 deg/LSB (so 36000 represents 360°). Direction is determined by the sign of the difference between the target and current position.

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA3` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Position control low byte | `*(uint8_t *)(&angleControl)` |
| `DATA[5]` | Position control | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[6]` | Position control | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[7]` | Position control high byte | `*((uint8_t *)(&angleControl)+3)` |

**Notes:**

1. `angleControl` is bounded by the upper-computer **Max Angle** value.
2. Maximum speed is bounded by the upper-computer **Max Speed** value.
3. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
4. For MF/MH/MG motors, the maximum torque current is bounded by the upper-computer **Max Torque Current** value; for MS motors, the maximum power is bounded by the upper-computer **Max Power** value.

**Drive reply:** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA3`).

---

### 13. Multi-turn position closed-loop control 2

Sets the motor's multi-turn position with a speed cap.

1. `angleControl` (`int32_t`, 0.01 deg/LSB; 36000 = 360°). Direction follows the sign of the target/current delta.
2. `maxSpeed` (`uint16_t`, 1 dps/LSB; 360 = 360 dps) caps the maximum motor speed.

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA4` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | Speed limit low byte | `*(uint8_t *)(&maxSpeed)` |
| `DATA[3]` | Speed limit high byte | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA[4]` | Position control low byte | `*(uint8_t *)(&angleControl)` |
| `DATA[5]` | Position control | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[6]` | Position control | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[7]` | Position control high byte | `*((uint8_t *)(&angleControl)+3)` |

**Notes:**

1. `angleControl` is bounded by the upper-computer **Max Angle** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
3. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply (1 frame):** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA4`).

---

### 14. Single-turn position closed-loop control 1

Sets the motor's single-turn position.

1. `spinDirection` (`uint8_t`) — `0x00`: clockwise; `0x01`: counterclockwise.
2. `angleControl` (`uint32_t`, 0.01 deg/LSB; 36000 = 360°).

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA5` |
| `DATA[1]` | Spin direction byte | `spinDirection` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Position control byte 1 (bits 7:0) | `*(uint8_t *)(&angleControl)` |
| `DATA[5]` | Position control byte 2 (bits 15:8) | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[6]` | Position control byte 3 (bits 23:16) | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[7]` | Position control byte 4 (bits 31:24) | `*((uint8_t *)(&angleControl)+3)` |

**Notes:**

1. Maximum speed is bounded by the upper-computer **Max Speed** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
3. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA5`).

---

### 15. Single-turn position closed-loop control 2

Same as 14 but with an explicit speed cap.

1. `spinDirection` (`uint8_t`): `0x00` clockwise; `0x01` counterclockwise.
2. `angleControl` (`uint32_t`, 0.01 deg/LSB; 36000 = 360°).
3. `maxSpeed` (`uint16_t`, 1 dps/LSB; 360 = 360 dps).

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA6` |
| `DATA[1]` | Spin direction byte | `spinDirection` |
| `DATA[2]` | Speed limit byte 1 (bits 7:0) | `*(uint8_t *)(&maxSpeed)` |
| `DATA[3]` | Speed limit byte 2 (bits 15:8) | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA[4]` | Position control byte 1 (bits 7:0) | `*(uint8_t *)(&angleControl)` |
| `DATA[5]` | Position control byte 2 (bits 15:8) | `*((uint8_t *)(&angleControl)+1)` |
| `DATA[6]` | Position control byte 3 (bits 23:16) | `*((uint8_t *)(&angleControl)+2)` |
| `DATA[7]` | Position control byte 4 (bits 31:24) | `*((uint8_t *)(&angleControl)+3)` |

**Notes:**

1. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
2. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply (1 frame):** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA6`).

---

### 16. Incremental position closed-loop control 1

Sets the motor's position increment.

`angleIncrement` (`int32_t`, 0.01 deg/LSB; 36000 = 360°). Direction is determined by the sign of the parameter.

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA7` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Position control low byte | `*(uint8_t *)(&angleIncrement)` |
| `DATA[5]` | Position control | `*((uint8_t *)(&angleIncrement)+1)` |
| `DATA[6]` | Position control | `*((uint8_t *)(&angleIncrement)+2)` |
| `DATA[7]` | Position control high byte | `*((uint8_t *)(&angleIncrement)+3)` |

**Notes:**

1. Maximum speed is bounded by the upper-computer **Max Speed** value.
2. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
3. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA7`).

---

### 17. Incremental position closed-loop control 2

Same as 16 but with an explicit speed cap.

1. `angleIncrement` (`int32_t`, 0.01 deg/LSB; 36000 = 360°). Direction determined by sign.
2. `maxSpeed` (`uint32_t` per the source, 1 dps/LSB; 360 = 360 dps). *Note: only 2 bytes are placed in the frame (`DATA[2]`/`DATA[3]`), so the effective range matches a `uint16_t`.*

**Command:**

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xA8` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | Speed limit low byte | `*(uint8_t *)(&maxSpeed)` |
| `DATA[3]` | Speed limit high byte | `*((uint8_t *)(&maxSpeed)+1)` |
| `DATA[4]` | Position control low byte | `*(uint8_t *)(&angleIncrement)` |
| `DATA[5]` | Position control | `*((uint8_t *)(&angleIncrement)+1)` |
| `DATA[6]` | Position control | `*((uint8_t *)(&angleIncrement)+2)` |
| `DATA[7]` | Position control high byte | `*((uint8_t *)(&angleIncrement)+3)` |

**Notes:**

1. Maximum acceleration is bounded by the upper-computer **Max Acceleration** value.
2. For MF/MH/MG, the maximum torque current is bounded by **Max Torque Current**; for MS, the maximum power is bounded by **Max Power**.

**Drive reply:** Same data layout as **Read motor status 2** (only `DATA[0]` differs — here `0xA8`).

---

### 18. Read control parameters

Reads a control parameter from RAM. The parameter to read is selected by `controlParamID`. See the **Motor Control Parameter Table** below.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0xC0` |
| `DATA[1]` | Control parameter ID | `controlParamID` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | NULL | `0x00` |
| `DATA[5]` | NULL | `0x00` |
| `DATA[6]` | NULL | `0x00` |
| `DATA[7]` | NULL | `0x00` |

**Drive reply:** The reply contains the read parameter value. See the **Motor Control Parameter Table**.

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0xC0`) |
| `DATA[1]` | Control parameter ID (`controlParamID`) |
| `DATA[2]`–`DATA[7]` | Control parameter bytes 1–6 |

---

### 19. Write control parameters

Writes a control parameter into RAM. Effective immediately, but lost on power-down. Parameter ID and content come from the **Motor Control Parameter Table**.

**Command:**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0xC1`) |
| `DATA[1]` | Control parameter ID (`controlParamID`) |
| `DATA[2]`–`DATA[7]` | Control parameter bytes 1–6 |

**Drive reply:** Contains the parameter value after the write.

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0xC1`) |
| `DATA[1]` | Control parameter ID (`controlParamID`) |
| `DATA[2]`–`DATA[7]` | Control parameter bytes 1–6 |

#### Motor Control Parameter Table

**Position-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x0A` |
| `DATA[2]` | Position-loop Kp bits 7:0 |
| `DATA[3]` | Position-loop Kp bits 15:8 |
| `DATA[4]` | Position-loop Ki bits 7:0 |
| `DATA[5]` | Position-loop Ki bits 15:8 |
| `DATA[6]` | Position-loop Kd bits 7:0 |
| `DATA[7]` | Position-loop Kd bits 15:8 |

**Speed-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x0B` |
| `DATA[2]` | Speed-loop Kp bits 7:0 |
| `DATA[3]` | Speed-loop Kp bits 15:8 |
| `DATA[4]` | Speed-loop Ki bits 7:0 |
| `DATA[5]` | Speed-loop Ki bits 15:8 |
| `DATA[6]` | Speed-loop Kd bits 7:0 |
| `DATA[7]` | Speed-loop Kd bits 15:8 |

**Current-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x0C` |
| `DATA[2]` | Current-loop Kp bits 7:0 |
| `DATA[3]` | Current-loop Kp bits 15:8 |
| `DATA[4]` | Current-loop Ki bits 7:0 |
| `DATA[5]` | Current-loop Ki bits 15:8 |
| `DATA[6]` | Current-loop Kd bits 7:0 |
| `DATA[7]` | Current-loop Kd bits 15:8 |

**Torque limit** — type `int16`, range 0–850 (MS) or 0–2000 (MF, MHF, MG)

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x1E` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Torque limit bits 7:0 |
| `DATA[5]` | Torque limit bits 15:8 |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**Speed limit** — type `int32`, range 0–600000, unit 0.01 dps

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x20` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Speed limit bits 7:0 |
| `DATA[5]` | Speed limit bits 15:8 |
| `DATA[6]` | Speed limit bits 23:16 |
| `DATA[7]` | Speed limit bits 31:24 |

**Angle limit** — type `int32`, range 0 – (2³¹ − 1), unit 0.01 deg

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x22` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Angle limit bits 7:0 |
| `DATA[5]` | Angle limit bits 15:8 |
| `DATA[6]` | Angle limit bits 23:16 |
| `DATA[7]` | Angle limit bits 31:24 |

**Current ramp** — type `int32`, range 0–30000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x24` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Current ramp bits 7:0 |
| `DATA[5]` | Current ramp bits 15:8 |
| `DATA[6]` | Current ramp bits 23:16 |
| `DATA[7]` | Current ramp bits 31:24 |

**Speed ramp** — type `int32`, range 0–600000, unit 1 dps/s

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x26` |
| `DATA[2]` | `0x00` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Speed ramp bits 7:0 |
| `DATA[5]` | Speed ramp bits 15:8 |
| `DATA[6]` | Speed ramp bits 23:16 |
| `DATA[7]` | Speed ramp bits 31:24 |

---

### 20. Read motor encoder data

Reads the encoder's current position.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x90` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:**

1. `encoder` — encoder position (`uint16_t`, 14-bit range 0–16383); equal to the raw encoder position with the zero offset subtracted.
2. `encoderRaw` — raw encoder position (`uint16_t`, 14-bit range 0–16383).
3. `encoderOffset` — encoder zero offset (`uint16_t`, 14-bit range 0–16383); this point is the motor's 0° angle.

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x90` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | Encoder position low byte | `*(uint8_t *)(&encoder)` |
| `DATA[3]` | Encoder position high byte | `*((uint8_t *)(&encoder)+1)` |
| `DATA[4]` | Raw encoder position low byte | `*(uint8_t *)(&encoderRaw)` |
| `DATA[5]` | Raw encoder position high byte | `*((uint8_t *)(&encoderRaw)+1)` |
| `DATA[6]` | Encoder zero offset low byte | `*(uint8_t *)(&encoderOffset)` |
| `DATA[7]` | Encoder zero offset high byte | `*((uint8_t *)(&encoderOffset)+1)` |

---

### 21. Calibrate encoder

Calibrates the encoder. This needs to be performed only once; the calibration values are stored in ROM and are persistent.

> **Caution:**
>
> 1. This command writes calibration parameters to ROM. Repeated writes will affect chip lifespan; do not call frequently.
> 2. The motor should be unloaded or lightly loaded during calibration.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x18` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** The motor performs calibration on receipt — it spins back and forth for several seconds, then replies to the host. The reply contains:

1. `AlignValue` — calibration value (`uint32_t`)
2. `AlignRatio` — calibration ratio (`uint16_t`); should be near 1000. The closer to 1000, the better the calibration.
3. `AlignState` — calibration status byte. Bit 4 indicates the detected phase order (`0`: forward; `1`: reversed). Bit 0 indicates calibration success (`0`: failure; `1`: success).

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x18` |
| `DATA[1]` | Calibration value byte 1 | `*(uint8_t *)(&AlignValue)` |
| `DATA[2]` | Calibration value byte 2 | `*((uint8_t *)(&AlignValue)+1)` |
| `DATA[3]` | Calibration value byte 3 | `*((uint8_t *)(&AlignValue)+2)` |
| `DATA[4]` | Calibration value byte 4 | `*((uint8_t *)(&AlignValue)+3)` |
| `DATA[5]` | Calibration ratio low byte | `*(uint8_t *)(&AlignRatio)` |
| `DATA[6]` | Calibration ratio high byte | `*((uint8_t *)(&AlignRatio)+1)` |
| `DATA[7]` | Calibration status byte | `AlignState` |

---

### 22. Set current position as motor zero (write to ROM, persistent)

Sets the encoder's current raw value at this position as the motor's power-on zero point.

> **Caution:**
>
> 1. Takes effect only after the motor is power-cycled.
> 2. This command writes the zero point to the drive's ROM. Repeated writes will affect chip lifespan; do not call frequently.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x19` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Contains the configured zero offset `encoderOffset`.

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x19` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Encoder zero offset byte 1 (low) | `*(uint8_t *)(&encoderOffset)` |
| `DATA[5]` | Encoder zero offset byte 2 | `*((uint8_t *)(&encoderOffset)+1)` |
| `DATA[6]` | Encoder zero offset byte 3 | `*((uint8_t *)(&encoderOffset)+2)` |
| `DATA[7]` | Encoder zero offset byte 4 (high) | `*((uint8_t *)(&encoderOffset)+3)` |

---

### 23. Read multi-turn angle

Reads the motor's current multi-turn absolute angle.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x92` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Contains `motorAngle` (`int64_t`, 0.01°/LSB). Positive values are clockwise accumulated angle; negative values are counterclockwise.

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x92` |
| `DATA[1]` | Angle byte 1 (low) | `*(uint8_t *)(&motorAngle)` |
| `DATA[2]` | Angle byte 2 | `*((uint8_t *)(&motorAngle)+1)` |
| `DATA[3]` | Angle byte 3 | `*((uint8_t *)(&motorAngle)+2)` |
| `DATA[4]` | Angle byte 4 | `*((uint8_t *)(&motorAngle)+3)` |
| `DATA[5]` | Angle byte 5 | `*((uint8_t *)(&motorAngle)+4)` |
| `DATA[6]` | Angle byte 6 | `*((uint8_t *)(&motorAngle)+5)` |
| `DATA[7]` | Angle byte 7 | `*((uint8_t *)(&motorAngle)+6)` |

> **Note:** Per the source, only 7 of the 8 bytes of `int64_t motorAngle` are returned over CAN (bits 56–63 are not transmitted). Verify against firmware before relying on the full 64-bit range.

---

### 24. Read single-turn angle

Reads the motor's current single-turn angle.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x94` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Contains `circleAngle` (`uint32_t`, 0.01°/LSB; range 0 to 36000 × gear-ratio − 1). Origin is the encoder's zero point; increases clockwise; rolls back to 0 when the zero point is reached again.

| Byte | Description | Mapping |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x94` |
| `DATA[1]` | NULL | `0x00` |
| `DATA[2]` | NULL | `0x00` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | Single-turn angle byte 1 (low) | `*(uint8_t *)(&circleAngle)` |
| `DATA[5]` | Single-turn angle byte 2 | `*((uint8_t *)(&circleAngle)+1)` |
| `DATA[6]` | Single-turn angle byte 3 | `*((uint8_t *)(&circleAngle)+2)` |
| `DATA[7]` | Single-turn angle byte 4 (high) | `*((uint8_t *)(&circleAngle)+3)` |

---

### 25. Set current position as zero (write to RAM)

Sets the motor's current position as the zero point and writes it to RAM. After the command, the motor switches to the **motor stop** state. The zero point is lost on power-down.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x95` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply:** Same as the host frame.

---

### 26. Read setting parameters

Reads a setting parameter. See the **Setting Parameter Table** below.

**Command:**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0x40`) |
| `DATA[1]` | Parameter byte 1 |
| `DATA[2]` | Parameter byte 2 |
| `DATA[3]`–`DATA[7]` | NULL (`0x00`) |

**Drive reply:** Contains the read setting parameter value.

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0x40`) |
| `DATA[1]` | Parameter byte 1 |
| `DATA[2]` | Parameter byte 2 |
| `DATA[3]` | Parameter byte 3 |
| `DATA[4]` | Parameter byte 4 |
| `DATA[5]` | Parameter byte 5 |
| `DATA[6]` | Parameter byte 6 |
| `DATA[7]` | Parameter byte 7 |

---

### 27. Write setting parameters

Writes a setting parameter. See the **Setting Parameter Table** below.

> **Notes:**
>
> 1. After writing setting parameters, the **Save setting parameters** command must be sent to commit the data to ROM.
> 2. Multiple setting parameters may be written before issuing **Save setting parameters**.

**Command:**

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0x42`) |
| `DATA[1]` | Parameter byte 1 |
| `DATA[2]` | Parameter byte 2 |
| `DATA[3]` | Parameter byte 3 |
| `DATA[4]` | Parameter byte 4 |
| `DATA[5]` | Parameter byte 5 |
| `DATA[6]` | Parameter byte 6 |
| `DATA[7]` | Parameter byte 7 |

**Drive reply:** Contains the parameter value after the write.

| Byte | Description |
| --- | --- |
| `DATA[0]` | Command byte (`0x42`) |
| `DATA[1]` | Parameter byte 1 |
| `DATA[2]` | Parameter byte 2 |
| `DATA[3]` | Parameter byte 3 |
| `DATA[4]` | Parameter byte 4 |
| `DATA[5]` | Parameter byte 5 |
| `DATA[6]` | Parameter byte 6 |
| `DATA[7]` | Parameter byte 7 |

#### Setting Parameter Table

##### Single-parameter commands

**Driver ID** — type `uint8`, range 0–32

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0x0A` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Driver ID bits 7:0 |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**Bus type** — type `uint8`, range 0–2 (`0`: None, `1`: RS485, `2`: CAN)

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0x0B` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Bus type bits 7:0 |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**RS485 baud rate** — type `uint8`, range 0–10

| Code | Baud rate |
| --- | --- |
| 0 | 9600 bps |
| 1 | 19200 bps |
| 2 | 38400 bps |
| 3 | 57600 bps |
| 4 | 115200 bps |
| 5 | 230400 bps |
| 6 | 460800 bps |
| 7 | 921600 bps |
| 8 | 1000000 bps |
| 9 | 2000000 bps |
| 10 | 4000000 bps |

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0x0C` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | RS485 baud rate bits 7:0 |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**CAN baud rate** — type `uint8`, range 0–4

| Code | Baud rate |
| --- | --- |
| 0 | 100 kbps |
| 1 | 125 kbps |
| 2 | 250 kbps |
| 3 | 500 kbps |
| 4 | 1 Mbps |

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0x0D` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | CAN baud rate bits 7:0 |
| `DATA[5]` | `0x00` |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**Max Power** — type `int16`, range 0–850 (MS) or 0–2000 (MF, MHF, MG)

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0xE0` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Max Power bits 7:0 |
| `DATA[5]` | Max Power bits 15:8 |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**Max Speed** — type `int32`, range 0–600000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0xE2` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Max Speed bits 7:0 |
| `DATA[5]` | Max Speed bits 15:8 |
| `DATA[6]` | Max Speed bits 23:16 |
| `DATA[7]` | Max Speed bits 31:24 |

**Max Angle** — type `int32`, range 0 – (2³¹ − 1)

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0xE4` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Max Angle bits 7:0 |
| `DATA[5]` | Max Angle bits 15:8 |
| `DATA[6]` | Max Angle bits 23:16 |
| `DATA[7]` | Max Angle bits 31:24 |

**Current ramp** — type `int16`, range 0–30000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0xEA` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Current ramp bits 7:0 |
| `DATA[5]` | Current ramp bits 15:8 |
| `DATA[6]` | `0x00` |
| `DATA[7]` | `0x00` |

**Speed ramp** — type `int32`, range 0–600000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0x05` |
| `DATA[2]` | `0xEC` |
| `DATA[3]` | `0x00` |
| `DATA[4]` | Speed ramp bits 7:0 |
| `DATA[5]` | Speed ramp bits 15:8 |
| `DATA[6]` | Speed ramp bits 23:16 |
| `DATA[7]` | Speed ramp bits 31:24 |

##### Multi-parameter commands

**Position-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0xA0` |
| `DATA[2]` | Position-loop Kp bits 7:0 |
| `DATA[3]` | Position-loop Kp bits 15:8 |
| `DATA[4]` | Position-loop Ki bits 7:0 |
| `DATA[5]` | Position-loop Ki bits 15:8 |
| `DATA[6]` | Position-loop Kd bits 7:0 |
| `DATA[7]` | Position-loop Kd bits 15:8 |

**Speed-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0xA4` |
| `DATA[2]` | Speed-loop Kp bits 7:0 |
| `DATA[3]` | Speed-loop Kp bits 15:8 |
| `DATA[4]` | Speed-loop Ki bits 7:0 |
| `DATA[5]` | Speed-loop Ki bits 15:8 |
| `DATA[6]` | Speed-loop Kd bits 7:0 |
| `DATA[7]` | Speed-loop Kd bits 15:8 |

**Current-loop PID** — type `uint16`, range 0–2000

| Byte | Value |
| --- | --- |
| `DATA[1]` | `0xA8` |
| `DATA[2]` | Current-loop Kp bits 7:0 |
| `DATA[3]` | Current-loop Kp bits 15:8 |
| `DATA[4]` | Current-loop Ki bits 7:0 |
| `DATA[5]` | Current-loop Ki bits 15:8 |
| `DATA[6]` | Current-loop Kd bits 7:0 |
| `DATA[7]` | Current-loop Kd bits 15:8 |

---

### 28. Save setting parameters

Saves the setting parameters to ROM. After saving, the motor must be power-cycled or sent the **Restart** command for the changes to take effect.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x44` |
| `DATA[1]` | Fixed value | `0x05` |
| `DATA[2]` | Fixed value | `0xFA` |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | NULL | `0x00` |
| `DATA[5]` | NULL | `0x00` |
| `DATA[6]` | NULL | `0x00` |
| `DATA[7]` | NULL | `0x00` |

**Drive reply:** Contains the save status.

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x44` |
| `DATA[1]` | Fixed value | `0x05` |
| `DATA[2]` | Save flag | `0x01`: save successful<br>`0x00`: save failed |
| `DATA[3]` | NULL | `0x00` |
| `DATA[4]` | NULL | `0x00` |
| `DATA[5]` | NULL | `0x00` |
| `DATA[6]` | NULL | `0x00` |
| `DATA[7]` | NULL | `0x00` |

---

### 29. Motor restart

Restarts the motor — equivalent to power-cycling the motor. The motor does **not** reply to this command.

**Command:**

| Byte | Description | Value |
| --- | --- | --- |
| `DATA[0]` | Command byte | `0x07` |
| `DATA[1]`–`DATA[7]` | NULL | `0x00` |

**Drive reply (1 frame):** None.
