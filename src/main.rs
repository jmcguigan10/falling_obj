pub mod behaviors;
pub mod cell;
pub mod cell_properties;
pub mod constants;
pub mod controller;
pub mod random_utils;
pub mod rigid_body;
pub mod world;

use cell::CellState;
use constants::SCALE;
use macroquad::prelude::{
    Color, Conf, KeyCode, MouseButton, WHITE, draw_rectangle, draw_text, is_key_pressed,
    is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released, mouse_position,
    mouse_wheel, next_frame,
};
use world::World;

fn window_conf() -> Conf {
    Conf {
        window_title: "falling_obj".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        sample_count: 1,
        ..Default::default()
    }
}

fn paint_material_at(world: &mut World, x: i32, y: i32, radius: i32, state: CellState) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy > radius * radius {
                continue;
            }

            let px = x + dx;
            let py = y + dy;

            if px < 0 || px >= world.width || py < 0 || py >= world.height {
                continue;
            }

            world.paint_state(px, py, state);
        }
    }
}

fn paint_stone_at(world: &mut World, x: i32, y: i32, radius: i32, body_id: u32) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy > radius * radius {
                continue;
            }

            let px = x + dx;
            let py = y + dy;

            if px < 0 || px >= world.width || py < 0 || py >= world.height {
                continue;
            }

            if world.is_border_cell(px, py) {
                continue;
            }

            world.add_stone_cell_to_body(body_id, px, py);
        }
    }
}

fn mouse_cell() -> (i32, i32) {
    let (mx, my) = mouse_position();
    ((mx / SCALE) as i32, (my / SCALE) as i32)
}

fn selected_name(state: CellState) -> &'static str {
    state.properties().label
}

fn draw_ui(selected: CellState, paused: bool, brush_radius: i32) {
    draw_rectangle(12.0, 12.0, 360.0, 96.0, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_text(
        &format!(
            "1 Water  2 Stone  3 Air  4 BedRock  Space Pause\nLeft paint  Right erase  Wheel brush  C clear\nSelected: {}   Brush: {}   Paused: {}",
            selected_name(selected),
            brush_radius,
            paused
        ),
        24.0,
        38.0,
        24.0,
        WHITE,
    );
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world = World::new();
    let mut selected = CellState::Water;
    let mut paused = false;
    let mut brush_radius = 3;
    let mut active_stone_body = None;

    loop {
        if is_key_pressed(KeyCode::Key1) {
            selected = CellState::Water;
            active_stone_body = None;
        }
        if is_key_pressed(KeyCode::Key2) {
            selected = CellState::Stone;
        }
        if is_key_pressed(KeyCode::Key3) {
            selected = CellState::Air;
            active_stone_body = None;
        }
        if is_key_pressed(KeyCode::Key4) {
            selected = CellState::BedRock;
            active_stone_body = None;
        }
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }
        if is_key_pressed(KeyCode::C) {
            world.reset();
            active_stone_body = None;
        }

        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            brush_radius = (brush_radius + wheel_y as i32).clamp(1, 20);
        }

        let (mx, my) = mouse_cell();
        if selected == CellState::Stone && is_mouse_button_pressed(MouseButton::Left) {
            active_stone_body = Some(world.begin_stone_body());
        }
        if is_mouse_button_released(MouseButton::Left) {
            active_stone_body = None;
        }

        if is_mouse_button_down(MouseButton::Left) {
            if selected == CellState::Stone {
                let body_id = active_stone_body.get_or_insert_with(|| world.begin_stone_body());
                paint_stone_at(&mut world, mx, my, brush_radius, *body_id);
            } else {
                paint_material_at(&mut world, mx, my, brush_radius, selected);
            }
        }
        if is_mouse_button_down(MouseButton::Right) {
            active_stone_body = None;
            paint_material_at(&mut world, mx, my, brush_radius, CellState::Air);
        }

        world.tick(paused, 1);
        world.draw();
        draw_ui(selected, paused, brush_radius);

        next_frame().await;
    }
}
