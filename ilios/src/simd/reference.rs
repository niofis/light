use std::ops::{BitAnd, Not};

pub type F32x4 = [f32; 4];
pub type Mask = [u32; 4];

#[inline(always)]
pub fn set(vector: F32x4, value: f32, lane: usize) -> F32x4 {
    let idx = lane % 4;
    let mut result = vector;
    result[idx] = value;
    result
}

#[inline(always)]
pub fn get(vector: F32x4, lane: usize) -> f32 {
    let idx = lane % 4;
    vector[idx]
}

#[inline(always)]
pub fn default() -> F32x4 {
    [0.0, 0.0, 0.0, 0.0]
}

#[inline(always)]
pub fn new(a: f32, b: f32, c: f32, d: f32) -> F32x4 {
    [a, b, c, d]
}

#[inline(always)]
pub fn splat(a: f32) -> F32x4 {
    [a, a, a, a]
}

#[inline(always)]
pub fn add(a: F32x4, b: F32x4) -> F32x4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

#[inline(always)]
pub fn acc(a: F32x4) -> f32 {
    a[0] + a[1] + a[2] + a[3]
}

#[inline(always)]
pub fn sub(a: F32x4, b: F32x4) -> F32x4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

#[inline(always)]
pub fn mul(a: F32x4, b: F32x4) -> F32x4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

#[inline(always)]
pub fn div(a: F32x4, b: F32x4) -> F32x4 {
    [a[0] / b[0], a[1] / b[1], a[2] / b[2], a[3] / b[3]]
}

#[inline(always)]
pub fn mul_add(a: F32x4, b: F32x4, c: F32x4) -> F32x4 {
    [
        a[0] * b[0] + c[0],
        a[1] * b[1] + c[1],
        a[2] * b[2] + c[2],
        a[3] * b[3] + c[3],
    ]
}

#[inline(always)]
pub fn cross(a: &[F32x4; 3], b: &[F32x4; 3]) -> [F32x4; 3] {
    let x = sub(mul(a[1], b[2]), mul(a[2], b[1]));
    let y = sub(mul(a[2], b[0]), mul(a[0], b[2]));
    let z = sub(mul(a[0], b[1]), mul(a[1], b[0]));
    [x, y, z]
}

#[inline(always)]
pub fn dot(a: &[F32x4; 3], b: &[F32x4; 3]) -> F32x4 {
    let res = splat(0.0);
    let res = mul_add(a[0], b[0], res);
    let res = mul_add(a[1], b[1], res);
    mul_add(a[2], b[2], res)
}

#[inline(always)]
pub fn gt(a: F32x4, b: F32x4) -> Mask {
    [
        if a[0] > b[0] { u32::MAX } else { 0 },
        if a[1] > b[1] { u32::MAX } else { 0 },
        if a[2] > b[2] { u32::MAX } else { 0 },
        if a[3] > b[3] { u32::MAX } else { 0 },
    ]
}

#[inline(always)]
pub fn gte(a: F32x4, b: F32x4) -> Mask {
    [
        if a[0] >= b[0] { u32::MAX } else { 0 },
        if a[1] >= b[1] { u32::MAX } else { 0 },
        if a[2] >= b[2] { u32::MAX } else { 0 },
        if a[3] >= b[3] { u32::MAX } else { 0 },
    ]
}

#[inline(always)]
pub fn lt(a: F32x4, b: F32x4) -> Mask {
    [
        if a[0] < b[0] { u32::MAX } else { 0 },
        if a[1] < b[1] { u32::MAX } else { 0 },
        if a[2] < b[2] { u32::MAX } else { 0 },
        if a[3] < b[3] { u32::MAX } else { 0 },
    ]
}

#[inline(always)]
pub fn lte(a: F32x4, b: F32x4) -> Mask {
    [
        if a[0] <= b[0] { u32::MAX } else { 0 },
        if a[1] <= b[1] { u32::MAX } else { 0 },
        if a[2] <= b[2] { u32::MAX } else { 0 },
        if a[3] <= b[3] { u32::MAX } else { 0 },
    ]
}

#[inline(always)]
pub fn eq(a: F32x4, b: F32x4) -> Mask {
    [
        if a[0] == b[0] { u32::MAX } else { 0 },
        if a[1] == b[1] { u32::MAX } else { 0 },
        if a[2] == b[2] { u32::MAX } else { 0 },
        if a[3] == b[3] { u32::MAX } else { 0 },
    ]
}

#[inline(always)]
pub fn and_mask(a: Mask, b: Mask) -> Mask {
    [a[0] & b[0], a[1] & b[1], a[2] & b[2], a[3] & b[3]]
}

#[inline(always)]
pub fn is_zero(a: Mask) -> bool {
    (a[0] + a[1] + a[2] + a[3]) == 0
}

#[inline(always)]
pub fn any_true(a: Mask) -> bool {
    (a[0] | a[1] | a[2] | a[3]) != 0
}

#[inline(always)]
pub fn and_f32x4(a: F32x4, b: Mask) -> F32x4 {
    [
        f32::from_bits(a[0].to_bits() & b[0]),
        f32::from_bits(a[1].to_bits() & b[1]),
        f32::from_bits(a[2].to_bits() & b[2]),
        f32::from_bits(a[3].to_bits() & b[3]),
    ]
}

#[inline(always)]
pub fn extract_lane(a: Mask, lane: usize) -> u32 {
    let idx = lane % 4;
    a[idx]
}

#[inline(always)]
pub fn splat_mask(a: u32) -> Mask {
    [a, a, a, a]
}

#[inline(always)]
pub fn min(a: F32x4, b: F32x4) -> F32x4 {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

#[inline(always)]
pub fn max(a: F32x4, b: F32x4) -> F32x4 {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

#[inline(always)]
pub fn not(a: Mask) -> Mask {
    [a[0].not(), a[1].not(), a[2].not(), a[3].not()]
}

#[inline(always)]
pub fn and(a: Mask, b: Mask) -> Mask {
    [
        a[0].bitand(b[0]),
        a[1].bitand(b[1]),
        a[2].bitand(b[2]),
        a[3].bitand(b[3]),
    ]
}
