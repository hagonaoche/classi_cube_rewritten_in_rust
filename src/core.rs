// src/core.rs - Port of ClassiCube Core.h

pub type CcUint8 = u8;
pub type CcInt8 = i8;
pub type CcUint16 = u16;
pub type CcInt16 = i16;
pub type CcUint32 = u32;
pub type CcInt32 = i32;
pub type CcUint64 = u64;
pub type CcInt64 = i64;
pub type CcBool = bool;
pub type CcCodepoint = u32;

/// Equivalent to ClassiCube's `cc_string` (pointer + length + capacity)
pub struct CcString<'a> {
    pub buffer: &'a mut [u8],
    pub length: usize,
}

impl<'a> CcString<'a> {
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buffer[..self.length]).unwrap_or("")
    }

    pub fn clear(&mut self) {
        self.length = 0;
    }
}

/// Core 3D vector used across physics, world coords, and rendering
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Packed RGBA color (matches ClassiCube's PackedCol)
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PackedCol(pub u32);

impl PackedCol {
    pub const fn make(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }
}
