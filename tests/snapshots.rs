#![recursion_limit = "256"]

mod common;

use std::sync::Arc;

use bevy::prelude::{Image, Quat, Transform, Visibility};
use bevy_app::Startup;
use bevy_asset::{Asset, AssetServer, Assets, Handle, RenderAssetUsages};
use bevy_camera::primitives::Aabb;
use bevy_camera::visibility::NoAutoAabb;
use bevy_color::palettes::tailwind::*;
use bevy_color::{Color, ColorToComponents, LinearRgba};
use bevy_ecs::prelude::*;
use bevy_eidolon::prelude::*;
use bevy_math::{Vec3, Vec3A, Vec4};
use bevy_mesh::{
    CuboidMeshBuilder, Indices, Mesh, Mesh3d, MeshBuilder, MeshVertexBufferLayoutRef,
    PrimitiveTopology,
};
use bevy_reflect::TypePath;
use bevy_render::render_resource::{
    AsBindGroup, PolygonMode, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::ShaderRef;
use bevy_utils::default;

use common::{SnapshotConfig, SnapshotReadiness, run_snapshot_test};

#[test]
fn snapshot_standard_trimesh() {
    run_snapshot_test(SnapshotConfig::new("standard_trimesh"), |app| {
        app.add_plugins((
            InstancedMaterialCorePlugin,
            InstancedMaterialPlugin::<StandardInstancedMaterial>::default(),
        ))
        .add_systems(
            Startup,
            |mut cmd: Commands,
             mut materials: ResMut<Assets<StandardInstancedMaterial>>,
             mut meshes: ResMut<Assets<Mesh>>| {
                let mesh_handle = meshes.add(create_trimesh());
                let aabb = Aabb {
                    center: Vec3A::new(0.25, 0.375, 0.0),
                    half_extents: Vec3A::new(0.25, 1.125, 0.0),
                };
                let material_handle = materials.add(StandardInstancedMaterial {
                    double_sided: true,
                    ..default()
                });

                const SIZE: i32 = 10;
                let instances = (-SIZE..SIZE)
                    .enumerate()
                    .map(|(i, x)| InstanceData {
                        position: Vec3::new(x as f32, 1.0, x as f32),
                        scale: 4.0,
                        index: i as u32,
                        ..default()
                    })
                    .collect();

                cmd.spawn((
                    InstancedMeshMaterial(material_handle),
                    Mesh3d(mesh_handle),
                    InstanceMaterialData {
                        instances: Arc::new(instances),
                        color: GREEN_500.into(),
                        visibility_range: [0.0, 0.0, 1000.0, 1000.0].into(),
                    },
                    NoAutoAabb,
                    Aabb {
                        center: aabb.center,
                        half_extents: aabb.half_extents * SIZE as f32 * 2.0,
                    },
                ));
            },
        );
    });
}

#[test]
fn snapshot_standard_lines() {
    run_snapshot_test(SnapshotConfig::new("standard_lines"), |app| {
        app.add_plugins((
            InstancedMaterialCorePlugin,
            InstancedMaterialPlugin::<StandardInstancedMaterial>::default(),
        ))
        .add_systems(
            Startup,
            |mut cmd: Commands,
             mut materials: ResMut<Assets<StandardInstancedMaterial>>,
             mut meshes: ResMut<Assets<Mesh>>| {
                let mesh_handle = meshes.add(create_line_strip());
                let aabb = Aabb {
                    center: Vec3A::new(0.0, 0.125, 0.0),
                    half_extents: Vec3A::new(0.1, 0.375, 0.0),
                };
                let material_handle = materials.add(StandardInstancedMaterial {
                    polygon_mode: PolygonMode::Line,
                    ..default()
                });

                const SIZE: i32 = 10;
                let instances = (-SIZE..SIZE)
                    .enumerate()
                    .map(|(i, x)| InstanceData {
                        position: Vec3::new(x as f32, 1.0, x as f32),
                        scale: 4.0,
                        index: i as u32,
                        ..default()
                    })
                    .collect();

                cmd.spawn((
                    InstancedMeshMaterial(material_handle),
                    Mesh3d(mesh_handle),
                    InstanceMaterialData {
                        instances: Arc::new(instances),
                        color: GREEN_500.into(),
                        visibility_range: [0.0, 0.0, 1000.0, 1000.0].into(),
                    },
                    NoAutoAabb,
                    Aabb {
                        center: aabb.center,
                        half_extents: aabb.half_extents * SIZE as f32 * 2.0,
                    },
                ));
            },
        );
    });
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[uniform(0, LitMaterialUniform)]
struct LitMaterial {
    pub color: LinearRgba,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

#[derive(Clone, Default, ShaderType, Debug)]
struct LitMaterialUniform {
    pub color: Vec4,
}

impl From<&LitMaterial> for LitMaterialUniform {
    fn from(material: &LitMaterial) -> Self {
        Self {
            color: material.color.to_vec4(),
        }
    }
}

impl InstancedMaterial for LitMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/lit_material.wesl".into()
    }
}

#[test]
fn snapshot_lit_material() {
    run_snapshot_test(SnapshotConfig::new("lit_material"), |app| {
        app.add_plugins((
            InstancedMaterialCorePlugin,
            InstancedMaterialPlugin::<LitMaterial>::default(),
        ))
        .add_systems(
            Startup,
            |mut cmd: Commands,
             mut custom_materials: ResMut<Assets<LitMaterial>>,
             mut meshes: ResMut<Assets<Mesh>>,
             asset_server: Res<AssetServer>,
             mut readiness: ResMut<SnapshotReadiness>| {
                let texture_handle: Handle<Image> = asset_server.load("test.png");
                readiness.wait_for(texture_handle.clone());

                let material_handle = custom_materials.add(LitMaterial {
                    color: BLUE_500.into(),
                    texture: texture_handle,
                });
                let mesh_handle = meshes.add(CuboidMeshBuilder::default().build());

                const SIZE: i32 = 6;
                const SPACING: f32 = 2.5;
                let instances: Vec<InstanceData> = (-SIZE..SIZE)
                    .enumerate()
                    .flat_map(|(i, x)| {
                        (-SIZE..SIZE).map(move |z| InstanceData {
                            position: Vec3::new(x as f32 * SPACING, 0.0, z as f32 * SPACING),
                            scale: 1.0,
                            index: i as u32,
                            ..default()
                        })
                    })
                    .collect();

                let tf = Transform::from_xyz(12.0, 0.0, 12.0)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4));

                cmd.spawn((
                    tf,
                    Visibility::Visible,
                    InstancedMeshMaterial(material_handle),
                    Mesh3d(mesh_handle),
                    InstanceMaterialData {
                        instances: Arc::new(instances),
                        color: Color::WHITE.into(),
                        visibility_range: [0.0, 0.0, 1000.0, 1000.0].into(),
                    },
                    NoAutoAabb,
                    Aabb {
                        center: Vec3A::ZERO,
                        half_extents: Vec3A::splat(SIZE as f32 * SPACING),
                    },
                ));
            },
        );
    });
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[uniform(0, CustomMaterialUniform)]
#[bind_group_data(CustomMaterialKey)]
struct CustomMaterial {
    pub color: LinearRgba,
    pub speed: f32,
    pub amplitude: f32,
    pub frequency: f32,
    pub is_red: bool,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

#[derive(Clone, Default, ShaderType, Debug)]
struct CustomMaterialUniform {
    pub color: Vec4,
    pub speed: f32,
    pub amplitude: f32,
    pub frequency: f32,
}

impl From<&CustomMaterial> for CustomMaterialUniform {
    fn from(material: &CustomMaterial) -> Self {
        Self {
            color: material.color.to_vec4(),
            speed: material.speed,
            amplitude: material.amplitude,
            frequency: material.frequency,
        }
    }
}

#[repr(C)]
#[derive(Eq, PartialEq, Hash, Copy, Clone)]
struct CustomMaterialKey {
    is_red: bool,
}

impl From<&CustomMaterial> for CustomMaterialKey {
    fn from(material: &CustomMaterial) -> Self {
        Self {
            is_red: material.is_red,
        }
    }
}

impl InstancedMaterial for CustomMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/custom_material.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/custom_material.wesl".into()
    }

    fn prepass_shader() -> ShaderRef {
        "shaders/custom_material_prepass.wesl".into()
    }

    fn specialize(
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: Self::Data,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.is_red {
            let fragment = descriptor.fragment.as_mut().unwrap();
            fragment.shader_defs.push("IS_RED".into());
        }
        Ok(())
    }
}

