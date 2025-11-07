use std::f32::consts::PI;

use bevy::{
    math::bounding::{Aabb2d, BoundingVolume, IntersectsVolume},
    prelude::*, window::PrimaryWindow,
};

const MAX_BOUNCE_ANGLE: f32 = 3.0 * PI / 12.0;
const BALL_SPEED: f32 = 150.0;
const PADDLE_SPEED: f32 = 150.0;
const PADDLE_CLAMP: f32 = 77.5;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (setup, change_window_mode))
        .add_systems(
            Update,
            (
                move_paddle,
                move_ball,
                handle_paddle_collision,
                handle_wall_collision,
                reset_ball,
            ),
        )
        .add_systems(FixedUpdate, update_scores)
        .insert_resource(Scores::default())
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
) {
    commands.spawn((Camera2d::default(), Transform::from_scale(Vec3::ONE * 0.5)));
    commands.spawn(BallBundle::new(&mut meshes, &mut materials));
    commands.spawn(PaddleBundle::new(
        PaddleSide::Left,
        &mut meshes,
        &mut materials,
    ));
    commands.spawn(PaddleBundle::new(
        PaddleSide::Right,
        &mut meshes,
        &mut materials,
    ));
    commands.spawn(WallBundle::new(true, &mut meshes, &mut materials));
    commands.spawn(WallBundle::new(false, &mut meshes, &mut materials));
    commands.spawn(GameAreaBundle::new());
    commands.spawn(GameScoresBundle::new());
    commands.insert_resource(Sounds::new(asset_server));
}

fn change_window_mode(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    // Query returns one window typically.
    for mut window in windows.iter_mut() {
        window.present_mode = bevy::window::PresentMode::AutoNoVsync;
    }
}

#[derive(Component)]
struct Ball;

#[derive(Bundle)]
struct BallBundle {
    ball: Ball,
    mesh: Mesh2d,
    material: MeshMaterial2d<ColorMaterial>,
    transform: Transform,
    collider: Collider,
    inertia: Inertia,
}

impl BallBundle {
    fn new(
        meshes: &mut ResMut<Assets<Mesh>>,
        materials: &mut ResMut<Assets<ColorMaterial>>,
    ) -> Self {
        Self {
            ball: Ball,
            mesh: Mesh2d(meshes.add(Rectangle::new(20.0, 20.0))),
            material: MeshMaterial2d(materials.add(Color::hsl(0.0, 0.0, 1.0))),
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            collider: Collider::new(20.0, 20.0),
            inertia: Inertia { motion: Vec2::X * BALL_SPEED, speed_factor: 1.0 },
        }
    }
}

#[derive(Bundle)]
struct PaddleBundle {
    paddle: Paddle,
    mesh: Mesh2d,
    material: MeshMaterial2d<ColorMaterial>,
    transform: Transform,
    collider: Collider,
}

#[derive(Component)]
struct Paddle {
    side: PaddleSide,
}

#[derive(PartialEq, Eq)]
enum PaddleSide {
    Left,
    Right,
}

impl PaddleSide {
    fn up(&self) -> KeyCode {
        match self {
            PaddleSide::Left => KeyCode::KeyW,
            PaddleSide::Right => KeyCode::Numpad8,
        }
    }

    fn down(&self) -> KeyCode {
        match self {
            PaddleSide::Left => KeyCode::KeyS,
            PaddleSide::Right => KeyCode::Numpad5,
        }
    }
}

impl PaddleBundle {
    fn new(
        side: PaddleSide,
        meshes: &mut ResMut<Assets<Mesh>>,
        materials: &mut ResMut<Assets<ColorMaterial>>,
    ) -> Self {
        let x = match side {
            PaddleSide::Left => -200.0,
            PaddleSide::Right => 200.0,
        };

        Self {
            paddle: Paddle { side },
            mesh: Mesh2d(meshes.add(Rectangle::new(5.0, 50.0))),
            material: MeshMaterial2d(materials.add(Color::hsl(0.0, 0.0, 1.0))),
            transform: Transform::from_xyz(x, 0.0, 0.0),
            collider: Collider::new(5.0, 50.0),
        }
    }
}

