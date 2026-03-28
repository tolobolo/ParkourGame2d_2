use avian2d::{parry::math::Translation, prelude::*};
use bevy::{color::palettes::css::RED, prelude::*};
use std::path::PathBuf;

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
        .add_systems(FixedUpdate, update)
        .run();
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Camera is required to see anything!
    commands.spawn(Camera2d::default());

    let mut game: Game = Game {
        entities: [].into(),
        blocks: [].into(),
    };

    for entity in game.entities {
        if entity.name == "Player" {
            commands.spawn((
                Mesh2d(meshes.add(Rectangle::new(20.0, 20.0))),
                MeshMaterial2d(materials.add(Color::from(RED))),
                Transform::from_xyz(entity.x as f32, entity.y as f32, 0.), //.with_scale(Vec3::splat(128.)),
                PlayerComp,
                CollisionEventsEnabled,
                RigidBody::Kinematic,
                Collider::rectangle(20.0, 20.0),
            ));
        }
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(20.0, 20.0))),
            MeshMaterial2d(materials.add(Color::from(RED))),
            Transform::from_xyz(entity.x as f32, entity.y as f32, 0.), //.with_scale(Vec3::splat(128.)),
            //entity.name,
            CollisionEventsEnabled,
            RigidBody::Kinematic,
            Collider::rectangle(20.0, 20.0),
        ));
    }
}

fn update(
    mut commands: Commands,
    game_query: Query<&Game>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
}

fn update_camera(
    time: Res<Time>,
    mut camera: Single<&mut Transform, (With<Camera2d>, Without<PlayerComp>)>,

    player_pos: Query<&Transform, With<PlayerComp>>,
) {
    for player_transform in player_pos {
        let direction = Vec3::new(
            player_transform.translation.x,
            player_transform.translation.y,
            camera.translation.z,
        );

        camera
            .translation
            .smooth_nudge(&direction, 2., time.delta_secs());
    }
}

const SIZEBLOCK: usize = 30;
const WORLD_HEIGHT: usize = 500;
const WORLD_WIDTH: usize = 2000;

#[derive(Component)]
struct Map {
    levels: Vec<PathBuf>,
}
impl Map {
    fn new() -> Result<Self, std::io::Error> {
        let folder_path = "src/assets/maps";

        let mut levels: Vec<PathBuf> = Vec::new();
        for f in std::fs::read_dir(folder_path)? {
            let f = f?.path();
            levels.push(f);
        }

        Ok(Self { levels })
    }
}

struct Block {
    name: String,
    x: isize,
    y: isize,
    heigth: usize,
    length: usize,
    rigidbody: RigidBody,
    hitbox: Collider,
}

impl Block {
    fn new(name: String, x: isize, y: isize, rigidbody: RigidBody) -> Self {
        let heigth: usize = SIZEBLOCK;
        let length: usize = SIZEBLOCK;
        let hitbox = Collider::circle((length / 2) as f32);
        Self {
            name,
            heigth,
            length,
            x,
            y,
            rigidbody,
            hitbox,
        }
    }
}

struct Entity {
    name: String,
    x: isize,
    y: isize,
    speed: usize,
    heigth: usize,
    length: usize,
    rigidbody: RigidBody,
    hitbox: Collider,
    health: usize,
    damaged: bool,
}

impl Entity {
    fn new(
        name: String,
        x: isize,
        y: isize,
        speed: usize,
        heigth: usize,
        length: usize,
        rigidbody: RigidBody,
        health: usize,
    ) -> Self {
        let hitbox = Collider::circle(length as f32 / 2 as f32);
        Self {
            name,
            x,
            y,
            speed,
            heigth,
            length,
            rigidbody,
            hitbox,
            health,
            damaged: false,
        }
    }
}

#[derive(Component)]
struct Game {
    entities: Vec<Entity>,
    blocks: Vec<Block>,
}
impl Game {
    fn generate_map(&mut self, map_query: Query<&Map>, assets_server: Res<AssetServer>) {
        for map in map_query {
            let level = &map.levels[0];

            // 1. Join the base path and your PathBuf
            let full_path = std::path::Path::new("maps").join(level);
            let map_str = std::fs::read_to_string(full_path).expect("map not found");

            for (y, line) in map_str.split("\n").enumerate().step_by(SIZEBLOCK) {
                for (x, col) in line.chars().enumerate().step_by(SIZEBLOCK) {
                    if col == '.' {
                        continue;
                    }
                    if col == 'P' {
                        let player = Player::new(
                            Entity::new(
                                "player".to_string(),
                                x as isize,
                                y as isize,
                                30,
                                30,
                                30,
                                RigidBody::Dynamic,
                                3,
                            ),
                            PlayerState::OnGround,
                        );
                        self.entities.push(player.entity)
                    } else if col == 'x' {
                        let block = Block::new(
                            "Block".to_string(),
                            x as isize,
                            y as isize,
                            RigidBody::Kinematic,
                        );
                        self.blocks.push(block)
                    } else if col == 'e' {
                        let enemy = Enemy::new(Entity::new(
                            "Enemy".to_string(),
                            x as isize,
                            y as isize,
                            35,
                            30,
                            30,
                            RigidBody::Dynamic,
                            20,
                        ));
                        self.entities.push(enemy.entity)
                    } else if col == 'w' {
                        let water = Water::new(Block::new(
                            "Water".to_string(),
                            x as isize,
                            y as isize,
                            RigidBody::Kinematic,
                        ));
                        self.blocks.push(water.block)
                    }
                }
            }
        }

        // 2. Load it (Bevy will handle the conversion to AssetPath)
        //let level_handle = assets_server.load(full_path);
    }
}

enum PlayerState {
    Swimming,
    OnGround,
    InAir,
}

#[derive(Component)]
struct PlayerComp;

struct Player {
    state: PlayerState,
    entity: Entity,
}
impl Player {
    fn new(entity: Entity, state: PlayerState) -> Self {
        Self {
            entity: entity,
            state: state,
        }
    }
    fn movement(&self) {}

    fn attack(&self) {}

    fn update_player_state(&self) {}

    fn collisjon_detection(&self) {}
}

#[derive(Component)]
struct EnemyComp;

struct Enemy {
    entity: Entity,
}

impl Enemy {
    fn new(enemy: Entity) -> Self {
        Self { entity: enemy }
    }

    fn movement(&self) {}

    fn collisjon_detection(&self) {}
}

struct Water {
    block: Block,
}
impl Water {
    fn new(block: Block) -> Self {
        Self { block }
    }
    fn flow() {}
}
