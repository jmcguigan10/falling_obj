use std::collections::{HashMap, HashSet, VecDeque};

use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::{
    DrawTextureParams, FilterMode, Material, MaterialParams, PipelineParams, Rect, RenderTarget,
    WHITE, clear_background, draw_texture_ex, gl_use_default_material, gl_use_material,
    load_material, render_target, screen_height, screen_width,
};

use crate::cell::{Cell, CellState};
use crate::constants::{AIR, DARK_BACK, FRAGMENT_SHADER, SCALE, TRANSPARENT, VERTEX_SHADER};
use crate::controller::Controller;
use crate::random_utils::{inertial_res_check, random_dir};
use crate::rigid_body::RigidBody;

enum BodyMotion {
    Translate(i32, i32),
    Rotate { pivot: (i32, i32), clockwise: bool },
}

struct BodyProposal {
    body_id: u32,
    motion: BodyMotion,
    targets: Vec<(i32, i32)>,
}

pub struct World {
    pub cells: Vec<Cell>,
    pub width: i32,
    pub height: i32,
    pub tick: bool,
    pub rigid_bodies: Vec<RigidBody>,
    pub body_grid: Vec<Option<u32>>,
    pub next_body_id: u32,
    pub shader_buffer: RenderTarget,
    pub shader: Material,
    pub camera: Camera2D,
}

impl World {
    pub fn new() -> Self {
        let (sw, sh) = (screen_width() / SCALE, screen_height() / SCALE);
        let cells = vec![AIR; (sw * sh) as usize];

        let shader_buffer = render_target(screen_width() as u32, screen_height() as u32);
        shader_buffer.texture.set_filter(FilterMode::Nearest);
        let shader = load_material(
            &VERTEX_SHADER,
            &FRAGMENT_SHADER,
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::DestinationAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .unwrap();

        let camera = Camera2D {
            render_target: Some(shader_buffer),
            ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, screen_width(), screen_height()))
        };

