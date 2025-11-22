use criterion::criterion_main;

mod render_world;

criterion_main!(render_world::benches);

