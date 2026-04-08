use macroquad::prelude::rand;

pub fn inertial_res_check(i: f32) -> bool {
    i < rand::gen_range(0.0, 1.0)
}

pub fn random_dir() -> i32 {
    // if (rand::rand() as i32) < 0 {
    //     return -1;
    // } else {
    //     return 1;
    // }

    if rand::gen_range(0, 10000) % 2 == 0 {
        -1
    } else {
        1
    }
}
