use crate::cell::{Cell, CellState};
use crate::cell_properties::CellProperties;
use macroquad::prelude::{Color, Vec3};

pub const SCALE: f32 = 5.0;
pub const SSCALE: f32 = 0.7071067812 * SCALE;

pub const SKY: Vec3 = Vec3::from_array([209.0 / 255.0, 231.0 / 255.0, 255.0 / 255.0]);
pub const DARK_BACK: Color = Color {
    r: 33.0 / 255.0,
    g: 33.0 / 255.0,
    b: 33.0 / 255.0,
    a: 1.0,
};
pub const BEDROCK_COLOR: Vec3 = Vec3::from_array([28.0 / 255.0, 28.0 / 255.0, 28.0 / 255.0]);
pub const WATER_COLOR: Vec3 = Vec3::from_array([0.0 / 255.0, 136.0 / 255.0, 255.0 / 255.0]);
pub const STONE_COLOR: Vec3 = Vec3::from_array([56.0 / 255.0, 52.0 / 255.0, 48.0 / 255.0]);

pub const TRANSPARENT: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

const AIR_PROPERTIES: CellProperties = CellState::Air.properties();
const BEDROCK_PROPERTIES: CellProperties = CellState::BedRock.properties();

pub const AIR: Cell = Cell {
    cellstate: CellState::Air,
    inertial_res: AIR_PROPERTIES.inertial_res,
    variation: AIR_PROPERTIES.variation,
    tick: false,
    active: true,
    mass: AIR_PROPERTIES.mass,
    viscosity: AIR_PROPERTIES.viscosity,
    color: AIR_PROPERTIES.color,
    is_wet: false,
    stateofmatter: AIR_PROPERTIES.matter,
};

pub const BEDROCK: Cell = Cell {
    cellstate: CellState::BedRock,
    inertial_res: BEDROCK_PROPERTIES.inertial_res,
    variation: BEDROCK_PROPERTIES.variation,
    tick: false,
    active: true,
    mass: BEDROCK_PROPERTIES.mass,
    viscosity: BEDROCK_PROPERTIES.viscosity,
    color: BEDROCK_PROPERTIES.color,
    is_wet: false,
    stateofmatter: BEDROCK_PROPERTIES.matter,
};

pub const FRAGMENT_SHADER: &str = "
    #version 100
    precision lowp float;
    varying vec4 color;
    varying vec2 uv;
    uniform sampler2D Texture;

    const float Pi = 6.28318530718;

    void main() {
        vec4 Color = texture2D(Texture, uv);
        // if(Color[3] != 0.0){

        // float Pi = 6.28318530718; // Pi*2

        // GAUSSIAN BLUR SETTINGS {{{
        const float Directions = 16.0; // BLUR DIRECTIONS (Default 16.0 - More is better but slower)
        const float Quality = 4.0; // BLUR QUALITY (Default 4.0 - More is better but slower)
        const float Size = 10.0; // BLUR SIZE (Radius)
        // GAUSSIAN BLUR SETTINGS }}}

        vec2 Radius = Size / vec2(1000.0, 1000.0);

        // Normalized pixel coordinates (from 0 to 1)
        // vec2 uv = fragCoord/iResolution.xy;
        // Pixel colour

        // Blur calculations
        for( float d=0.0; d<Pi; d+=Pi/Directions)
        {
            for(float i=1.0/Quality; i<=1.0; i+=1.0/Quality)
            {
                Color += texture2D(Texture, uv+vec2(cos(d),sin(d))*Radius*i);
            }
        }

        // Output to screen
        Color /= Quality * Directions - 15.0;

        gl_FragColor = Color ; //* 1.2;
        // } else {
            // gl_FragColor = vec4(0.0, 0.0, 0.0, 0.0);
        // }



        // vec4 texture_color = texture2D(Texture, uv);
        // if(texture_color[3] != 0.0){
        //     gl_FragColor = texture_color;
        // }
    }
";

pub const VERTEX_SHADER: &str = "
    #version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    varying lowp vec2 uv;
    varying lowp vec4 color;
    uniform mat4 Model;
    uniform mat4 Projection;
    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        uv = texcoord;
    }
";
