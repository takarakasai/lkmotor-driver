//! Synchronous serial driver for the MG4005.
//!
//! The driver is a thin wrapper around `serialport::SerialPort`: it owns the
//! transmit/receive buffers, runs the protocol-layer codec, and polls for a
//! complete reply within a deadline.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use mg4005_protocol::frame::{DecodeError, MAX_FRAME, try_decode};
use mg4005_protocol::request;
use mg4005_protocol::response::{MotorState1, MotorState2, parse_state1, parse_state2};

use crate::error::{Error, Result};
use crate::motor_id::MotorId;

/// Default per-byte read timeout used when polling for a response.
const READ_POLL_TIMEOUT: Duration = Duration::from_millis(20);

/// An owned response frame returned from [`Mg4005::transact`].
#[derive(Debug, Clone)]
pub struct Response {
    pub command: u8,
    pub motor_id: u8,
    pub data: Vec<u8>,
}

pub struct Mg4005 {
    port: Box<dyn serialport::SerialPort>,
    rx_buf: Vec<u8>,
    response_timeout: Duration,
}

impl Mg4005 {
    /// Open the serial port and prepare the driver.
    pub fn open(device: &str, baud: u32, response_timeout: Duration) -> Result<Self> {
        let port = serialport::new(device, baud)
            .timeout(READ_POLL_TIMEOUT)
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None)
            .open()?;
        log::info!("MG4005: opened {} @ {} baud", device, baud);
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
        let n = mg4005_protocol::frame::encode(command, motor_id.get(), data, &mut buf)?;
        self.port.write_all(&buf[..n])?;
        self.port.flush()?;
        log::debug!(
            "MG4005 TX: cmd=0x{:02X} id={} len={}",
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
            // Try to consume one frame from the buffer.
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
                            "MG4005 RX: cmd=0x{:02X} id={} len={}",
                            resp.command,
                            resp.motor_id,
                            resp.data.len()
                        );
                        return Ok(resp);
                    } else {
                        log::warn!(
                            "MG4005: dropping unsolicited frame cmd=0x{:02X} id={}",
                            resp.command,
                            resp.motor_id
                        );
                        // Loop and try the next frame.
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

            // Pull more bytes off the wire.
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
}
