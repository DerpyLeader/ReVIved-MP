//! revived-proto: wire protocol v0 (docs/protocol.md). Owner: Agent B (task B90).
//!
//! Hand-written little-endian encoding, no serde on the wire. Any wire change bumps [`PROTO`] in
//! the same commit as docs/protocol.md.

mod codec;
mod packet;
mod state;

pub use codec::{Error, Reader, Result, Writer};
pub use packet::*;
pub use state::{flags, MoveMode, PlayerState, VehicleState};
