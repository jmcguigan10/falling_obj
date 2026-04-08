use crate::cell::{Cell, CellState};
use crate::constants::AIR;
use crate::controller::Controller;
use crate::random_utils::{inertial_res_check, random_dir};
use std::collections::{HashSet, VecDeque};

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

fn rigid_cluster(ctrl: &Controller) -> Vec<((i32, i32), Cell)> {
    let mut cluster = Vec::new();
    let mut frontier = VecDeque::from([(ctrl.x, ctrl.y)]);
    let mut visited = HashSet::from([(ctrl.x, ctrl.y)]);
    let tick = ctrl.world.tick;

    while let Some((x, y)) = frontier.pop_front() {
        if ctrl.world.outof_bounds(x, y) {
            continue;
        }

        let cell = ctrl.world.get_cell(x, y);
        if cell.cellstate != CellState::Stone || cell.tick == tick {
            continue;
        }

        cluster.push(((x, y), cell));

        for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            let next = (x + dx, y + dy);
            if visited.insert(next) {
                frontier.push_back(next);
            }
        }
    }

    cluster
}

fn can_move_rigid_cluster(
    ctrl: &Controller,
    cluster_cells: &[((i32, i32), Cell)],
    cluster_positions: &HashSet<(i32, i32)>,
    delta_x: i32,
    delta_y: i32,
) -> bool {
    cluster_cells.iter().all(|((x, y), _)| {
        let target = (x + delta_x, y + delta_y);
        if ctrl.world.outof_bounds(target.0, target.1) {
            return false;
        }

        if cluster_positions.contains(&target) {
            return true;
        }

        let target_cell = ctrl.world.get_cell(target.0, target.1);
        target_cell.is_gas() || target_cell.is_liquid()
    })
}

fn sleep_rigid_cluster(ctrl: &mut Controller, cluster_cells: &[((i32, i32), Cell)]) {
    for ((x, y), _) in cluster_cells {
        let i = ctrl.world.get_idx(*x, *y);
        ctrl.world.cells[i].active = false;
    }
}

fn rigid_boundary_key((x, y): (i32, i32), delta_x: i32, delta_y: i32) -> (i32, i32) {
    match (delta_x, delta_y) {
        (0, 1) => (x, y),
        (1, 1) => (x - y, y),
        (-1, 1) => (x + y, y),
        _ => (y, x),
    }
}

fn move_rigid_cluster(
    ctrl: &mut Controller,
    cluster_cells: &[((i32, i32), Cell)],
    delta_x: i32,
    delta_y: i32,
) {
    let tick = ctrl.world.tick;
    let cluster_positions = cluster_cells
        .iter()
        .map(|((x, y), _)| (*x, *y))
        .collect::<HashSet<_>>();
    let target_positions = cluster_cells
        .iter()
        .map(|((x, y), _)| (x + delta_x, y + delta_y))
        .collect::<HashSet<_>>();
    let mut vacated_positions = cluster_positions
        .iter()
        .copied()
        .filter(|position| !target_positions.contains(position))
        .collect::<Vec<_>>();
    let mut displaced_cells = target_positions
        .iter()
        .copied()
        .filter(|position| !cluster_positions.contains(position))
        .map(|(x, y)| ((x, y), ctrl.world.get_cell(x, y)))
        .collect::<Vec<_>>();

    vacated_positions.sort_by_key(|position| rigid_boundary_key(*position, delta_x, delta_y));
    displaced_cells.sort_by_key(|(position, _)| rigid_boundary_key(*position, delta_x, delta_y));

    for ((x, y), _) in cluster_cells {
        let i = ctrl.world.get_idx(*x, *y);
        ctrl.world.cells[i] = AIR;
        ctrl.world.cells[i].tick = tick;
        ctrl.wake_cells(*x, *y);
    }

    for ((x, y), (_, displaced_cell)) in vacated_positions
        .into_iter()
        .zip(displaced_cells.into_iter())
    {
        if displaced_cell.cellstate == CellState::Air {
            continue;
        }

        let i = ctrl.world.get_idx(x, y);
        ctrl.world.cells[i] = Cell {
            tick,
            active: true,
            ..displaced_cell
        };
        ctrl.wake_cells(x, y);
    }

    for ((x, y), cell) in cluster_cells {
        let target_x = x + delta_x;
        let target_y = y + delta_y;
        let i = ctrl.world.get_idx(target_x, target_y);
        ctrl.world.cells[i] = Cell {
            tick,
            active: true,
            ..*cell
        };
        ctrl.wake_cells(target_x, target_y);
    }
}

pub fn rigid_solid_step(cell: Cell, mut ctrl: Controller) -> bool {
    let cluster_cells = rigid_cluster(&ctrl);
    if cluster_cells.is_empty() {
        let _ = cell;
        return false;
    }

    let cluster_positions = cluster_cells
        .iter()
        .map(|((x, y), _)| (*x, *y))
        .collect::<HashSet<_>>();

    if can_move_rigid_cluster(&ctrl, &cluster_cells, &cluster_positions, 0, 1) {
        move_rigid_cluster(&mut ctrl, &cluster_cells, 0, 1);
        return true;
    }

    if inertial_res_check(cell.inertial_res) {
        let dir = random_dir();
        if can_move_rigid_cluster(&ctrl, &cluster_cells, &cluster_positions, dir, 1) {
            move_rigid_cluster(&mut ctrl, &cluster_cells, dir, 1);
            return true;
        }

        if can_move_rigid_cluster(&ctrl, &cluster_cells, &cluster_positions, -dir, 1) {
            move_rigid_cluster(&mut ctrl, &cluster_cells, -dir, 1);
            return true;
        }
    }

    sleep_rigid_cluster(&mut ctrl, &cluster_cells);
    false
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
