use std::sync::Arc;

use ilios_types::{float::EPSILON, geometry::Triangle, ray::Ray};

use crate::simd::{self, F32x4};

#[derive(Clone, Debug)]
pub struct PackedTriangles {
    pub triangles: Vec<Arc<Triangle>>,
    pub origin: [F32x4; 3],
    pub edge1: [F32x4; 3],
    pub edge2: [F32x4; 3],
}

impl Default for PackedTriangles {
    fn default() -> PackedTriangles {
        PackedTriangles {
            triangles: vec![],
            origin: [simd::default(), simd::default(), simd::default()],
            // origin_x: simd::default(),
            // origin_y: simd::default(),
            // origin_z: simd::default(),
            edge1: [simd::default(), simd::default(), simd::default()],
            // edge1_x: simd::default(),
            // edge1_y: simd::default(),
            // edge1_z: simd::default(),
            edge2: [simd::default(), simd::default(), simd::default()],
            // edge2_x: simd::default(),
            // edge2_y: simd::default(),
            // edge2_z: simd::default(),
        }
    }
}

impl PackedTriangles {
    pub fn new(triangles: &[Arc<Triangle>]) -> PackedTriangles {
        let mut pt = PackedTriangles::default();
        for (i, triangle) in triangles.iter().enumerate() {
            pt.triangles.push(triangle.clone());
            pt.origin = [
                simd::set(pt.origin[0], triangle.origin.0, i),
                simd::set(pt.origin[1], triangle.origin.1, i),
                simd::set(pt.origin[2], triangle.origin.2, i),
            ];
            pt.edge1 = [
                simd::set(pt.edge1[0], triangle.edge1.0, i),
                simd::set(pt.edge1[1], triangle.edge1.1, i),
                simd::set(pt.edge1[2], triangle.edge1.2, i),
            ];
            pt.edge2 = [
                simd::set(pt.edge2[0], triangle.edge2.0, i),
                simd::set(pt.edge2[1], triangle.edge2.1, i),
                simd::set(pt.edge2[2], triangle.edge2.2, i),
            ];
        }
        pt
    }
    pub fn intersect(&self, ray: &Ray) -> Option<F32x4> {
        let max = simd::splat(f32::from_bits(0x3F80000A));
        let epsilon = simd::splat(f32::from_bits(0x35A00000));

        let zero = simd::splat(0.0);
        let direction = [
            simd::splat(ray.direction.0),
            simd::splat(ray.direction.1),
            simd::splat(ray.direction.2),
        ];

        let pvec = simd::cross(&direction, &self.edge2);
        let det = simd::dot(&self.edge1, &pvec);
        let inv_det = simd::div(simd::splat(1.0), det);

        let ray_origin_x = simd::splat(ray.origin.0);
        let ray_origin_y = simd::splat(ray.origin.1);
        let ray_origin_z = simd::splat(ray.origin.2);
        let tvec = [
            simd::sub(ray_origin_x, self.origin[0]),
            simd::sub(ray_origin_y, self.origin[1]),
            simd::sub(ray_origin_z, self.origin[2]),
        ];
        let u = simd::mul(simd::dot(&tvec, &pvec), inv_det);

        let gt_u = simd::gte(u, zero);
        let let_u = simd::lte(u, max);

        let mask = simd::and_mask(gt_u, let_u);

        if !simd::any_true(mask) {
            return None;
        }

        let qvec = simd::cross(&tvec, &self.edge1);

        let v = simd::mul(simd::dot(&direction, &qvec), inv_det);

        let lt_v = simd::gte(v, zero);
        let gt_v = simd::lte(simd::add(u, v), max);

        let mask_v = simd::and_mask(lt_v, gt_v);

        let mask = simd::and_mask(mask, mask_v);

        if !simd::any_true(mask) {
            return None;
        }

        let t = simd::mul(simd::dot(&self.edge2, &qvec), inv_det);

        let mask_t = simd::gt(t, epsilon);

        let mask = simd::and_mask(mask, mask_t);

        if !simd::any_true(mask) {
            return None;
        }

        Some(simd::and_f32x4(t, mask))
    }
}

#[cfg(test)]
mod tests {
    use ilios_types::{
        geometry::{Normal, Point},
        ray::Ray,
    };