#[test]
fn snapshot_custom_material() {
    run_snapshot_test(SnapshotConfig::new("custom_material"), |app| {
        app.add_plugins((
            InstancedMaterialCorePlugin,
            InstancedMaterialPlugin::<CustomMaterial>::default(),
        ))
        .add_systems(
            Startup,
            |mut cmd: Commands,
             mut custom_materials: ResMut<Assets<CustomMaterial>>,
             mut meshes: ResMut<Assets<Mesh>>,
             asset_server: Res<AssetServer>,
             mut readiness: ResMut<SnapshotReadiness>| {
                let texture_handle: Handle<Image> = asset_server.load("test.png");
                readiness.wait_for(texture_handle.clone());

                let blue_mat = custom_materials.add(CustomMaterial {
                    color: BLUE_500.into(),
                    is_red: false,
                    speed: 5.0,
                    amplitude: 0.2,
                    frequency: 2.0,
                    texture: texture_handle.clone(),
                });
                let red_mat = custom_materials.add(CustomMaterial {
                    color: BLUE_500.into(),
                    is_red: true,
                    speed: 5.0,
                    amplitude: 0.2,
                    frequency: 2.0,
                    texture: texture_handle,
                });

                let mesh_handle = meshes.add(CuboidMeshBuilder::default().build());

                const SIZE: i32 = 6;
                const SPACING: f32 = 2.5;
                let (blue_instances, red_instances) = (-SIZE..SIZE)
                    .enumerate()
                    .flat_map(|(i, x)| {
                        (-SIZE..SIZE).map(move |z| InstanceData {
                            position: Vec3::new(x as f32 * SPACING, 0.0, z as f32 * SPACING),
                            scale: 1.0,
                            index: i as u32,
                            ..default()
                        })
                    })
                    .fold((Vec::new(), Vec::new()), |(mut blue, mut red), inst| {
                        if inst.index.is_multiple_of(2) {
                            blue.push(inst);
                        } else {
                            red.push(inst);
                        }
                        (blue, red)
                    });

                let tf = Transform::from_xyz(12.0, 0.0, 12.0)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4));
                let half = Vec3A::splat(SIZE as f32 * SPACING);

                cmd.spawn((
                    tf,
                    Visibility::Visible,
                    children![
                        (
                            InstancedMeshMaterial(blue_mat),
                            Mesh3d(mesh_handle.clone()),
                            InstanceMaterialData {
                                instances: Arc::new(blue_instances),
                                color: Color::WHITE.into(),
                                visibility_range: [0.0, 0.0, 1000.0, 1000.0].into(),
                            },
                            NoAutoAabb,
                            Aabb {
                                center: Vec3A::ZERO,
                                half_extents: half,
                            },
                        ),
                        (
                            InstancedMeshMaterial(red_mat),
                            Mesh3d(mesh_handle),
                            InstanceMaterialData {
                                instances: Arc::new(red_instances),
                                color: Color::WHITE.into(),
                                visibility_range: [0.0, 0.0, 1000.0, 1000.0].into(),
                            },
                            NoAutoAabb,
                            Aabb {
                                center: Vec3A::ZERO,
                                half_extents: half,
                            },
                        ),
                    ],
                ));
            },
        );
    });
}

