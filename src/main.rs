use avian2d::{parry::math::Translation, prelude::*};
use bevy::{color::palettes::css::RED, prelude::*};
use std::fs::read_to_string;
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
        .add_systems(FixedUpdate, (update, update_camera))
        .run();
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    map_query: Query<&Map>,
    assets_server: Res<AssetServer>,
) {
    // Camera is required to see anything!
    commands.spawn((Camera2d, Transform::from_xyz(500., 500., 0.)));

    let mut game: Game = Game {
        entities: [].into(),
        blocks: [].into(),
    };
    let map = Map::new(0);
    println!("hello");
    game.generate_map(&map.expect("map feiled"), assets_server);

    for block in game.blocks.iter() {
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(20.0, 20.0))),
            MeshMaterial2d(materials.add(Color::from(RED))),
            Transform::from_xyz(block.x as f32, block.y as f32, 0.), //.with_scale(Vec3::splat(128.)),
            BlockComp,
            CollisionEventsEnabled,
            RigidBody::Kinematic,
            Collider::rectangle(20.0, 20.0),
        ));
    }

    for entity in game.entities {
        if entity.name == "Player" {
            commands.spawn((
                Mesh2d(meshes.add(Rectangle::new(20.0, 20.0))),
                MeshMaterial2d(materials.add(Color::from(RED))),
                Transform::from_xyz(entity.x as f32, entity.y as f32, 0.), //.with_scale(Vec3::splat(128.)),
                PlayerComp,
                CollisionEventsEnabled,
                RigidBody::Dynamic,
                Collider::rectangle(20.0, 20.0),
            ));
        } else {
            commands.spawn((
                Mesh2d(meshes.add(Rectangle::new(20.0, 20.0))),
                MeshMaterial2d(materials.add(Color::from(RED))),
                Transform::from_xyz(entity.x as f32, entity.y as f32, 0.), //.with_scale(Vec3::splat(128.)),
                EntityComp,
                CollisionEventsEnabled,
                RigidBody::Dynamic,
                Collider::rectangle(20.0, 20.0),
            ));
        }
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
    content: &'static str,
}
impl Map {
    fn new(level: usize) -> Result<Self, std::io::Error> {
        println!("this is map::new");
        let content = match level {
            1 => include_str!("assets/maps/map_test"),
            2 => include_str!("assets/maps/map_test"),
            _ => include_str!("assets/maps/map_test"),
        };

        Ok(Self { content })
    }
}

#[derive(Component)]
struct BlockComp;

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

#[derive(Component)]
struct EntityComp;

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
    fn generate_map(&mut self, map: &Map, assets_server: Res<AssetServer>) {
        println!("hello this is map");

        let map = Map::new(1).unwrap();
        for (idx, line) in map.content.split("\n").enumerate() {
            let y = idx * SIZEBLOCK;
            println!("this is the y axses");
            for (i, col) in line.chars().enumerate() {
                let x = i * SIZEBLOCK;
                dbg!(x, col);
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