#[derive(Component)]
struct Wall;

#[derive(Bundle)]
struct WallBundle {
    wall: Wall,
    mesh: Mesh2d,
    material: MeshMaterial2d<ColorMaterial>,
    transform: Transform,
    collider: Collider,
}

impl WallBundle {
    fn new(
        is_top: bool,
        meshes: &mut ResMut<Assets<Mesh>>,
        materials: &mut ResMut<Assets<ColorMaterial>>,
    ) -> Self {
        let y = if is_top { 100.0 } else { -100.0 };
        Self {
            wall: Wall,
            mesh: Mesh2d(meshes.add(Rectangle::new(400.0, 5.0))),
            material: MeshMaterial2d(materials.add(Color::hsl(0.0, 0.0, 1.0))),
            transform: Transform::from_xyz(0.0, y, 0.0),
            collider: Collider::new(400.0, 5.0),
        }
    }
}

#[derive(Component)]
struct Collider {
    width: f32,
    height: f32,
}

impl Collider {
    fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    fn get_aabb(&self, trans: &Transform) -> Aabb2d {
        let pos = trans.translation.truncate();
        let size = Vec2::new(self.width, self.height) / 2.0;
        Aabb2d {
            min: pos - size,
            max: pos + size,
        }
    }
}

#[derive(Component)]
struct Inertia{
    motion: Vec2,
    speed_factor: f32,
}

#[derive(Component)]
struct GameArea;

#[derive(Bundle)]
struct GameAreaBundle {
    game_area: GameArea,
    transform: Transform,
    collider: Collider,
}

impl GameAreaBundle {
    fn new() -> Self {
        Self {
            game_area: GameArea,
            transform: Transform::IDENTITY,
            collider: Collider {
                width: 550.0,
                height: 250.0,
            },
        }
    }
}

#[derive(Resource, Default)]
struct Scores {
    left: u32,
    right: u32,
}

#[derive(Component)]
struct GameScores;

#[derive(Bundle)]
struct GameScoresBundle {
    game_scores: GameScores,
    text: Text2d,
    transform: Transform,
}

impl GameScoresBundle {
    fn new() -> Self {
        Self {
            game_scores: GameScores,
            text: Text2d(String::new()),
            transform: Transform::from_xyz(0.0, 125.0, 0.0),
        }
    }
}

#[derive(Resource)]
struct Sounds {
    paddle: Handle<AudioSource>,
    score: Handle<AudioSource>,
}

impl Sounds {
    fn new(asset_server: Res<AssetServer>) -> Self {
        Self {
            paddle: asset_server.load("paddle.ogg"),
            score: asset_server.load("score.ogg"),
        }
    }
}

fn move_paddle(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut paddle_transform: Query<(&mut Transform, &Paddle)>,
) {
    for (mut trans, paddle) in paddle_transform.iter_mut() {
        if input.pressed(paddle.side.up()) {
            trans.translation.y += time.delta_secs() * PADDLE_SPEED;
        } else if input.pressed(paddle.side.down()) {
            trans.translation.y -= time.delta_secs() * PADDLE_SPEED;
        }

        trans.translation.y = trans.translation.y.clamp(-PADDLE_CLAMP, PADDLE_CLAMP);
    }
}

fn move_ball(time: Res<Time>, mut query: Query<(&mut Transform, &Inertia), With<Ball>>) {
    for (mut trans, inertia) in query.iter_mut() {
        let motion = inertia.motion * time.delta_secs();
        trans.translation.x += motion.x;
        trans.translation.y += motion.y;
    }
}

