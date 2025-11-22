use std::time::{Duration, Instant};

use benches::bench;
use bevy::{
    diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin},
    pbr::{
        experimental::meshlet::{
            MeshletMesh, MeshletMesh3d, MeshletPlugin, MESHLET_DEFAULT_VERTEX_POSITION_QUANTIZATION_FACTOR,
        },
        MeshMaterial3d, StandardMaterial,
    },
    prelude::*,
    window::{Window, WindowPlugin, WindowResolution},
    winit::WinitSettings,
};
use bevy_gltf::GltfAssetLabel;
use bevy_math::primitives::Plane3d;
use bevy_render::RenderPlugin;
use bevy_tasks::AsyncComputeTaskPool;
use criterion::{criterion_group, Criterion};

const DRAGON_GLTF_URL: &str = "https://github.com/KhronosGroup/glTF-Sample-Models/raw/refs/heads/main/2.0/Dragon/glTF-Binary/Dragon.glb";
const LOADING_FRAME_BUDGET: usize = 600;
const WARM_UP_FRAMES: usize = 5;
const MEASURED_FRAMES: usize = 10;

pub fn render_world(c: &mut Criterion) {
    AsyncComputeTaskPool::get_or_init(Default::default);

    let mut group = c.benchmark_group(bench!("render_world_stanford_dragon"));
    group.bench_function("dragon_main_loop", |b| {
        b.iter_custom(|iters| {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let mut app = build_dragon_app();
                pump_until_ready(&mut app);
                run_frames(&mut app, WARM_UP_FRAMES);
                let start = Instant::now();
                run_frames(&mut app, MEASURED_FRAMES);
                total += start.elapsed();
            }
            total
        });
    });
    group.finish();
}

fn build_dragon_app() -> App {
    let mut app = App::new();

    app.insert_resource(WinitSettings::desktop_app());

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    visible: false,
                    resolution: WindowResolution::new(1280, 720),
                    title: "meshlet-dragon-bench".into(),
                    ..default()
                }),
                ..default()
            })
            .set(RenderPlugin::default())
    )
    .add_plugins(MeshletPlugin {
        cluster_buffer_slots: 1 << 14,
    })
    .insert_resource(DragonReady(false))
    .add_systems(Startup, (setup_environment, load_dragon))
    .add_systems(Update, (convert_dragon_mesh, spawn_dragon_meshlet, mark_ready));

    app
}

fn setup_environment(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(1.5, 0.7, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
        Msaa::Off,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: light_consts::lux::FULL_DAYLIGHT,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, -0.4, 0.0)),
    ));

    // ground plane
    let plane_mesh = meshes.add(Plane3d::default().mesh().size(5.0, 5.0));
    commands.spawn((
        Mesh3d(plane_mesh),
        MeshMaterial3d(standard_materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.2, 0.2),
            perceptual_roughness: 1.0,
            ..default()
        })),
    ));
}

fn load_dragon(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mesh_handle: Handle<Mesh> = asset_server.load(
        GltfAssetLabel::Primitive { mesh: 0, primitive: 0 }.from_asset(DRAGON_GLTF_URL),
    );

    commands.insert_resource(DragonAssets {
        mesh_handle,
        meshlet_handle: None,
        spawned: false,
    });
}

#[derive(Resource)]
struct DragonAssets {
    mesh_handle: Handle<Mesh>,
    meshlet_handle: Option<Handle<MeshletMesh>>,
    spawned: bool,
}

#[derive(Resource, Deref, DerefMut)]
struct DragonReady(bool);

fn convert_dragon_mesh(
    mut assets: ResMut<DragonAssets>,
    meshes: Res<Assets<Mesh>>,
    mut meshlet_assets: ResMut<Assets<MeshletMesh>>,
) {
    if assets.meshlet_handle.is_some() {
        return;
    }

    let Some(mesh) = meshes.get(&assets.mesh_handle) else {
        return;
    };

    match MeshletMesh::from_mesh(mesh, MESHLET_DEFAULT_VERTEX_POSITION_QUANTIZATION_FACTOR) {
        Ok(meshlet_mesh) => {
            let handle = meshlet_assets.add(meshlet_mesh);
            assets.meshlet_handle = Some(handle);
        }
        Err(err) => {
            warn!("Failed to convert dragon mesh to meshlets: {err}");
            assets.meshlet_handle = None;
        }
    }
}

fn spawn_dragon_meshlet(
    mut commands: Commands,
    mut assets: ResMut<DragonAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if assets.spawned {
        return;
    }

    let Some(meshlet) = assets.meshlet_handle.clone() else {
        return;
    };

    commands.spawn((
        MeshletMesh3d(meshlet),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.8, 0.7, 0.6),
            perceptual_roughness: 0.5,
            metallic: 0.1,
            ..default()
        })),
        Transform::from_scale(Vec3::splat(0.3)),
    ));

    assets.spawned = true;
}

fn mark_ready(assets: Res<DragonAssets>, mut ready: ResMut<DragonReady>) {
    if assets.spawned {
        ready.0 = true;
    }
}

fn pump_until_ready(app: &mut App) {
    for _ in 0..LOADING_FRAME_BUDGET {
        app.update();
        if app.world().resource::<DragonReady>().0 {
            return;
        }
    }
    panic!("Dragon scene failed to load within {LOADING_FRAME_BUDGET} frames");
}

fn run_frames(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

criterion_group!(benches, render_world);

