pub mod block;
pub mod block_id;
pub mod core;
pub mod renderer;
pub mod world;

use block::BlockRegistry;
use block_id::BlockID;
use jni::objects::{JClass, JString};
use jni::sys::{jfloat, jint};
use jni::JNIEnv;
use renderer::{ChunkMesh, RealisticShader};
use std::sync::Mutex;
use world::World;

pub struct EngineState {
    pub registry: BlockRegistry,
    pub world: World,
    pub chunk_mesh: ChunkMesh,
    pub shader: RealisticShader,
    pub time: f32,
}

static ENGINE: Mutex<Option<EngineState>> = Mutex::new(None);

#[no_mangle]
pub extern "system" fn Java_com_classicube_MainActivity_nativeInitEngine(
    _env: JNIEnv,
    _class: JClass,
    width: jint,
    height: jint,
    length: jint,
) {
    let registry = BlockRegistry::new();

    let mut world = World::new(width.max(16), height.max(16), length.max(16));
    world.generate_flat();

    let mut chunk_mesh = ChunkMesh::new();
    chunk_mesh.build(&world, &registry, 0, 0, 0);

    let shader = RealisticShader::default();

    let mut guard = ENGINE.lock().unwrap();
    *guard = Some(EngineState {
        registry,
        world,
        chunk_mesh,
        shader,
        time: 0.0,
    });
}

#[no_mangle]
pub extern "system" fn Java_com_classicube_MainActivity_nativeRenderFrame(
    _env: JNIEnv,
    _class: JClass,
    delta_time: jfloat,
) -> jint {
    let mut guard = ENGINE.lock().unwrap();
    if let Some(state) = guard.as_mut() {
        state.time += delta_time;
        return (state.chunk_mesh.indices.len() / 6) as jint;
    }
    0
}

#[no_mangle]
pub extern "system" fn Java_com_classicube_MainActivity_nativeSetBlock(
    _env: JNIEnv,
    _class: JClass,
    x: jint,
    y: jint,
    z: jint,
    block_id: jint,
) {
    let mut guard = ENGINE.lock().unwrap();
    if let Some(state) = guard.as_mut() {
        state.world.set_block(x, y, z, block_id as BlockID);
        let cx = x & !15;
        let cy = y & !15;
        let cz = z & !15;
        state.chunk_mesh.build(&state.world, &state.registry, cx, cy, cz);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_classicube_MainActivity_nativeGetVersion<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> JString<'local> {
    env.new_string("ClassiCube-Rust 1.4.0 (ARM64)")
        .expect("Failed to create JNI string")
}

#[no_mangle]
pub extern "system" fn Java_com_classicube_MainActivity_nativeShutdown(
    _env: JNIEnv,
    _class: JClass,
) {
    let mut guard = ENGINE.lock().unwrap();
    *guard = None;
}
