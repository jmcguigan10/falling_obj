use crate::cell::CellState;
use crate::constants::{BEDROCK_COLOR, SKY, STONE_COLOR, WATER_COLOR};
use macroquad::prelude::Vec3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateofMatter {
    Solid = 0,
    FallingSolid = 1,
    Liquid = 2,
    Gas = 3,
    Static = 4,
    RigidSolid = 5,
}

#[derive(Clone, Copy)]
pub struct CellProperties {
    pub label: &'static str,
    pub matter: StateofMatter,
    pub variation: f32,
    pub inertial_res: f32,
    pub mass: f32,
    pub viscosity: u8,
    pub color: Vec3,
}

impl CellState {
    // Material data lives in one place so the sim rules and UI labels do not drift apart.
    pub const fn properties(self) -> CellProperties {
        match self {
            CellState::Air => CellProperties {
                label: "Air",
                matter: StateofMatter::Gas,
                variation: 0.0,
                inertial_res: 0.0,
                mass: 0.0,
                viscosity: 0,
                color: SKY,
            },
            CellState::Water => CellProperties {
                label: "Water",
                matter: StateofMatter::Liquid,
                variation: 0.0,
                inertial_res: 0.0,
                mass: 1.0,
                viscosity: 25,
                color: WATER_COLOR,
            },
            CellState::Stone => CellProperties {
                label: "Stone",
                matter: StateofMatter::RigidSolid,
                variation: 0.0,
                inertial_res: 0.0,
                mass: 0.0,
                viscosity: 0,
                color: STONE_COLOR,
            },
            CellState::BedRock => CellProperties {
                label: "Bedrock",
                matter: StateofMatter::Static,
                variation: 0.0,
                inertial_res: 1.0,
                mass: 0.0,
                viscosity: 0,
                color: BEDROCK_COLOR,
            },
        }
    }
}
