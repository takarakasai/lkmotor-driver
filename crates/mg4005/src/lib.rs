//! High-level driver for the LKMTech MG4005 servo motor over RS485.
//!
//! ```no_run
//! use std::time::Duration;
//! use mg4005::{Mg4005, MotorId};
//! use mg4005::protocol::Command;
//!
//! let mut motor = Mg4005::open("/dev/ttyUSB0", 115_200, Duration::from_millis(50)).unwrap();
//! let state = motor.read_state2(MotorId::new(1).unwrap()).unwrap();
//! println!("speed = {} deg/s", state.speed_deg_per_s);
//! ```

pub mod driver;
pub mod error;
pub mod motor_id;

pub use driver::Mg4005;
pub use error::{Error, Result};
pub use motor_id::MotorId;

/// Re-export of the protocol crate for users who want to drop down to raw frames.
pub use mg4005_protocol as protocol;
