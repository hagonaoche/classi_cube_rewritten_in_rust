// src/lib.rs - Root crate & Android JNI entry points for ClassiCube Rust Port

pub mod core;
pub mod block_id;
pub mod block;
pub mod world;
pub mod renderer;

use std::os::raw::{c_char, c_int, c_void};
use std::sync::Mutex;

use block::BlockRegistry;
use block_id::Block;
use renderer::ChunkMesh;
use world::World;

pub struct EngineState {
    pub registry: BlockRegistry,
    pub world: World,
    pub chunk_mesh: ChunkMesh,
    pub initialized: bool,
}

static ENGINE: Mutex<Option<EngineState>> = Mutex::new(None);

/// Initializes the ClassiCube Rust engine (called from Android MainActivity / NativeActivity)
#[no_mangle]
pub extern "C" fn Java_com_classicube_MainActivity_nativeInitEngine(
    _env: *mut c_void,
    _thiz: *mut c_void,
    width: c_int,
    height: c_int,
    length: c_int,
) -> c_int {
    let mut registry = BlockRegistry::new();
    registry.init_defaults();

    let mut world = World::new(width.max(16) as usize, height.max(16) as usize, length.max(16) as usize);
    world.generate_flat(32);

    // Place starter custom modded blocks near spawn
    world.set_block(8, 33, 8, Block::RubyBlock.id());
    world.set_block(9, 33, 8, Block::NeonGlass.id());

    let mut chunk_mesh = ChunkMesh::new();
    chunk_mesh.build_chunk(&world, &registry, 0, 0, 0);

    let mut guard = ENGINE.lock().unwrap();
    *guard = Some(EngineState {
        registry,
        world,
        chunk_mesh,
        initialized: true,
    });

    1
}

/// Renders one frame (called on every GLSurfaceView.Renderer.onDrawFrame)
#[no_mangle]
pub extern "C" fn Java_com_classicube_MainActivity_nativeRenderFrame(
    _env: *mut c_void,
    _thiz: *mut c_void,
    _time_seconds: f32,
) -> c_int {
    let guard = ENGINE.lock().unwrap();
    if let Some(state) = guard.as_ref() {
        return state.chunk_mesh.indices.len() as c_int;
    }
    0
}

/// Places or breaks a block from Android touch input
#[no_mangle]
pub extern "C" fn Java_com_classicube_MainActivity_nativeSetBlock(
    _env: *mut c_void,
    _thiz: *mut c_void,
    x: c_int,
    y: c_int,
    z: c_int,
    block_id: u16,
) {
    let mut guard = ENGINE.lock().unwrap();
    if let Some(state) = guard.as_mut() {
        state.world.set_block(x, y, z, block_id);
        let cx = x >> 4;
        let cy = y >> 4;
        let cz = z >> 4;
        state.chunk_mesh.build_chunk(&state.world, &state.registry, cx, cy, cz);
    }
}

/// Clean shutdown when Android Activity is destroyed
#[no_mangle]
pub extern "C" fn Java_com_classicube_MainActivity_nativeShutdown(
    _env: *mut c_void,
    _thiz: *mut c_void,
) {
    let mut guard = ENGINE.lock().unwrap();
    *guard = None;
}
