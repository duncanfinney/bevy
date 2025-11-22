use std::{hint::black_box, sync::Arc};

use benches::bench;
use bevy_math::primitives::Sphere;
use bevy_mesh::prelude::{Mesh, Meshable};
use bevy_pbr::experimental::meshlet::{
    MeshletMesh, MESHLET_DEFAULT_VERTEX_POSITION_QUANTIZATION_FACTOR,
};
use bevy_tasks::AsyncComputeTaskPool;
use criterion::{criterion_group, BenchmarkId, Criterion};

const SUBDIVISIONS: &[u32] = &[2, 3, 4];

fn meshlet_from_mesh(c: &mut Criterion) {
    AsyncComputeTaskPool::get_or_init(Default::default);

    let mut group = c.benchmark_group(bench!("meshlet_from_mesh"));

    for &subdivisions in SUBDIVISIONS {
        let mesh = Arc::new(build_icosphere(subdivisions));
        group.bench_function(BenchmarkId::from_parameter(subdivisions), {
            let mesh = Arc::clone(&mesh);
            move |b| {
                let mesh_ref: &Mesh = mesh.as_ref();
                b.iter(|| {
                    let meshlet = MeshletMesh::from_mesh(
                        black_box(mesh_ref),
                        MESHLET_DEFAULT_VERTEX_POSITION_QUANTIZATION_FACTOR,
                    )
                    .expect("meshlet conversion");
                    black_box(meshlet);
                });
            }
        });
    }

    group.finish();
}

fn build_icosphere(subdivisions: u32) -> Mesh {
    Sphere::new(1.0)
        .mesh()
        .ico(subdivisions)
        .expect("valid ico sphere")
}

criterion_group!(benches, meshlet_from_mesh);