        let mut world = World {
            body_grid: vec![None; cells.len()],
            rigid_bodies: Vec::new(),
            next_body_id: 1,
            cells,
            width: sw as i32,
            height: sh as i32,
            tick: true,
            shader_buffer,
            shader,
            camera,
        };
        world.reset();
        world
    }

    pub fn get_idx(&self, x: i32, y: i32) -> usize {
        (x + self.width * y) as usize
    }

    pub fn outof_bounds(&self, x: i32, y: i32) -> bool {
        x < 1 || x > self.width - 1 || y < 1 || y > self.height - 1
    }

    pub fn is_border_cell(&self, x: i32, y: i32) -> bool {
        x <= 0 || x >= self.width - 1 || y <= 0 || y >= self.height - 1
    }

    pub fn fresh_cell(&self, state: CellState) -> Cell {
        Cell {
            tick: !self.tick,
            active: true,
            ..Cell::default(state)
        }
    }

    pub fn get_material_cell(&self, x: i32, y: i32) -> Cell {
        self.cells[self.get_idx(x, y)]
    }

    pub fn body_id_at(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return None;
        }

        self.body_grid[self.get_idx(x, y)]
    }

    pub fn get_cell(&self, x: i32, y: i32) -> Cell {
        if self.body_id_at(x, y).is_some() {
            return Cell::default(CellState::Stone);
        }

        self.get_material_cell(x, y)
    }

    pub fn wake_cell(&mut self, x: i32, y: i32) {
        if !self.outof_bounds(x, y) && self.body_id_at(x, y).is_none() {
            let i = self.get_idx(x, y);
            self.cells[i].wake();
        }
    }

    pub fn wake_neighbors(&mut self, x: i32, y: i32) {
        self.wake_cell(x - 1, y);
        self.wake_cell(x + 1, y);
        self.wake_cell(x, y - 1);
        self.wake_cell(x, y + 1);
    }

    pub fn set_material_cell(&mut self, x: i32, y: i32, cell: Cell) {
        if self.outof_bounds(x, y) || self.body_id_at(x, y).is_some() {
            return;
        }

        let i = self.get_idx(x, y);
        self.cells[i] = cell;
        self.cells[i].tick = self.tick;
        self.wake_neighbors(x, y);
    }

    fn set_material_state(&mut self, x: i32, y: i32, state: CellState) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }

        let i = self.get_idx(x, y);
        self.cells[i] = self.fresh_cell(state);
        self.wake_neighbors(x, y);
    }

    fn clear_material_to_air(&mut self, x: i32, y: i32) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }

        let i = self.get_idx(x, y);
        self.cells[i] = AIR;
        self.cells[i].tick = self.tick;
        self.wake_neighbors(x, y);
    }

    fn allocate_body_id(&mut self) -> u32 {
        let id = self.next_body_id;
        self.next_body_id += 1;
        id
    }

    fn body_index(&self, body_id: u32) -> Option<usize> {
        self.rigid_bodies.iter().position(|body| body.id == body_id)
    }

    fn normalize_body_cells(cells: &mut Vec<(i32, i32)>) {
        cells.sort_unstable();
        cells.dedup();
    }

    fn rebuild_body_grid(&mut self) {
        self.body_grid.fill(None);

        for body in &self.rigid_bodies {
            for &(x, y) in &body.cells {
                if x >= 0 && x < self.width && y >= 0 && y < self.height {
                    let i = self.get_idx(x, y);
                    self.body_grid[i] = Some(body.id);
                }
            }
        }
    }

    fn neighbor_body_ids(&self, x: i32, y: i32) -> Vec<u32> {
        let mut ids = Vec::new();
        let mut seen = HashSet::new();

        for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            if let Some(body_id) = self.body_id_at(x + dx, y + dy) {
                if seen.insert(body_id) {
                    ids.push(body_id);
                }
            }
        }

        ids
    }

    fn merge_bodies(&mut self, primary_id: u32, other_ids: &[u32], new_cell: (i32, i32)) {
        let mut merged_cells = vec![new_cell];

        if let Some(primary_index) = self.body_index(primary_id) {
            merged_cells.extend(self.rigid_bodies[primary_index].cells.iter().copied());
        }

        for body_id in other_ids {
            if let Some(body_index) = self.body_index(*body_id) {
                merged_cells.extend(self.rigid_bodies[body_index].cells.iter().copied());
            }
        }

        Self::normalize_body_cells(&mut merged_cells);
        self.rigid_bodies
            .retain(|body| body.id == primary_id || !other_ids.contains(&body.id));

        if let Some(primary_index) = self.body_index(primary_id) {
            self.rigid_bodies[primary_index].cells = merged_cells;
            self.rigid_bodies[primary_index].active = true;
        }
    }

    fn add_stone_cell(&mut self, x: i32, y: i32) {
        if self.body_id_at(x, y).is_some() {
            return;
        }

        self.clear_material_to_air(x, y);

        let adjacent_ids = self.neighbor_body_ids(x, y);
        match adjacent_ids.split_first() {
            None => {
                let body_id = self.allocate_body_id();
                self.rigid_bodies
                    .push(RigidBody::new(body_id, vec![(x, y)]));
            }
            Some((&primary_id, [])) => {
                if let Some(primary_index) = self.body_index(primary_id) {
                    self.rigid_bodies[primary_index].cells.push((x, y));
                    Self::normalize_body_cells(&mut self.rigid_bodies[primary_index].cells);
                    self.rigid_bodies[primary_index].active = true;
                }
            }
            Some((&primary_id, others)) => self.merge_bodies(primary_id, others, (x, y)),
        }

        self.rebuild_body_grid();
        self.wake_neighbors(x, y);
    }

    fn split_body_components(&mut self, body_id: u32) {
        let Some(body_index) = self.body_index(body_id) else {
            return;
        };

        let body_cells = self.rigid_bodies[body_index].cells.clone();
        let mut remaining = body_cells.iter().copied().collect::<HashSet<_>>();
        let mut components = Vec::new();

        while let Some(&start) = remaining.iter().next() {
            let mut frontier = VecDeque::from([start]);
            let mut component = Vec::new();
            remaining.remove(&start);

            while let Some((x, y)) = frontier.pop_front() {
                component.push((x, y));

                for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                    let next = (x + dx, y + dy);
                    if remaining.remove(&next) {
                        frontier.push_back(next);
                    }
                }
            }

            Self::normalize_body_cells(&mut component);
            components.push(component);
        }

        if components.is_empty() {
            self.rigid_bodies.remove(body_index);
            return;
        }

        self.rigid_bodies[body_index].cells = components.remove(0);
        self.rigid_bodies[body_index].active = true;

        for component in components {
            let body_id = self.allocate_body_id();
            self.rigid_bodies.push(RigidBody::new(body_id, component));
        }
    }

    fn remove_stone_cell(&mut self, x: i32, y: i32) {
        let Some(body_id) = self.body_id_at(x, y) else {
            return;
        };
        let Some(body_index) = self.body_index(body_id) else {
            return;
        };

        self.rigid_bodies[body_index]
            .cells
            .retain(|position| *position != (x, y));

        if self.rigid_bodies[body_index].cells.is_empty() {
            self.rigid_bodies.remove(body_index);
        } else {
            self.split_body_components(body_id);
        }

        self.rebuild_body_grid();
        self.wake_neighbors(x, y);
    }

    pub fn reset(&mut self) {
        self.rigid_bodies.clear();
        self.body_grid.fill(None);

        for y in 0..self.height {
            for x in 0..self.width {
                let state = if self.is_border_cell(x, y) {
                    CellState::BedRock
                } else {
                    CellState::Air
                };
                let i = self.get_idx(x, y);
                self.cells[i] = self.fresh_cell(state);
            }
        }
    }

    pub fn paint_state(&mut self, x: i32, y: i32, state: CellState) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height || self.is_border_cell(x, y) {
            return;
        }

        match state {
            CellState::Stone => self.add_stone_cell(x, y),
            _ => {
                self.remove_stone_cell(x, y);
                self.set_material_state(x, y, state);
            }
        }
    }

    fn can_place_body(
        &self,
        body_id: u32,
        current_positions: &HashSet<(i32, i32)>,
        targets: &[(i32, i32)],
    ) -> bool {
        targets.iter().all(|&(x, y)| {
            if self.outof_bounds(x, y) {
                return false;
            }

            if current_positions.contains(&(x, y)) {
                return true;
            }

            if let Some(other_body_id) = self.body_id_at(x, y) {
                if other_body_id != body_id {
                    return false;
                }
            }

            let target_cell = self.get_material_cell(x, y);
            target_cell.is_gas() || target_cell.is_liquid()
        })
    }

    fn body_supports(&self, body: &RigidBody) -> Vec<(i32, i32)> {
        let body_positions = body.cells.iter().copied().collect::<HashSet<_>>();
        let mut supports = body
            .cells
            .iter()
            .copied()
            .filter(|&(x, y)| {
                let below = (x, y + 1);
                if body_positions.contains(&below) {
                    return false;
                }

                if let Some(other_body_id) = self.body_id_at(below.0, below.1) {
                    return other_body_id != body.id;
                }

                self.get_material_cell(below.0, below.1).is_solid()
            })
            .collect::<Vec<_>>();
        supports.sort_unstable();
        supports
    }

    fn center_of_mass_x(body: &RigidBody) -> f32 {
        let total = body.cells.iter().map(|(x, _)| *x as f32).sum::<f32>();
        total / body.cells.len() as f32
    }

    fn rotated_targets(
        &self,
        body: &RigidBody,
        pivot: (i32, i32),
        clockwise: bool,
    ) -> Option<Vec<(i32, i32)>> {
        let current_positions = body.cells.iter().copied().collect::<HashSet<_>>();
        let targets = body
            .cells
            .iter()
            .map(|&(x, y)| {
                let rel_x = x - pivot.0;
                let rel_y = y - pivot.1;
                if clockwise {
                    (pivot.0 - rel_y, pivot.1 + rel_x)
                } else {
                    (pivot.0 + rel_y, pivot.1 - rel_x)
                }
            })
            .collect::<Vec<_>>();

        if self.can_place_body(body.id, &current_positions, &targets) {
            Some(targets)
        } else {
            None
        }
    }

    fn rotation_proposal(&self, body: &RigidBody) -> Option<BodyProposal> {
        let supports = self.body_supports(body);
        if supports.is_empty() {
            return None;
        }

        let min_support_x = supports.iter().map(|(x, _)| *x).min()?;
        let max_support_x = supports.iter().map(|(x, _)| *x).max()?;
        let com_x = Self::center_of_mass_x(body);

        if com_x > max_support_x as f32 {
            let pivot = supports
                .iter()
                .copied()
                .filter(|(x, _)| *x == max_support_x)
                .max_by_key(|(_, y)| *y)?;
            let targets = self.rotated_targets(body, pivot, false)?;
            return Some(BodyProposal {
                body_id: body.id,
                motion: BodyMotion::Rotate {
                    pivot,
                    clockwise: false,
                },
                targets,
            });
        }

        if com_x < min_support_x as f32 {
            let pivot = supports
                .iter()
                .copied()
                .filter(|(x, _)| *x == min_support_x)
                .max_by_key(|(_, y)| *y)?;
            let targets = self.rotated_targets(body, pivot, true)?;
            return Some(BodyProposal {
                body_id: body.id,
                motion: BodyMotion::Rotate {
                    pivot,
                    clockwise: true,
                },
                targets,
            });
        }

        None
    }

    fn translation_proposal(
        &self,
        body: &RigidBody,
        delta_x: i32,
        delta_y: i32,
    ) -> Option<BodyProposal> {
        let current_positions = body.cells.iter().copied().collect::<HashSet<_>>();
        let targets = body
            .cells
            .iter()
            .map(|&(x, y)| (x + delta_x, y + delta_y))
            .collect::<Vec<_>>();

        if self.can_place_body(body.id, &current_positions, &targets) {
            Some(BodyProposal {
                body_id: body.id,
                motion: BodyMotion::Translate(delta_x, delta_y),
                targets,
            })
        } else {
            None
        }
    }

    fn propose_body_motion(&self, body: &RigidBody) -> Option<BodyProposal> {
        if let Some(proposal) = self.translation_proposal(body, 0, 1) {
            return Some(proposal);
        }

        if let Some(proposal) = self.rotation_proposal(body) {
            return Some(proposal);
        }

        let stone_inertia = CellState::Stone.properties().inertial_res;
        if inertial_res_check(stone_inertia) {
            let dir = random_dir();
            if let Some(proposal) = self.translation_proposal(body, dir, 1) {
                return Some(proposal);
            }

            if let Some(proposal) = self.translation_proposal(body, -dir, 1) {
                return Some(proposal);
            }
        }

        None
    }

    fn rigid_motion_key(motion: &BodyMotion, (x, y): (i32, i32)) -> (i32, i32, i32, i32) {
        match motion {
            BodyMotion::Translate(0, 1) => (0, x, y, 0),
            BodyMotion::Translate(1, 1) => (0, x - y, y, 0),
            BodyMotion::Translate(-1, 1) => (0, x + y, y, 0),
            BodyMotion::Translate(_, _) => (0, y, x, 0),
            BodyMotion::Rotate { pivot, clockwise } => (
                1,
                (x - pivot.0).abs() + (y - pivot.1).abs(),
                if *clockwise { x - pivot.0 } else { pivot.0 - x },
                y,
            ),
        }
    }

    fn reposition_body(&mut self, body_id: u32, targets: &[(i32, i32)], motion: &BodyMotion) {
        let Some(body_index) = self.body_index(body_id) else {
            return;
        };

        let body_cells = self.rigid_bodies[body_index].cells.clone();
        let body_positions = body_cells.iter().copied().collect::<HashSet<_>>();
        let target_positions = targets.iter().copied().collect::<HashSet<_>>();
        let mut vacated_positions = body_positions
            .iter()
            .copied()
            .filter(|position| !target_positions.contains(position))
            .collect::<Vec<_>>();
        let mut displaced_cells = target_positions
            .iter()
            .copied()
            .filter(|position| !body_positions.contains(position))
            .map(|(x, y)| ((x, y), self.get_material_cell(x, y)))
            .collect::<Vec<_>>();

        vacated_positions.sort_by_key(|position| Self::rigid_motion_key(motion, *position));
        displaced_cells.sort_by_key(|(position, _)| Self::rigid_motion_key(motion, *position));

        for (x, y) in target_positions
            .iter()
            .copied()
            .filter(|position| !body_positions.contains(position))
        {
            self.clear_material_to_air(x, y);
        }

        for &(x, y) in &vacated_positions {
            self.clear_material_to_air(x, y);
        }

        for ((x, y), (_, displaced_cell)) in vacated_positions
            .into_iter()
            .zip(displaced_cells.into_iter())
        {
            if displaced_cell.cellstate == CellState::Air {
                continue;
            }

            let i = self.get_idx(x, y);
            self.cells[i] = Cell {
                tick: self.tick,
                active: true,
                ..displaced_cell
            };
            self.wake_neighbors(x, y);
        }

        self.rigid_bodies[body_index].cells = targets.to_vec();
        Self::normalize_body_cells(&mut self.rigid_bodies[body_index].cells);
        let moved_cells = self.rigid_bodies[body_index].cells.clone();
        self.rigid_bodies[body_index].active = true;

        for (x, y) in moved_cells {
            self.wake_neighbors(x, y);
        }
    }

    fn step_bodies(&mut self) {
        if self.rigid_bodies.is_empty() {
            return;
        }

        self.rebuild_body_grid();

        let proposals = self
            .rigid_bodies
            .iter()
            .filter_map(|body| self.propose_body_motion(body))
            .collect::<Vec<_>>();

        let mut collision_counts = HashMap::new();
        for proposal in &proposals {
            for &target in &proposal.targets {
                *collision_counts.entry(target).or_insert(0usize) += 1;
            }
        }

        for body in &mut self.rigid_bodies {
            body.active = false;
        }

        for proposal in proposals.into_iter().filter(|proposal| {
            proposal
                .targets
                .iter()
                .all(|target| collision_counts.get(target) == Some(&1))
        }) {
            self.reposition_body(proposal.body_id, &proposal.targets, &proposal.motion);
        }

        self.rebuild_body_grid();
    }

    pub fn draw(&self) {
        set_camera(&self.camera);
        clear_background(TRANSPARENT);

        set_default_camera();
        clear_background(DARK_BACK);

        (0..self.height).for_each(|y| {
            (0..self.width).for_each(|x| {
                self.get_cell(x, y).draw(x, y);
            });
        });

        gl_use_material(self.shader);
        draw_texture_ex(
            self.shader_buffer.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                flip_y: true,
                ..Default::default()
            },
        );

        gl_use_default_material();
    }

    pub fn tick_cell(&mut self, x: i32, y: i32, pause: bool) {
        if pause || self.body_id_at(x, y).is_some() {
            return;
        }

        let cell = self.get_material_cell(x, y);
        if cell.is_static() {
            return;
        }

        if cell.active && self.tick != cell.tick {
            cell.step(Controller { x, y, world: self });
        }
    }

    pub fn tick(&mut self, pause: bool, tpf: u8) {
        (0..tpf).for_each(|_| {
            if !pause {
                self.step_bodies();

                (0..self.height).for_each(|y| {
                    if self.tick {
                        (0..self.width).for_each(|x| {
                            self.tick_cell(x, y, pause);
                        });
                    } else {
                        (1..self.width).for_each(|x| {
                            self.tick_cell(self.width - x, y, pause);
                        });
                    }
                });
            }

            self.tick = !self.tick;
        });
    }
}
