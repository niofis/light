use std::arch::aarch64::{
    float32x4_t, uint32x4_t, vaddq_f32, vaddvq_f32, vaddvq_u32, vandq_u32, vceqq_f32, vcgeq_f32,
    vcgtq_f32, vcleq_f32, vcltq_f32, vdivq_f32, vfmaq_f32, vgetq_lane_f32, vgetq_lane_u32,
    vld1q_dup_f32, vld1q_dup_u32, vld1q_lane_f32, vmaxq_f32, vmaxvq_u32, vminq_f32, vmulq_f32,
    vmvnq_u32, vreinterpretq_f32_u32, vreinterpretq_u32_f32, vsubq_f32,
};

pub type F32x4 = float32x4_t;
pub type Mask = uint32x4_t;

#[derive(Debug)]
pub struct ComparableF32x4(pub F32x4);

impl PartialEq for ComparableF32x4 {
    fn eq(&self, other: &Self) -> bool {
        get(self.0, 0) == get(other.0, 0)
            && get(self.0, 1) == get(other.0, 1)
            && get(self.0, 2) == get(other.0, 2)
            && get(self.0, 3) == get(other.0, 3)
    }
}

#[inline(always)]
pub fn set(vector: F32x4, value: f32, lane: usize) -> F32x4 {
    let idx = lane % 4;
    unsafe {
        match idx {
            1 => vld1q_lane_f32::<1>(&value, vector),
            2 => vld1q_lane_f32::<2>(&value, vector),
            3 => vld1q_lane_f32::<3>(&value, vector),
            _ => vld1q_lane_f32::<0>(&value, vector),
        }
    }
}

#[inline(always)]
pub fn get(vector: F32x4, lane: usize) -> f32 {
    let idx = lane % 4;
    unsafe {
        match idx {
            1 => vgetq_lane_f32::<1>(vector),
            2 => vgetq_lane_f32::<2>(vector),
            3 => vgetq_lane_f32::<3>(vector),
            _ => vgetq_lane_f32::<0>(vector),
        }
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

#[inline(always)]
pub fn new(a: f32, b: f32, c: f32, d: f32) -> F32x4 {
    let res = zero();
    let res = set(res, a, 0);
    let res = set(res, b, 1);
    let res = set(res, c, 2);
    let res = set(res, d, 3);
    res
}

#[inline(always)]
pub fn splat(a: f32) -> F32x4 {
    unsafe { vld1q_dup_f32(&a) }
}

#[inline(always)]
pub fn add(a: F32x4, b: F32x4) -> F32x4 {
    unsafe { vaddq_f32(a, b) }
}

#[inline(always)]
pub fn acc(a: F32x4) -> f32 {
    unsafe { vaddvq_f32(a) }
}

#[inline(always)]
pub fn sub(a: F32x4, b: F32x4) -> F32x4 {
    unsafe { vsubq_f32(a, b) }
}

#[inline(always)]
pub fn mul(a: F32x4, b: F32x4) -> F32x4 {
    unsafe { vmulq_f32(a, b) }
}

#[inline(always)]
pub fn div(a: F32x4, b: F32x4) -> F32x4 {
    unsafe { vdivq_f32(a, b) }
}

#[inline(always)]
pub fn mul_add(a: F32x4, b: F32x4, acc: F32x4) -> F32x4 {
    unsafe { vfmaq_f32(acc, a, b) }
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
    unsafe { vcgtq_f32(a, b) }
}

#[inline(always)]
pub fn gte(a: F32x4, b: F32x4) -> Mask {
    unsafe { vcgeq_f32(a, b) }
}

#[inline(always)]
pub fn lt(a: F32x4, b: F32x4) -> Mask {
    unsafe { vcltq_f32(a, b) }
}

#[inline(always)]
pub fn lte(a: F32x4, b: F32x4) -> Mask {
    unsafe { vcleq_f32(a, b) }
}

#[inline(always)]
pub fn eq(a: F32x4, b: F32x4) -> Mask {
    unsafe { vceqq_f32(a, b) }
}

#[inline(always)]
pub fn and_mask(a: Mask, b: Mask) -> Mask {
    unsafe { vandq_u32(a, b) }
}

#[inline(always)]
pub fn is_zero(a: Mask) -> bool {
    unsafe { vaddvq_u32(a) == 0 }
}

#[inline(always)]
pub fn any_true(a: Mask) -> bool {
    unsafe { vmaxvq_u32(a) != 0 }
}

#[inline(always)]
pub fn and_f32x4(a: F32x4, b: Mask) -> F32x4 {
    unsafe {
        let a_mask = vreinterpretq_u32_f32(a);
        let result = vandq_u32(a_mask, b);
        vreinterpretq_f32_u32(result)
    }
}

#[inline(always)]
pub fn extract_lane(a: Mask, lane: usize) -> u32 {
    let idx = lane % 4;
    unsafe {
        match idx {
            1 => vgetq_lane_u32::<1>(a),
            2 => vgetq_lane_u32::<2>(a),
            3 => vgetq_lane_u32::<3>(a),
            _ => vgetq_lane_u32::<0>(a),
        }
    }
}

#[inline(always)]
pub fn splat_mask(a: u32) -> Mask {
    unsafe { vld1q_dup_u32(&a) }
}

#[inline(always)]
pub fn min(a: F32x4, b: F32x4) -> F32x4 {
    unsafe { vminq_f32(a, b) }
}

#[inline(always)]
pub fn max(a: F32x4, b: F32x4) -> F32x4 {
    unsafe { vmaxq_f32(a, b) }
}

#[inline(always)]
pub fn not(a: Mask) -> Mask {
    unsafe { vmvnq_u32(a) }
}

#[inline(always)]
pub fn and(a: Mask, b: Mask) -> Mask {
    unsafe { vandq_u32(a, b) }
}
