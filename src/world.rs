use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::{
    DrawTextureParams, FilterMode, Material, MaterialParams, PipelineParams, Rect, RenderTarget,
    WHITE, clear_background, draw_texture_ex, gl_use_default_material, gl_use_material,
    load_material, render_target, screen_height, screen_width,
};

use crate::cell::Cell;
use crate::constants::{AIR, DARK_BACK, FRAGMENT_SHADER, SCALE, TRANSPARENT, VERTEX_SHADER};
use crate::controller::Controller;

pub struct World {
    pub cells: Vec<Cell>,
    pub width: i32,
    pub height: i32,
    pub tick: bool,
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

        World {
            cells,
            width: sw as i32,
            height: sh as i32,
            tick: true,
            shader_buffer,
            shader,
            camera,
        }
    }

    pub fn get_idx(&self, x: i32, y: i32) -> usize {
        (x + self.width * y) as usize
    }

    pub fn get_cell(&self, x: i32, y: i32) -> Cell {
        self.cells[self.get_idx(x, y)]
    }

    pub fn outof_bounds(&self, x: i32, y: i32) -> bool {
        x < 1 || x > self.width - 1 || y < 1 || y > self.height - 1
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
        if !pause {
            let cell = self.get_cell(x, y);
            if !cell.is_static() {
                let i = self.get_idx(x, y);
                self.cells[i] = cell;

                if cell.active && self.tick != cell.tick {
                    cell.step(Controller { x, y, world: self });
                }
            }
        }
    }

    pub fn tick(&mut self, pause: bool, tpf: u8) {
        (0..tpf).for_each(|_| {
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

            self.tick = !self.tick;
        });
    }
}
