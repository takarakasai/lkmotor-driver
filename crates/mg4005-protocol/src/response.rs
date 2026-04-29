//! Parsers for the most common MG4005 response payloads.
//!
//! Each parser takes the **payload** of a decoded [`crate::Frame`] (the
//! `data` field, with checksums already validated) and returns a typed view.
//! Verify scaling against your firmware manual before relying on the SI
//! conversions — they follow the widely published V3 protocol.

use crate::command::Command;

/// Errors returned from the response parsers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Payload is shorter than the response layout demands.
    TooShort { expected: usize, got: usize },
    /// Frame `command` does not match the expected response code.
    CommandMismatch { expected: u8, found: u8 },
}

/// Decoded payload of a `0x9A` "motor state 1" response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorState1 {
    /// Motor temperature in degrees Celsius.
    pub temperature_c: i8,
    /// Voltage in 0.1 V units (e.g. `240` = 24.0 V).
    pub voltage_decivolt: u16,
    /// Error flag bitfield (firmware-specific).
    pub error_state: u8,
}

impl MotorState1 {
    /// Voltage in volts.
    #[inline]
    pub fn voltage_v(self) -> f32 {
        f32::from(self.voltage_decivolt) * 0.1
    }
}

/// Parse the payload of a `ReadMotorState1` (`0x9A`) response.
pub fn parse_state1(command: u8, data: &[u8]) -> Result<MotorState1, ParseError> {
    expect_cmd(Command::ReadMotorState1, command)?;
    expect_len(data, 7)?;
    Ok(MotorState1 {
        temperature_c: data[0] as i8,
        // bytes 1-2: reserved on most firmware
        voltage_decivolt: u16::from_le_bytes([data[3], data[4]]),
        error_state: data[6],
    })
}

/// Decoded payload of a `0x9C` "motor state 2" response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorState2 {
    /// Motor temperature in degrees Celsius.
    pub temperature_c: i8,
    /// Torque current as raw int16 (`±2048` ≈ `±33 A`).
    pub iq_raw: i16,
    /// Speed in degrees per second (signed).
    pub speed_deg_per_s: i16,
    /// Raw 14-bit encoder position (0..=16383).
    pub encoder_raw: u16,
}

impl MotorState2 {
    /// Approximate torque current in amps (`iq_raw * 33 / 2048`).
    #[inline]
    pub fn current_amps(self) -> f32 {
        f32::from(self.iq_raw) * (33.0 / 2048.0)
    }

    /// Encoder position as a fraction of one revolution (`0.0..1.0`).
    #[inline]
    pub fn encoder_fraction(self) -> f32 {
        f32::from(self.encoder_raw) / 16384.0
    }
}

/// Parse the payload of a `ReadMotorState2` (`0x9C`) response.
pub fn parse_state2(command: u8, data: &[u8]) -> Result<MotorState2, ParseError> {
    expect_cmd(Command::ReadMotorState2, command)?;
    expect_len(data, 7)?;
    Ok(MotorState2 {
        temperature_c: data[0] as i8,
        iq_raw: i16::from_le_bytes([data[1], data[2]]),
        speed_deg_per_s: i16::from_le_bytes([data[3], data[4]]),
        encoder_raw: u16::from_le_bytes([data[5], data[6]]),
    })
}

#[inline]
fn expect_cmd(expected: Command, found: u8) -> Result<(), ParseError> {
    if expected.code() == found {
        Ok(())
    } else {
        Err(ParseError::CommandMismatch {
            expected: expected.code(),
            found,
        })
    }
}

#[inline]
fn expect_len(data: &[u8], expected: usize) -> Result<(), ParseError> {
    if data.len() >= expected {
        Ok(())
    } else {
        Err(ParseError::TooShort {
            expected,
            got: data.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state1_parses() {
        // temp=25°C, voltage=24.0V (240 = 0x00F0), error=0
        let payload = [25, 0, 0, 0xF0, 0x00, 0, 0];
        let s = parse_state1(Command::ReadMotorState1.code(), &payload).unwrap();
        assert_eq!(s.temperature_c, 25);
        assert_eq!(s.voltage_decivolt, 240);
        assert!((s.voltage_v() - 24.0).abs() < 1e-3);
        assert_eq!(s.error_state, 0);
    }

    #[test]
    fn state2_parses() {
        // temp=30, iq=1024 (≈16.5A), speed=-360 deg/s, encoder=8192
        let mut payload = [0u8; 7];
        payload[0] = 30;
        payload[1..3].copy_from_slice(&1024i16.to_le_bytes());
        payload[3..5].copy_from_slice(&(-360i16).to_le_bytes());
        payload[5..7].copy_from_slice(&8192u16.to_le_bytes());

        let s = parse_state2(Command::ReadMotorState2.code(), &payload).unwrap();
        assert_eq!(s.temperature_c, 30);
        assert_eq!(s.iq_raw, 1024);
        assert!((s.current_amps() - 16.5).abs() < 0.05);
        assert_eq!(s.speed_deg_per_s, -360);
        assert_eq!(s.encoder_raw, 8192);
        assert!((s.encoder_fraction() - 0.5).abs() < 1e-3);
    }

    #[test]
    fn state2_command_mismatch() {
        let payload = [0u8; 7];
        let err = parse_state2(0x9A, &payload).unwrap_err();
        assert!(matches!(err, ParseError::CommandMismatch { .. }));
    }

    #[test]
    fn state2_too_short() {
        let err = parse_state2(0x9C, &[0u8; 4]).unwrap_err();
        assert_eq!(err, ParseError::TooShort { expected: 7, got: 4 });
    }
}
