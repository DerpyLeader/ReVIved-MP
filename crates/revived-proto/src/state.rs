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

use crate::codec::{Error, Reader, Result, Writer};

impl PlayerState {
    /// Bytes on the wire: 53 on foot, 129 in a vehicle.
    pub fn encoded_len(&self) -> usize {
        53 + if self.vehicle.is_some() { 76 } else { 0 }
    }

    pub fn encode(&self, w: &mut Writer) {
        let mut f = self.flags;
        if self.vehicle.is_some() {
            f |= flags::IN_VEHICLE;
        } else {
            f &= !flags::IN_VEHICLE;
        }
        w.u16(f);
        w.f64s(&self.pos);
        w.f32(self.heading);
        w.f32s(&self.vel);
        w.u8(self.move_mode as u8);
        w.u32(self.model);
        w.u8(self.health);
        w.u8(self.armor);
        w.u32(self.weapon);
        if let Some(v) = &self.vehicle {
            w.u32(v.model);
            w.u8(v.veh_type);
            w.u8(v.seat);
            w.f64s(&v.pos);
            w.f32s(&v.rot);
            w.f32s(&v.vel);
            w.f32s(&v.angvel);
            w.f32(v.steer);
            w.u8(v.throttle);
            w.u8(v.brake);
        }
    }

    pub fn decode(r: &mut Reader) -> Result<Self> {
        let flags = r.u16()?;
        let mut s = PlayerState {
            flags,
            pos: r.f64s()?,
            heading: r.f32()?,
            vel: r.f32s()?,
            move_mode: MoveMode::from_u8(r.u8()?).ok_or(Error::BadValue("move"))?,
            model: r.u32()?,
            health: r.u8()?,
            armor: r.u8()?,
            weapon: r.u32()?,
            vehicle: None,
        };
        if flags & flags::IN_VEHICLE != 0 {
            s.vehicle = Some(VehicleState {
                model: r.u32()?,
                veh_type: r.u8()?,
                seat: r.u8()?,
                pos: r.f64s()?,
                rot: r.f32s()?,
                vel: r.f32s()?,
                angvel: r.f32s()?,
                steer: r.f32()?,
                throttle: r.u8()?,
                brake: r.u8()?,
            });
        }
        Ok(s)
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

    fn round_trip(s: &PlayerState) -> PlayerState {
        let mut w = Writer::default();
        s.encode(&mut w);
        assert_eq!(w.buf.len(), s.encoded_len());
        let mut r = Reader::new(&w.buf);
        let out = PlayerState::decode(&mut r).unwrap();
        assert_eq!(r.remaining(), 0);
        out
    }

    #[test]
    fn encode_round_trips_on_foot_and_in_vehicle() {
        let mut s = PlayerState {
            pos: [-1234.5, 6789.25, 31.0],
            heading: 1.5,
            vel: [1.0, -2.0, 0.5],
            move_mode: MoveMode::Run,
            model: 0xDEADBEEF,
            health: 200,
            armor: 50,
            weapon: 0x1234,
            ..Default::default()
        };
        s.set(flags::AIMING, true);
        assert_eq!(round_trip(&s), s);
        s.set_vehicle(Some(VehicleState {
            model: 42, veh_type: 1, seat: 0, pos: [1.0, 2.0, 3.0], rot: [0.0, 0.0, 0.0, 1.0],
            vel: [4.0, 5.0, 6.0], angvel: [0.1, 0.2, 0.3], steer: -0.5, throttle: 255, brake: 3,
        }));
        assert_eq!(round_trip(&s), s);
    }

    #[test]
    fn decode_rejects_short_and_bad_move() {
        let mut w = Writer::default();
        PlayerState::default().encode(&mut w);
        assert_eq!(PlayerState::decode(&mut Reader::new(&w.buf[..20])), Err(Error::Short));
        w.buf[2 + 24 + 4 + 12] = 99;
        assert_eq!(PlayerState::decode(&mut Reader::new(&w.buf)), Err(Error::BadValue("move")));
    }
}
