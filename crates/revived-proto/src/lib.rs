//! revived-proto: wire protocol v0 (docs/protocol.md). Owner: Agent B (task B90).
//!
//! For now this holds the `PlayerState` data type that the client's `GameApi` uses. Encoding,
//! messages and `PROTO` land with B90.

mod state;

pub use state::{flags, MoveMode, PlayerState, VehicleState};
