#[derive(Clone)]
pub struct RigidBody {
    pub id: u32,
    pub cells: Vec<(i32, i32)>,
    pub active: bool,
}

impl RigidBody {
    pub fn new(id: u32, cells: Vec<(i32, i32)>) -> Self {
        RigidBody {
            id,
            cells,
            active: true,
        }
    }
}