    use crate::{
        geometry::PackedTriangles,
        simd::{self, ComparableF32x4},
    };

    #[test]
    fn test_intersect() {
        /*
            Triangle { origin: Point(15.0, -6.0000024, -15.0), edge1: Vector(-30.0, 0.0, 0.0), edge2: Vector(0.0, 4.7683716e-6, 30.0), normal: Normal(0.0, 1.0, -1.5894572e-7), material: Diffuse(Color(1.0, 1.0, 1.0)), pt2: Point(-15.0, -6.0000024, -15.0), pt3: Point(15.0, -5.9999976, 15.0) }
            Ray { origin: Point(0.80026245, 4.7896767, -45.0), direction: Normal(0.077010185, -0.26081756, 0.9623116), direction_reciprocal: [12.985295, -3.8340976, 1.0391644], max_distance: inf, refraction_index: 1.0 }
            Some(41.368675)

        Ray { origin: Point(0.80026245, 4.7896767, -45.0), direction: Normal(0.077010185, -0.26081756, 0.9623116), direction_reciprocal: [12.985295, -3.8340976, 1.0391644], max_distance: inf, refraction_index: 1.0 }

        Some(41.368675)
        */

        // let v0 = Point::new(15.0, -6.0000024, -15.0);
        // let origin = Point::new(0.80026245, 4.7896767, -45.0);
        // let edge1 = Vector::new(-30.0, 0.0, 0.0);
        // let edge2 = Vector::new(0.0, 4.7683716e-6, 30.0);
        // let direction = Normal::new(0.077010185, -0.26081756, 0.9623116);
        // let pvec = direction.cross(&edge2);

        // let edge1 = Vector::new(-30.0, 0.0, 0.0);
        // let det = edge1.dot(&pvec);
        // println!("AKI2 det: {:?}", det);
        // let inv_det = 1.0 / det;
        // let tvec = &origin - &v0;
        // let u = tvec.dot(&pvec) * inv_det;
        // println!("AKI2 u: {:?}", u);

        // let qvec = tvec.cross(&edge1);
        // let v = direction.dot(&qvec) * inv_det;
        // println!("AKI2 v: {:?}", v);

        let pt = PackedTriangles {
            triangles: vec![],
            origin: [
                simd::new(15.0, 15.0, 15.0, 0.0),
                simd::new(-6.0000024, -6.0000024, -6.0000024, 0.0),
                simd::new(-15.0, -15.0, -15.0, 0.0),
            ],
            // origin_x: simd::new(15.0, 15.0, 15.0, 0.0),
            // origin_y: simd::new(-6.0000024, -6.0000024, -6.0000024, 0.0),
            // origin_z: simd::new(-15.0, -15.0, -15.0, 0.0),
            edge1: [
                simd::new(-30.0, -30.0, -30.0, -30.0),
                simd::new(0.0, 0.0, 0.0, 0.0),
                simd::new(0.0, 0.0, 0.0, 0.0),
            ],
            // edge1_x: simd::new(-30.0, -30.0, -30.0, -30.0),
            // edge1_y: simd::new(0.0, 0.0, 0.0, 0.0),
            // edge1_z: simd::new(0.0, 0.0, 0.0, 0.0),
            edge2: [
                simd::new(0.0, 0.0, 0.0, 0.0),
                simd::new(4.7683716e-6, 4.7683716e-6, 4.7683716e-6, 4.7683716e-6),
                simd::new(30.0, 30.0, 30.0, 30.0),
            ],
            // edge2_x: simd::new(0.0, 0.0, 0.0, 0.0),
            // edge2_y: simd::new(4.7683716e-6, 4.7683716e-6, 4.7683716e-6, 4.7683716e-6),
            // edge2_z: simd::new(30.0, 30.0, 30.0, 30.0),
        };
        let ray = Ray::new(
            Point(0.80026245, 4.7896767, -45.0),
            Normal(0.077010185, -0.26081756, 0.9623116),
            f32::INFINITY,
            1.0,
        );
        assert_eq!(
            pt.intersect(&ray).map(|v| ComparableF32x4(v)),
            Some(ComparableF32x4(simd::new(
                41.36868, 41.36868, 41.36868, 0.0
            )))
        );
    }
}
