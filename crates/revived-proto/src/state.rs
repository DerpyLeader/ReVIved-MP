//! `PlayerState`, the per-player snapshot from docs/protocol.md.
//!
//! Plain data only. The wire encoding (encode/decode, sizes, `PROTO`) lands with B90.

/// `PlayerState.flags` bits (docs/protocol.md).
pub mod flags {
    pub const IN_VEHICLE: u16 = 1 << 0;
    pub const PAUSED: u16 = 1 << 1;
    pub const AIMING: u16 = 1 << 2;
    pub const FIRING: u16 = 1 << 3;
    pub const DEAD: u16 = 1 << 4;
    pub const JUMPING: u16 = 1 << 5;
    pub const RAGDOLL: u16 = 1 << 6;
    pub const IN_INTERIOR: u16 = 1 << 7;
}

/// `PlayerState.move` (docs/protocol.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MoveMode {
    #[default]
    Idle = 0,
    Walk = 1,
    Run = 2,
    Sprint = 3,
    Swim = 4,
    Climb = 5,
    Fall = 6,
}

impl MoveMode {
    /// Unknown values map to `None`, so a newer peer can't make us panic.
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Idle,
            1 => Self::Walk,
            2 => Self::Run,
            3 => Self::Sprint,
            4 => Self::Swim,
            5 => Self::Climb,
            6 => Self::Fall,
            _ => return None,
        })
    }
}

/// The vehicle part of `PlayerState`, present when `flags::IN_VEHICLE` is set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VehicleState {
    /// Vehicle model hash (joaat).
    pub model: u32,
    pub veh_type: u8,
    pub seat: u8,
    /// World metres.
    pub pos: [f64; 3],
    /// Quaternion (x, y, z, w).
    pub rot: [f32; 4],
    /// m/s.
    pub vel: [f32; 3],
    /// rad/s.
    pub angvel: [f32; 3],
    pub steer: f32,
    pub throttle: u8,
    pub brake: u8,
}

/// One player's state at one moment (docs/protocol.md "PlayerState").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerState {
    /// `flags::*` bits. `IN_VEHICLE` is kept in step with `vehicle` by [`PlayerState::set_vehicle`].
    pub flags: u16,
    /// World metres.
    pub pos: [f64; 3],
    /// Radians.
    pub heading: f32,
    /// m/s.
    pub vel: [f32; 3],
    pub move_mode: MoveMode,
    /// Ped model hash (joaat), 0 = unknown/default.
    pub model: u32,
    pub health: u8,
    pub armor: u8,
    /// Weapon hash, 0 = none.
    pub weapon: u32,
    pub vehicle: Option<VehicleState>,
}

impl PlayerState {
    pub fn has(&self, flag: u16) -> bool {
        self.flags & flag != 0
    }

    pub fn set(&mut self, flag: u16, on: bool) {
        if on {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
    }

    /// Sets or clears the vehicle part and the `IN_VEHICLE` flag together.
    pub fn set_vehicle(&mut self, vehicle: Option<VehicleState>) {
        self.set(flags::IN_VEHICLE, vehicle.is_some());
        self.vehicle = vehicle;
    }

    pub fn in_vehicle(&self) -> bool {
        self.vehicle.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_vehicle_stay_in_step() {
        let mut s = PlayerState::default();
        assert!(!s.has(flags::IN_VEHICLE));
        s.set_vehicle(Some(VehicleState { model: 7, ..Default::default() }));
        assert!(s.has(flags::IN_VEHICLE) && s.in_vehicle());
        s.set(flags::AIMING, true);
        s.set_vehicle(None);
        assert!(!s.has(flags::IN_VEHICLE) && s.has(flags::AIMING));
    }

    #[test]
    fn move_mode_round_trips_and_rejects_unknown() {
        for v in 0..=6u8 {
            assert_eq!(MoveMode::from_u8(v).unwrap() as u8, v);
        }
        assert_eq!(MoveMode::from_u8(7), None);
    }
}
