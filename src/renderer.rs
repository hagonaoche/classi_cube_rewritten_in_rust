// src/renderer.rs - Port of ClassiCube Graphics_GL2.c with Custom Shader Pipeline

use crate::block::{BlockRegistry, DrawType};
use crate::block_id::Block;
use crate::core::{PackedCol, Vec3};
use crate::world::World;

/// Vertex layout matching ClassiCube's VertexTextured (pos + color + uv)
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VertexTextured {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub col: u32,
    pub u: f32,
    pub v: f32,
}

/// Embedded GLSL ES 2.0 / 3.0 Shader Source Strings for Android OpenGL ES
pub const VERTEX_SHADER_GLSL: &str = r#"
#version 100
attribute vec3 a_pos;
attribute vec4 a_col;
attribute vec2 a_uv;

uniform mat4 u_mvp;
uniform float u_time;

varying vec4 v_col;
varying vec2 v_uv;
varying vec3 v_world_pos;

void main() {
    vec3 pos = a_pos;
    // Waving water & foliage vertex displacement (Water = 8/9, Leaves = 18)
    if (a_col.a < 0.95 && a_col.a > 0.1) {
        pos.y += sin(u_time * 2.5 + pos.x * 1.5 + pos.z * 1.5) * 0.06;
    }
    v_world_pos = pos;
    v_col = a_col;
    v_uv = a_uv;
    gl_Position = u_mvp * vec4(pos, 1.0);
}
"#;

pub const FRAGMENT_SHADER_GLSL: &str = r#"
#version 100
precision mediump float;

uniform sampler2D u_tex;
uniform vec3 u_fog_col;
uniform float u_fog_density;
uniform float u_time;

varying vec4 v_col;
varying vec2 v_uv;
varying vec3 v_world_pos;

void main() {
    vec4 tex_col = texture2D(u_tex, v_uv);
    if (tex_col.a < 0.5) discard;

    // Subtle procedural sun lighting + warm ambient tint
    float sun_boost = 1.05 + 0.05 * sin(u_time * 0.5);
    vec3 lit_rgb = tex_col.rgb * v_col.rgb * sun_boost;

    // Exponential distance fog matching ClassiCube's WorldEnv
    float dist = length(v_world_pos);
    float fog_factor = clamp(exp(-pow(dist * u_fog_density, 2.0)), 0.0, 1.0);
    vec3 final_rgb = mix(u_fog_col, lit_rgb, fog_factor);

    gl_FragColor = vec4(final_rgb, tex_col.a * v_col.a);
}
"#;

#[derive(Debug, Default)]
pub struct ChunkMesh {
    pub vertices: Vec<VertexTextured>,
    pub indices: Vec<u16>,
}

impl ChunkMesh {
    pub fn new() -> Self {
        Self {
            vertices: Vec::with_capacity(4096),
            indices: Vec::with_capacity(6144),
        }
    }

    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }

    pub fn push_quad(&mut self, v: [VertexTextured; 4]) {
        let base = self.vertices.len() as u16;
        self.vertices.extend_from_slice(&v);
        self.indices.extend_from_slice(&[
            base,
            base + 1,
            base + 2,
            base + 2,
            base + 3,
            base,
        ]);
    }
}

/// Builds visible faces for a 16x16x16 chunk using neighbor occlusion culling
pub fn build_chunk_mesh(
    world: &World,
    registry: &BlockRegistry,
    cx: i32,
    cy: i32,
    cz: i32,
) -> ChunkMesh {
    let mut mesh = ChunkMesh::new();
    let start_x = cx * 16;
    let start_y = cy * 16;
    let start_z = cz * 16;

    for y in start_y..(start_y + 16) {
        for z in start_z..(start_z + 16) {
            for x in start_x..(start_x + 16) {
                let id = world.get_block(x, y, z);
                if id == Block::Air.id() {
                    continue;
                }
                let props = registry.get(id);
                if props.draw == DrawType::Gas {
                    continue;
                }

                let fx = x as f32;
                let fy = y as f32;
                let fz = z as f32;

                // Alpha tag used by vertex shader to trigger waving water/leaves
                let alpha = if id == Block::Water.id() || id == Block::StillWater.id() {
                    0.75
                } else {
                    1.0
                };
                let top_col = PackedCol::make(255, 255, 255, (alpha * 255.0) as u8).0;
                let side_col = PackedCol::make(210, 210, 210, (alpha * 255.0) as u8).0;

                // Top face (+Y) visibility check
                let above = world.get_block(x, y + 1, z);
                if above == Block::Air.id() || registry.get(above).draw != DrawType::Opaque {
                    let tex_id = props.textures[1] as f32;
                    let u0 = (tex_id % 16.0) / 16.0;
                    let v0 = (tex_id / 16.0).floor() / 16.0;
                    let u1 = u0 + (1.0 / 16.0);
                    let v1 = v0 + (1.0 / 16.0);

                    mesh.push_quad([
                        VertexTextured { x: fx,       y: fy + 1.0, z: fz,       col: top_col, u: u0, v: v0 },
                        VertexTextured { x: fx + 1.0, y: fy + 1.0, z: fz,       col: top_col, u: u1, v: v0 },
                        VertexTextured { x: fx + 1.0, y: fy + 1.0, z: fz + 1.0, col: top_col, u: u1, v: v1 },
                        VertexTextured { x: fx,       y: fy + 1.0, z: fz + 1.0, col: top_col, u: u0, v: v1 },
                    ]);
                }

                // Front face (+Z) visibility check
                let front = world.get_block(x, y, z + 1);
                if front == Block::Air.id() || registry.get(front).draw != DrawType::Opaque {
                    let tex_id = props.textures[2] as f32;
                    let u0 = (tex_id % 16.0) / 16.0;
                    let v0 = (tex_id / 16.0).floor() / 16.0;
                    let u1 = u0 + (1.0 / 16.0);
                    let v1 = v0 + (1.0 / 16.0);

                    mesh.push_quad([
                        VertexTextured { x: fx,       y: fy,       z: fz + 1.0, col: side_col, u: u0, v: v1 },
                        VertexTextured { x: fx + 1.0, y: fy,       z: fz + 1.0, col: side_col, u: u1, v: v1 },
                        VertexTextured { x: fx + 1.0, y: fy + 1.0, z: fz + 1.0, col: side_col, u: u1, v: v0 },
                        VertexTextured { x: fx,       y: fy + 1.0, z: fz + 1.0, col: side_col, u: u0, v: v0 },
                    ]);
                }
            }
        }
    }

    mesh
}
