//! Synchronous serial (RS485) driver for the LK Motor V3 family.
//!
//! The driver is a thin wrapper around `serialport::SerialPort`: it owns the
//! transmit/receive buffers, runs the protocol-layer codec, and polls for a
//! complete reply within a deadline.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use lkmotor_protocol::command::ControlParamId;
use lkmotor_protocol::frame::{DecodeError, MAX_FRAME, try_decode};
use lkmotor_protocol::request;
use lkmotor_protocol::response::{
    ControlParamValue, MotorState1, MotorState2, PidTriple, parse_control_param,
    parse_multi_turn_angle, parse_state1, parse_state2, parse_state2_payload,
};

use crate::error::{Error, Result};
use crate::motor_id::MotorId;

/// Default per-byte read timeout used when polling for a response.
const READ_POLL_TIMEOUT: Duration = Duration::from_millis(20);

/// An owned response frame returned from [`Rs485Driver::transact`].
#[derive(Debug, Clone)]
pub struct Response {
    pub command: u8,
    pub motor_id: u8,
    pub data: Vec<u8>,
}

/// RS485 (V3 protocol) driver for the LKMTech servo motor family.
pub struct Rs485Driver {
    port: Box<dyn serialport::SerialPort>,
    rx_buf: Vec<u8>,
    response_timeout: Duration,
}