#[test]
fn snapshot_gpu_cull() {
    run_snapshot_test(SnapshotConfig::new("gpu_cull"), |app| {
        app.add_plugins((
            InstancedMaterialCorePlugin,
            InstancedMaterialPlugin::<StandardInstancedMaterial>::default(),
            GpuComputeCullCorePlugin,
            GpuCullComputePlugin::<StandardInstancedMaterial>::default(),
        ))
        .add_systems(
            Startup,
            |mut cmd: Commands,
             mut materials: ResMut<Assets<StandardInstancedMaterial>>,
             mut meshes: ResMut<Assets<Mesh>>| {
                let mesh_handle = meshes.add(CuboidMeshBuilder::default().build());
                let material_handle = materials.add(StandardInstancedMaterial {
                    polygon_mode: PolygonMode::Fill,
                    ..default()
                });

                const GRID: i32 = 4;
                const CHUNK_SPACING: f32 = 10.0;
                for cx in -1..=1 {
                    for cz in -1..=1 {
                        let base =
                            Vec3::new(cx as f32 * CHUNK_SPACING, 0.0, cz as f32 * CHUNK_SPACING);
                        let instances: Vec<InstanceData> = (-GRID..GRID)
                            .flat_map(|x| (-GRID..GRID).map(move |z| (x, z)))
                            .map(|(x, z)| InstanceData {
                                position: base + Vec3::new(x as f32 * 1.1, 0.0, z as f32 * 1.1),
                                scale: 0.75,
                                ..default()
                            })
                            .collect();

                        let hue = (((cx + 2) as f32 * 0.25 + (cz + 2) as f32 * 0.31) * 360.0)
                            .rem_euclid(360.0);
                        let color = Color::hsl(hue, 0.75, 0.5).to_linear();

                        cmd.spawn((
                            Transform::IDENTITY,
                            Visibility::Visible,
                            InstancedMeshMaterial(material_handle.clone()),
                            Mesh3d(mesh_handle.clone()),
                            InstanceMaterialData {
                                instances: Arc::new(instances),
                                color,
                                visibility_range: [0.0, 0.0, 1000.0, 1000.0].into(),
                            },
                            GpuCullCompute,
                            NoAutoAabb,
                            Aabb {
                                center: Vec3A::from(base),
                                half_extents: Vec3A::splat(CHUNK_SPACING),
                            },
                        ));
                    }
                }
            },
        );
    });
}