fn handle_paddle_collision(
    paddles: Query<(&Transform, &Collider, &Paddle)>,
    mut ball: Query<(&Transform, &Collider, &mut Inertia), With<Ball>>,
    sounds: Res<Sounds>,
    mut commands: Commands,
) {
    for (ball_trans, ball_collider, mut inertia) in ball.iter_mut() {
        let ball_aabb = ball_collider.get_aabb(ball_trans);
        for (paddle_trans, paddle_collider, paddle) in paddles.iter() {
            let paddle_aabb = paddle_collider.get_aabb(paddle_trans);
            if ball_aabb.intersects(&paddle_aabb) {
                let relative_intersect_y = ball_trans.translation.y - paddle_trans.translation.y;
                let normalized_relative_intersection_y =
                    relative_intersect_y / (paddle_collider.height / 2.0);
                let bounce_angle =
                    normalized_relative_intersection_y.clamp(-1.0, 1.0) * MAX_BOUNCE_ANGLE;

                let direction = if paddle.side == PaddleSide::Left {
                    1.0
                } else {
                    -1.0
                };
                inertia.speed_factor += 0.05;
                let ball_vx = direction * bounce_angle.cos() * BALL_SPEED * inertia.speed_factor;
                let ball_vy = bounce_angle.sin() * BALL_SPEED * inertia.speed_factor;

                commands.spawn((
                    AudioPlayer::new(sounds.paddle.clone()),
                    PlaybackSettings::DESPAWN,
                ));

                inertia.motion = Vec2 {
                    x: ball_vx,
                    y: ball_vy,
                };
            }
        }
    }
}

fn handle_wall_collision(
    walls: Query<(&Transform, &Collider), With<Wall>>,
    mut ball: Query<(&mut Transform, &Collider, &mut Inertia), (With<Ball>, Without<Wall>)>,
) {
    for (mut ball_trans, ball_collider, mut inertia) in ball.iter_mut() {
        let ball_aabb = ball_collider.get_aabb(&ball_trans);
        for (wall_trans, wall_collider) in walls.iter() {
            let wall_aabb = wall_collider.get_aabb(wall_trans);
            let distance = wall_collider.height / 2.0 + ball_collider.height / 2.0;
            if ball_aabb.intersects(&wall_aabb) {
                if wall_trans.translation.y > 0.0 {
                    ball_trans.translation.y = wall_trans.translation.y - distance;
                } else {
                    ball_trans.translation.y = wall_trans.translation.y + distance;
                }

                inertia.motion.y = -inertia.motion.y;
            }
        }
    }
}

fn reset_ball(
    game_area: Single<(&Transform, &Collider), (With<GameArea>, Without<Ball>)>,
    mut ball: Query<(&mut Transform, &Collider, &mut Inertia), (With<Ball>, Without<GameArea>)>,
    mut scores: ResMut<Scores>,
    sounds: Res<Sounds>,
    mut commands: Commands,
) {
    let (area_trans, area_collider) = game_area.into_inner();
    let area_aabb = area_collider.get_aabb(area_trans);
    for (mut ball_trans, ball_collider, mut inertia) in ball.iter_mut() {
        let ball_aabb = ball_collider.get_aabb(&ball_trans);
        if !area_aabb.contains(&ball_aabb) {
            if ball_trans.translation.x.is_sign_positive() {
                scores.left += 1;
            } else {
                scores.right += 1;
            }
            commands.spawn((
                AudioPlayer::new(sounds.score.clone()),
                PlaybackSettings::DESPAWN,
            ));
            ball_trans.translation = Vec3::ZERO;
            inertia.speed_factor = 1.0;
            inertia.motion = inertia.motion.normalize() * BALL_SPEED;
        }
    }
}

fn update_scores(score_text: Single<&mut Text2d, With<GameScores>>, scores: Res<Scores>) {
    let mut text = score_text.into_inner();
    text.0 = format!("{} : {}", scores.left, scores.right);
}
