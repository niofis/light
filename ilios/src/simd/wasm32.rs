use std::arch::wasm32::{
    f32x4, f32x4_add, f32x4_div, f32x4_eq, f32x4_extract_lane, f32x4_ge, f32x4_gt, f32x4_le,
    f32x4_lt, f32x4_mul, f32x4_pmax, f32x4_pmin, f32x4_replace_lane, f32x4_splat, f32x4_sub,
    u32x4_extract_lane, v128, v128_and, v128_any_true, v128_not,
};

pub type F32x4 = v128;
pub type Mask = v128;

#[inline(always)]
pub fn set(vector: F32x4, value: f32, lane: usize) -> F32x4 {
    let idx = lane % 4;
    match idx {
        1 => f32x4_replace_lane::<1>(vector, value),
        2 => f32x4_replace_lane::<2>(vector, value),
        3 => f32x4_replace_lane::<3>(vector, value),
        _ => f32x4_replace_lane::<0>(vector, value),
    }
}

#[inline(always)]
pub fn get(vector: F32x4, lane: usize) -> f32 {
    let idx = lane % 4;
    match idx {
        1 => f32x4_extract_lane::<1>(vector),
        2 => f32x4_extract_lane::<2>(vector),
        3 => f32x4_extract_lane::<3>(vector),
        _ => f32x4_extract_lane::<0>(vector),
    }
}

#[inline(always)]
pub fn default() -> F32x4 {
    zero()
}

#[inline(always)]
fn zero() -> F32x4 {
    splat(0.0)
}

#[allow(dead_code)]
#[inline(always)]
pub fn new(a: f32, b: f32, c: f32, d: f32) -> F32x4 {
    f32x4(a, b, c, d)
}

#[inline(always)]
pub fn splat(a: f32) -> F32x4 {
    f32x4_splat(a)
}

#[inline(always)]
pub fn add(a: F32x4, b: F32x4) -> F32x4 {
    f32x4_add(a, b)
}

#[allow(dead_code)]
#[inline(always)]
pub fn acc(a: F32x4) -> f32 {
    f32x4_extract_lane::<0>(a)
        + f32x4_extract_lane::<1>(a)
        + f32x4_extract_lane::<2>(a)
        + f32x4_extract_lane::<3>(a)
}

#[inline(always)]
pub fn sub(a: F32x4, b: F32x4) -> F32x4 {
    f32x4_sub(a, b)
}

#[inline(always)]
pub fn mul(a: F32x4, b: F32x4) -> F32x4 {
    f32x4_mul(a, b)
}

#[inline(always)]
pub fn div(a: F32x4, b: F32x4) -> F32x4 {
    f32x4_div(a, b)
}

#[inline(always)]
pub fn mul_add(a: F32x4, b: F32x4, acc: F32x4) -> F32x4 {
    f32x4_add(acc, f32x4_mul(a, b))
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
    let res = mul_add(a[0], b[0], zero());
    let res = mul_add(a[1], b[1], res);
    mul_add(a[2], b[2], res)
}

#[inline(always)]
pub fn gt(a: F32x4, b: F32x4) -> Mask {
    f32x4_gt(a, b)
}

#[inline(always)]
pub fn gte(a: F32x4, b: F32x4) -> Mask {
    f32x4_ge(a, b)
}

#[allow(dead_code)]
#[inline(always)]
pub fn lt(a: F32x4, b: F32x4) -> Mask {
    f32x4_lt(a, b)
}

#[inline(always)]
pub fn lte(a: F32x4, b: F32x4) -> Mask {
    f32x4_le(a, b)
}

#[allow(dead_code)]
#[inline(always)]
pub fn eq(a: F32x4, b: F32x4) -> Mask {
    f32x4_eq(a, b)
}

#[inline(always)]
pub fn and_mask(a: Mask, b: Mask) -> Mask {
    v128_and(a, b)
}

#[inline(always)]
pub fn is_zero(a: Mask) -> bool {
    (u32x4_extract_lane::<0>(a)
        + u32x4_extract_lane::<1>(a)
        + u32x4_extract_lane::<2>(a)
        + u32x4_extract_lane::<3>(a))
        == 0
}

#[inline(always)]
pub fn any_true(a: Mask) -> bool {
    v128_any_true(a)
}

#[inline(always)]
pub fn and_f32x4(a: F32x4, b: Mask) -> F32x4 {
    v128_and(a, b)
}

#[inline(always)]
pub fn extract_lane(a: Mask, lane: usize) -> u32 {
    let idx = lane % 4;
    match idx {
        1 => u32x4_extract_lane::<1>(a),
        2 => u32x4_extract_lane::<2>(a),
        3 => u32x4_extract_lane::<3>(a),
        _ => u32x4_extract_lane::<0>(a),
    }
}

#[inline(always)]
pub fn min(a: F32x4, b: F32x4) -> F32x4 {
    f32x4_pmin(a, b)
}

#[inline(always)]
pub fn max(a: F32x4, b: F32x4) -> F32x4 {
    f32x4_pmax(a, b)
}

#[inline(always)]
pub fn not(a: Mask) -> Mask {
    v128_not(a)
}

#[inline(always)]
pub fn and(a: Mask, b: Mask) -> Mask {
    v128_and(a, b)
}