fn create_trimesh() -> Mesh {
    let positions = vec![
        [0.0, -0.25, 0.0],
        [0.25, 0.5, 0.0],
        [0.5, -0.25, 0.0],
        [0.25, -0.25, 0.0],
        [0.125, 0.125, 0.0],
        [0.375, 0.125, 0.0],
    ];
    let uvs = vec![
        [0.0, 1.0],
        [0.5, 0.0],
        [1.0, 1.0],
        [0.5, 1.0],
        [0.25, 0.5],
        [0.75, 0.5],
    ];
    let normals = vec![[0.0, 0.0, 1.0]; 6];
    let indices = Indices::U32(vec![0, 3, 4, 3, 2, 5, 4, 5, 1, 3, 5, 4]);

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.generate_tangents().unwrap();
    mesh.insert_indices(indices);
    mesh
}

fn create_line_strip() -> Mesh {
    let points = vec![
        Vec3::new(0.0, -0.25, 0.0),
        Vec3::new(0.1, 0.0, 0.0),
        Vec3::new(-0.1, 0.25, 0.0),
        Vec3::new(0.0, 0.5, 0.0),
    ];
    let count = points.len() as u32;
    Mesh::new(
        PrimitiveTopology::LineStrip,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_indices(Indices::U32((0..count).collect()))
}
