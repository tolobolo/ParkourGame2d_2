use avian2d::prelude::*;
use bevy::{prelude::*, render::render_resource::encase::private::Length};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            // Initializes the physics engine with default settings (Gravity is -9.81 on Y)
            PhysicsPlugins::default(),
            // Optional: Draws the outlines of your hitboxes
            PhysicsDebugPlugin::default(),
        ))
        .add_systems(Startup, setup)
        .run();
}
fn setup(mut commands: Commands) {
    // Camera is required to see anything!
    commands.spawn(Camera2d::default());
}

fn update_camera(
    time: Res<Time>,
    mut camera: Single<&mut Transform, (With<Camera2d>, Without<Player>)>,
) {
    let Vec3 { y, x, .. } = player.translation;
    let direction = Vec3::new(x, y, camera.translation.z);

    camera
        .translation
        .smooth_nudge(&direction, 2., time.delta_secs());
}

const SIZEBLOCK: usize = 30;

struct Block {
    x: isize,
    y: isize,
    heigth: usize,
    length: usize,
}

impl Block {
    fn new(x: isize, y: isize) -> Self {
        let heigth: usize = SIZEBLOCK;
        let length: usize = SIZEBLOCK;
        Self {
            heigth,
            length,
            x,
            y,
        }
    }
}

struct Entity {
    x: isize,
    y: isize,
    speed: usize,
    heigth: usize,
    length: usize,
    hitbox: Collider::cuboid(),
}
impl Entity {
    fn new(
        x: isize,
        y: isize,
        speed: usize,
        heigth: usize,
        length: usize,
        hitbox: Collider::cuboid(),
    ) -> Self {
        Self {
            x,
            y,
            speed,
            heigth,
            length,
            hitbox,
        }
    }
}

struct Map {}
impl Map {
    fn generat_map() {}
}

enum PlayerState {
    Swimming,
    OnGround,
    InAir,
    Damaged,
}

struct Player {
    player_state: PlayerState,
    player: Entity,
}
impl Player {
    fn new(player: Entity, player: PlayerState) -> Self {
        Self {
            player,
            player_state,
        }
    }
    fn movement(&self) {}

    fn attack(&self) {}

    fn update_player_state(&self) {}
}

struct Enemy {
    enemy: Entity,
}

impl Enemy {
    fn new(enemy: Entity) -> Self {
        Self { enemy }
    }

    fn movement(&self) {}
}
