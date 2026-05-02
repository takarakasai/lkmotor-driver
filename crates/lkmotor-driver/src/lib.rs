//! High-level driver for the LKMTech V3 servo motor family (MG / MS / RMD-X)
//! over RS485.
//!
//! ```no_run
//! use std::time::Duration;
//! use lkmotor_driver::{Rs485Driver, MotorId};
//! use lkmotor_driver::protocol::Command;
//!
//! let mut motor = Rs485Driver::open("/dev/ttyUSB0", 115_200, Duration::from_millis(50)).unwrap();
//! let state = motor.read_state2(MotorId::new(1).unwrap()).unwrap();
//! println!("speed = {} deg/s", state.speed_deg_per_s);
//! ```

pub mod driver;
pub mod error;
pub mod motor;
pub mod motor_id;

pub use driver::{Response, Rs485Driver};
pub use error::{Error, Result};
pub use motor::{ErrorFlags, Motor, MotorConfig, MotorFeedback, MotorStatus};
pub use motor_id::MotorId;

/// Re-export of the protocol crate for users who want to drop down to raw frames.
pub use lkmotor_protocol as protocol;
