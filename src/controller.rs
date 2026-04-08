use crate::cell::Cell;
use crate::constants::BEDROCK;
use crate::world::World;

pub struct Controller<'sandy> {
    pub x: i32,
    pub y: i32,
    pub world: &'sandy mut World,
}

impl<'sandy> Controller<'sandy> {
    pub fn wake_cell(&mut self, x: i32, y: i32) {
        self.world.wake_cell(x, y);
    }

    pub fn wake_cells(&mut self, x: i32, y: i32) {
        self.world.wake_neighbors(x, y);
    }

    pub fn sleep_cell(&mut self) {
        let i = self.world.get_idx(self.x, self.y);
        // Sleeping only marks the CA cell inactive; neighbor writes wake it again.
        self.world.cells[i].active = false;
    }

    pub fn get_rel_cell(&mut self, delta_x: i32, delta_y: i32) -> Cell {
        let (x, y) = (self.x + delta_x, self.y + delta_y);
        if self.world.outof_bounds(x, y) {
            return BEDROCK;
        }
        self.world.get_cell(x, y)
    }

    pub fn set_rel_cell(&mut self, cell: Cell, delta_x: i32, delta_y: i32) {
        let (x, y) = (self.x + delta_x, self.y + delta_y);
        self.world.set_material_cell(x, y, cell);
    }

    pub fn swap_rel_cells(&mut self, delta_x: i32, delta_y: i32) {
        let swapee = self.get_rel_cell(delta_x, delta_y);
        let swaper = self.get_rel_cell(0, 0);

        self.set_rel_cell(swapee, 0, 0);
        self.set_rel_cell(swaper, delta_x, delta_y);
    }
}