impl Rs485Driver {
    /// Open the serial port and prepare the driver.
    pub fn open(device: &str, baud: u32, response_timeout: Duration) -> Result<Self> {
        let port = serialport::new(device, baud)
            .timeout(READ_POLL_TIMEOUT)
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None)
            .open()?;
        log::info!("lkmotor RS485: opened {} @ {} baud", device, baud);
        Ok(Self {
            port,
            rx_buf: Vec::with_capacity(MAX_FRAME * 2),
            response_timeout,
        })
    }

    /// Wrap an already-open port (useful for tests or custom setups).
    pub fn from_port(port: Box<dyn serialport::SerialPort>, response_timeout: Duration) -> Self {
        Self {
            port,
            rx_buf: Vec::with_capacity(MAX_FRAME * 2),
            response_timeout,
        }
    }

    /// Per-request timeout used when waiting for a response.
    pub fn set_response_timeout(&mut self, timeout: Duration) {
        self.response_timeout = timeout;
    }

    /// Send a fully encoded frame on the bus.
    pub fn send_raw(&mut self, command: u8, motor_id: MotorId, data: &[u8]) -> Result<()> {
        let mut buf = [0u8; MAX_FRAME];
        let n = lkmotor_protocol::frame::encode(command, motor_id.get(), data, &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        log::debug!(
            "lkmotor TX: cmd=0x{:02X} id={} len={}",
            command,
            motor_id.get(),
            data.len()
        );
        Ok(())
    }

    /// Send a frame and wait for the next response addressed to `motor_id`.
    pub fn transact(
        &mut self,
        command: u8,
        motor_id: MotorId,
        data: &[u8],
    ) -> Result<Response> {
        self.send_raw(command, motor_id, data)?;
        self.recv_for(motor_id)
    }

    /// Read until a frame addressed to `motor_id` arrives or the deadline elapses.
    pub fn recv_for(&mut self, motor_id: MotorId) -> Result<Response> {
        let deadline = Instant::now() + self.response_timeout;
        let mut scratch = [0u8; 64];

        loop {
            match try_decode(&self.rx_buf) {
                Ok((frame, used)) => {
                    let resp = Response {
                        command: frame.command,
                        motor_id: frame.motor_id,
                        data: frame.data.to_vec(),
                    };
                    self.rx_buf.drain(..used);
                    if resp.motor_id == motor_id.get() {
                        log::debug!(
                            "lkmotor RX: cmd=0x{:02X} id={} len={}",
                            resp.command,
                            resp.motor_id,
                            resp.data.len()
                        );
                        return Ok(resp);
                    } else {
                        log::warn!(
                            "lkmotor: dropping unsolicited frame cmd=0x{:02X} id={}",
                            resp.command,
                            resp.motor_id
                        );
                        continue;
                    }
                }
                Err(DecodeError::NeedMore { .. }) => {}
                Err(DecodeError::BadHeader { .. }) => {
                    // Resync by dropping one byte and retrying.
                    self.rx_buf.remove(0);
                    continue;
                }
                Err(e) => {
                    return Err(e.into());
                }
            }

            if Instant::now() >= deadline {
                return Err(Error::Timeout {
                    motor_id: motor_id.get(),
                });
            }

            match self.port.read(&mut scratch) {
                Ok(0) => {}
                Ok(n) => self.rx_buf.extend_from_slice(&scratch[..n]),
                Err(ref e)
                    if e.kind() == std::io::ErrorKind::TimedOut
                        || e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Read raw bytes from the wire for `window`, regardless of whether they
    /// form a valid frame. Diagnostic-only — returns whatever shows up.
    pub fn read_raw_for(&mut self, window: Duration) -> Result<Vec<u8>> {
        let deadline = Instant::now() + window;
        let mut out = Vec::new();
        let mut scratch = [0u8; 64];
        // Drain anything we already buffered for the parser.
        if !self.rx_buf.is_empty() {
            out.extend_from_slice(&self.rx_buf);
            self.rx_buf.clear();
        }
        while Instant::now() < deadline {
            match self.port.read(&mut scratch) {
                Ok(0) => {}
                Ok(n) => out.extend_from_slice(&scratch[..n]),
                Err(ref e)
                    if e.kind() == std::io::ErrorKind::TimedOut
                        || e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(out)
    }

    /// Discard any buffered bytes (queued + already-on-wire).
    pub fn flush_rx(&mut self) -> Result<()> {
        self.rx_buf.clear();
        let mut scratch = [0u8; 256];
        loop {
            match self.port.read(&mut scratch) {
                Ok(0) => break,
                Ok(_) => continue,
                Err(ref e)
                    if e.kind() == std::io::ErrorKind::TimedOut
                        || e.kind() == std::io::ErrorKind::WouldBlock =>
                {
                    break;
                }
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    // -------- typed helpers --------

    /// Power off the motor (`0x80`).
    pub fn motor_off(&mut self, motor_id: MotorId) -> Result<()> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_motor_off(motor_id.get(), &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let _ = self.recv_for(motor_id)?;
        Ok(())
    }

    /// Stop the motor while keeping the run flag (`0x81`).
    pub fn motor_stop(&mut self, motor_id: MotorId) -> Result<()> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_motor_stop(motor_id.get(), &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let _ = self.recv_for(motor_id)?;
        Ok(())
    }

    /// Resume motor operation (`0x88`).
    pub fn motor_run(&mut self, motor_id: MotorId) -> Result<()> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_motor_run(motor_id.get(), &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let _ = self.recv_for(motor_id)?;
        Ok(())
    }

    /// Read motor state 1 (temperature, voltage, error flags).
    pub fn read_state1(&mut self, motor_id: MotorId) -> Result<MotorState1> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_read_state1(motor_id.get(), &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let resp = self.recv_for(motor_id)?;
        Ok(parse_state1(resp.command, &resp.data)?)
    }

    /// Read motor state 2 (temperature, current, speed, encoder position).
    pub fn read_state2(&mut self, motor_id: MotorId) -> Result<MotorState2> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_read_state2(motor_id.get(), &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let resp = self.recv_for(motor_id)?;
        Ok(parse_state2(resp.command, &resp.data)?)
    }

    /// Read one control parameter (`0xC0`). Returns the typed value.
    ///
    /// Side-effect-free — safe to call from a probe / dump tool. Note: writing
    /// (`0xC1`) is RAM-only on V2.36 firmware (lost on power cycle).
    pub fn read_control_param(
        &mut self,
        motor_id: MotorId,
        param: ControlParamId,
    ) -> Result<ControlParamValue> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_read_control_param(motor_id.get(), param, &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let resp = self.recv_for(motor_id)?;
        Ok(parse_control_param(resp.command, &resp.data, param)?)
    }

    /// Convenience wrapper for the position-loop PID (`paramID = 0x0A`).
    pub fn read_position_pid(&mut self, motor_id: MotorId) -> Result<PidTriple> {
        match self.read_control_param(motor_id, ControlParamId::PositionLoopPid)? {
            ControlParamValue::Pid(p) => Ok(p),
            _ => unreachable!("parse_control_param returned wrong variant for PositionLoopPid"),
        }
    }

    /// Convenience wrapper for the speed-loop PID (`paramID = 0x0B`).
    pub fn read_speed_pid(&mut self, motor_id: MotorId) -> Result<PidTriple> {
        match self.read_control_param(motor_id, ControlParamId::SpeedLoopPid)? {
            ControlParamValue::Pid(p) => Ok(p),
            _ => unreachable!("parse_control_param returned wrong variant for SpeedLoopPid"),
        }
    }

    /// Convenience wrapper for the current-loop PID (`paramID = 0x0C`).
    pub fn read_current_pid(&mut self, motor_id: MotorId) -> Result<PidTriple> {
        match self.read_control_param(motor_id, ControlParamId::CurrentLoopPid)? {
            ControlParamValue::Pid(p) => Ok(p),
            _ => unreachable!("parse_control_param returned wrong variant for CurrentLoopPid"),
        }
    }

    /// Closed-loop torque/current control (`0xA1`). `current_a` saturates to
    /// the int16 limits after scaling (`±33 A` on MG, `±16.5 A` on MF).
    pub fn torque_control(&mut self, motor_id: MotorId, current_a: f32) -> Result<Response> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_torque_current(motor_id.get(), current_a, &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        self.recv_for(motor_id)
    }

    /// Closed-loop speed control (`0xA2`). `centideg_per_s` = signed `0.01 deg/s`.
    pub fn speed_control(&mut self, motor_id: MotorId, centideg_per_s: i32) -> Result<Response> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_speed(motor_id.get(), centideg_per_s, &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        self.recv_for(motor_id)
    }

    /// Closed-loop multi-turn position control (`0xA3`). `centideg` = signed `0.01 deg`.
    pub fn position_control(&mut self, motor_id: MotorId, centideg: i64) -> Result<Response> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_position_multiturn(motor_id.get(), centideg, &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        self.recv_for(motor_id)
    }

    /// Closed-loop multi-turn position control with max-speed cap (`0xA4`).
    ///
    /// `position_centideg` is a signed absolute angle in motor-frame `0.01 deg`.
    /// `max_speed_centideg_per_s` is unsigned (motor picks the sign of motion).
    /// The reply payload is **State2** (same layout as `0x9C`); use
    /// [`parse_state2_from_response`](Self::parse_state2_from_response) to recover
    /// (iq, speed, encoder) without a separate `0x9C` read.
    pub fn position_control_with_speed(
        &mut self,
        motor_id: MotorId,
        position_centideg: i64,
        max_speed_centideg_per_s: u32,
    ) -> Result<Response> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_position_multiturn_with_speed(
            motor_id.get(),
            position_centideg,
            max_speed_centideg_per_s,
            &mut buf,
        )?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        self.recv_for(motor_id)
    }

    /// Decode the State2 payload from any motion-control reply (`0xA1`/`0xA2`/
    /// `0xA3`/`0xA4`/...) — bypasses the strict command-code check that
    /// `parse_state2` performs.
    pub fn parse_state2_from_response(&self, resp: &Response) -> Result<MotorState2> {
        Ok(parse_state2_payload(&resp.data)?)
    }

    /// Read the motor's multi-turn absolute angle (`0x92`).
    ///
    /// Returns the signed angle in motor-frame `0.01 deg` (positive = clockwise
    /// accumulated, negative = counterclockwise). Used to anchor an absolute
    /// chirp/sweep against the motor's internal position counter.
    pub fn read_multi_turn_angle(&mut self, motor_id: MotorId) -> Result<i64> {
        let mut buf = [0u8; MAX_FRAME];
        let n = request::encode_read_multi_turn_angle(motor_id.get(), &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        let resp = self.recv_for(motor_id)?;
        Ok(parse_multi_turn_angle(resp.command, &resp.data)?)
    }
}
