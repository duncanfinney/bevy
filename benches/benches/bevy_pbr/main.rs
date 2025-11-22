use criterion::criterion_main;

mod meshlet_from_mesh;

criterion_main!(meshlet_from_mesh::benches);

