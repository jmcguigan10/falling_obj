use crate::behaviors::{falling_solid_step, gas_step, liquid_step, rigid_solid_step, solid_step};
use crate::cell_properties::StateofMatter;
use crate::constants::{SCALE, SSCALE};
use crate::controller::Controller;
use macroquad::prelude::{Color, Vec3, draw_poly};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CellState {
    Air = 1,
    Water = 2,
    Stone = 3,
    BedRock = 4,
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub cellstate: CellState,
    pub tick: bool,
    pub active: bool,
    pub is_wet: bool,
    pub inertial_res: f32,
    pub viscosity: u8,
    pub mass: f32,
    pub variation: f32,
    pub color: Vec3,
    pub stateofmatter: StateofMatter,
}

impl Cell {
    pub fn default(cellstate: CellState) -> Self {
        let properties = cellstate.properties();
        Cell {
            cellstate,
            inertial_res: properties.inertial_res,
            variation: properties.variation,
            tick: false,
            active: true,
            mass: properties.mass,
            viscosity: properties.viscosity,
            color: properties.color,
            is_wet: false,
            stateofmatter: properties.matter,
        }
    }

    pub fn step(&self, ctrl: Controller) {
        match self.cellstate {
            CellState::Air => false,
            _ => match self.stateofmatter {
                StateofMatter::Gas => gas_step(*self, ctrl),
                StateofMatter::Solid => solid_step(*self, ctrl),
                StateofMatter::FallingSolid => falling_solid_step(*self, ctrl),
                StateofMatter::Liquid => liquid_step(*self, ctrl),
                StateofMatter::Static => false,
                StateofMatter::RigidSolid => rigid_solid_step(*self, ctrl),
            },
        };
    }

    pub fn draw(&self, x: i32, y: i32) {
        self.cellstate.draw(x, y, *self)
    }

    pub fn wake(&mut self) {
        self.active = true;
    }

    pub fn is_solid(&self) -> bool {
        self.stateofmatter == StateofMatter::Solid
            || self.stateofmatter == StateofMatter::FallingSolid
            || self.stateofmatter == StateofMatter::Static
            || self.stateofmatter == StateofMatter::RigidSolid
    }
    pub fn is_liquid(&self) -> bool {
        self.stateofmatter == StateofMatter::Liquid
    }
    pub fn is_gas(&self) -> bool {
        self.stateofmatter == StateofMatter::Gas
    }
    pub fn is_static(&self) -> bool {
        self.stateofmatter == StateofMatter::Static
    }
}

impl CellState {
    pub fn draw(&self, x: i32, y: i32, cell: Cell) {
        if cell.cellstate == CellState::Air {
            return;
        }

        draw_poly(
            x as f32 * SCALE,
            y as f32 * SCALE,
            4,
            SSCALE,
            45.0,
            Color::new(
                cell.color.x + cell.variation,
                cell.color.y + cell.variation,
                cell.color.z + cell.variation,
                1.0,
            ),
        )
    }

    pub fn wet(&self, color: Vec3) -> Vec3 {
        match self {
            CellState::Water => color * 0.8,
            _ => color,
        }
    }
}
