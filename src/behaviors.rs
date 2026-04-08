use crate::cell::{Cell, CellState};
use crate::controller::Controller;
use crate::random_utils::{inertial_res_check, random_dir};

// The sim currently uses immediate in-place neighbor swaps rather than the older velocity path.
fn move_current_cell(ctrl: &mut Controller, cell: Cell, delta_x: i32, delta_y: i32) {
    let displaced = ctrl.get_rel_cell(delta_x, delta_y);
    ctrl.set_rel_cell(displaced, 0, 0);
    ctrl.set_rel_cell(cell, delta_x, delta_y);
}

pub fn solid_step(cell: Cell, mut ctrl: Controller) -> bool {
    let _ = cell;
    ctrl.sleep_cell();
    false
}

pub fn falling_solid_step(cell: Cell, mut ctrl: Controller) -> bool {
    let below = ctrl.get_rel_cell(0, 1);
    if below.is_gas() {
        move_current_cell(&mut ctrl, cell, 0, 1);
        return true;
    };

    if below.is_liquid() {
        let dir = random_dir();
        let c = ctrl.get_rel_cell(dir, 0);
        if c.is_gas() {
            ctrl.set_rel_cell(c, 0, 0);
            ctrl.set_rel_cell(below, dir, 0);
            ctrl.set_rel_cell(cell, 0, 1);
        } else {
            move_current_cell(&mut ctrl, cell, 0, 1);
        }

        return true;
    }

    if inertial_res_check(cell.inertial_res) {
        let dir = random_dir();
        let c = ctrl.get_rel_cell(dir, 1);
        if c.is_gas() {
            move_current_cell(&mut ctrl, cell, dir, 1);

            return true;
        };
    }

    ctrl.sleep_cell();

    return false;
}

pub fn liquid_step(cell: Cell, mut ctrl: Controller) -> bool {
    let mut wet = |x: i32, y: i32| {
        let to_wet = ctrl.get_rel_cell(x, y);
        if !to_wet.is_wet && to_wet.is_solid() {
            let color = cell.cellstate.wet(to_wet.color);
            ctrl.set_rel_cell(
                Cell {
                    color,
                    is_wet: true,
                    ..to_wet
                },
                x,
                y,
            )
        }
    };

    wet(0, -1);
    wet(0, 1);
    wet(-1, 0);
    wet(1, 0);

    let below = ctrl.get_rel_cell(0, 1);
    if !below.is_solid() && below.mass < cell.mass {
        move_current_cell(&mut ctrl, cell, 0, 1);
        return true;
    };

    let mut water_check = |dir: i32| {
        let c = ctrl.get_rel_cell(dir, 1);
        if !c.is_solid() && c.mass < cell.mass {
            move_current_cell(&mut ctrl, cell, dir, 1);
            return true;
        } else {
            let mut found = 0;
            for i in 1..(cell.viscosity as i32) {
                let spot = i * dir;

                let cc = ctrl.get_rel_cell(spot, 0);
                if (cc.is_liquid() || cc.cellstate == CellState::Air) && cc.mass <= cell.mass {
                    found = spot;
                    let c1 = ctrl.get_rel_cell(spot, 1);
                    if !c1.is_solid() && c1.mass < cell.mass {
                        break;
                    }
                } else {
                    break;
                }
            }
            if found != 0 {
                let c = ctrl.get_rel_cell(found, 0);
                if c.cellstate == cell.cellstate {
                    return true;
                }
                move_current_cell(&mut ctrl, cell, found, 0);
                return true;
            }
        }
        false
    };

    let d = random_dir();
    if water_check(d) {
        return true;
    }

    if water_check(-d) {
        return true;
    }

    ctrl.sleep_cell();

    false
}

pub fn gas_step(cell: Cell, mut ctrl: Controller) -> bool {
    let v = -1;
    let d = random_dir();
    let above_d = ctrl.get_rel_cell(d, v);
    if !above_d.is_solid() && above_d.is_gas() && above_d.cellstate != cell.cellstate {
        move_current_cell(&mut ctrl, cell, d, v);
        return true;
    }

    let above = ctrl.get_rel_cell(0, v);
    if !above.is_solid() && above.is_gas() && above.cellstate != cell.cellstate {
        move_current_cell(&mut ctrl, cell, 0, v);
        return true;
    }

    let d = random_dir();
    let side = ctrl.get_rel_cell(d, 0);
    if !side.is_solid() {
        move_current_cell(&mut ctrl, cell, d, 0);
        return true;
    }

    ctrl.sleep_cell();
    false
}
