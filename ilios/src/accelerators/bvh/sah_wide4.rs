use std::{collections::VecDeque, sync::Arc};

use ilios_types::{bounding_box::BoundingBox, geometry::Triangle, ray::Ray};

use crate::{
    accelerators::bvh::{
        sah::sah_split,
        types::{PackedBoundingBox, PackedBvhElement, PackedBvhNodeWithChildrenIdxs},
    },
    geometry::PackedTriangles,
    simd::{self, Mask},
};

pub fn build(
    prms: &[Arc<Triangle>],
    total_nodes: &mut usize,
) -> Vec<PackedBvhNodeWithChildrenIdxs> {
    let bvh = packed_bvh(&prms, total_nodes);
    let mut packed_bvh_array: Vec<PackedBvhNodeWithChildrenIdxs> = vec![];
    flatten_packed_bvh(&bvh, &mut packed_bvh_array);
    packed_bvh_array
}

pub fn trace<'a>(
    array: &'a [PackedBvhNodeWithChildrenIdxs],
    ray: &Ray,
    prm_vec: &mut Vec<&'a PackedTriangles>,
) {
    let mut to_visit = VecDeque::with_capacity(32);
    to_visit.push_back(0);
    while !to_visit.is_empty() {
        let idx = to_visit.pop_front().unwrap();

        let PackedBvhNodeWithChildrenIdxs(packed_bb, primitives, children_idx) = &array[idx];

        if let Some(packed_bb) = &packed_bb {
            let hits = packed_intersect(packed_bb, ray);

            if !simd::any_true(hits) {
                continue;
            }

            if simd::extract_lane(hits, 0) > 0 {
                to_visit.push_back(children_idx[0]);
            }
            if simd::extract_lane(hits, 1) > 0 {
                to_visit.push_back(children_idx[1])
            }
            if simd::extract_lane(hits, 2) > 0 {
                to_visit.push_back(children_idx[2]);
            }
            if simd::extract_lane(hits, 3) > 0 {
                to_visit.push_back(children_idx[3]);
            }
        } else if let Some(primitives) = primitives {
            prm_vec.push(primitives);
        }
    }
}

fn packed_intersect(packed_bb: &PackedBoundingBox, ray: &Ray) -> Mask {
    let Ray {
        origin,
        direction_reciprocal,
        ..
    } = ray;
    let [dxi, dyi, dzi] = *direction_reciprocal;
    let (x_near, x_far) = if dxi < 0.0 {
        (packed_bb.max[0], packed_bb.min[0])
    } else {
        (packed_bb.min[0], packed_bb.max[0])
    };

    let (y_near, y_far) = if dyi < 0.0 {
        (packed_bb.max[1], packed_bb.min[1])
    } else {
        (packed_bb.min[1], packed_bb.max[1])
    };

    let (z_near, z_far) = if dzi < 0.0 {
        (packed_bb.max[2], packed_bb.min[2])
    } else {
        (packed_bb.min[2], packed_bb.max[2])
    };

    let ray_origin_x = simd::splat(origin.0);
    let ray_origin_y = simd::splat(origin.1);
    let ray_origin_z = simd::splat(origin.2);
    let dxi_x4 = simd::splat(dxi);
    let dyi_x4 = simd::splat(dyi);
    let dzi_x4 = simd::splat(dzi);

    let t_x_near = simd::mul(simd::sub(x_near, ray_origin_x), dxi_x4);
    let t_y_far = simd::mul(simd::sub(y_far, ray_origin_y), dyi_x4);

    let mask = simd::lte(t_x_near, t_y_far) as Mask;

    if !simd::any_true(mask) {
        return mask;
    }

    let t_y_near = simd::mul(simd::sub(y_near, ray_origin_y), dyi_x4);
    let t_x_far = simd::mul(simd::sub(x_far, ray_origin_x), dxi_x4);

    let t_mask = simd::lte(t_y_near, t_x_far) as Mask;
    let mask = simd::and(mask, t_mask);

    if !simd::any_true(mask) {
        return mask;
    }

    let tmin = simd::max(t_y_near, t_x_near);
    let tmax = simd::min(t_y_far, t_x_far);

    let t_z_near = simd::mul(simd::sub(z_near, ray_origin_z), dzi_x4);
    let t_z_far = simd::mul(simd::sub(z_far, ray_origin_z), dzi_x4);

    let t_mask_1 = simd::not(simd::gt(t_z_near, tmax));
    let t_mask_2 = simd::not(simd::gt(tmin, t_z_far));

    let t_mask = simd::and(t_mask_1, t_mask_2);

    simd::and(mask, t_mask)
}

// fn packed_rec_trace<'a>(
//     packed_bvh: &'a PackedBvhElement,
//     ray: &Ray,
//     prm_vec: &mut Vec<&'a PackedTriangles>,
// ) {
//     match packed_bvh {
//         PackedBvhElement::Empty => (),
//         PackedBvhElement::Node {
//             packed_bb,
//             children,
//         } => {
//             let mask = packed_intersect(packed_bb, ray);
//
//             if simd::extract_lane(mask, 0) > 0 {
//                 packed_rec_trace(&children[0], ray, prm_vec);
//             }
//             if simd::extract_lane(mask, 1) > 0 {
//                 packed_rec_trace(&children[1], ray, prm_vec);
//             }
//             if simd::extract_lane(mask, 2) > 0 {
//                 packed_rec_trace(&children[2], ray, prm_vec);
//             }
//             if simd::extract_lane(mask, 3) > 0 {
//                 packed_rec_trace(&children[3], ray, prm_vec);
//             }
//         }
//         PackedBvhElement::Leaf { packed_primitives } => prm_vec.push(packed_primitives),
//     }
// }

fn packed_bvh(primitives: &[Arc<Triangle>], total_nodes: &mut usize) -> PackedBvhElement {
    if primitives.is_empty() {
        return PackedBvhElement::Empty;
    }

    if primitives.len() <= 4 {
        let pt = PackedTriangles::new(primitives);
        return PackedBvhElement::Leaf {
            packed_primitives: Box::new(pt),
        };
    }

    *total_nodes += 1;
    let (first_half, second_half) = sah_split(primitives);
    let (first_quarter, second_quarter) = sah_split(&first_half);
    let (third_quarter, fourth_quarter) = sah_split(&second_half);

    let q1_bb = triangles_bb(&first_quarter);
    let q2_bb = triangles_bb(&second_quarter);
    let q3_bb = triangles_bb(&third_quarter);
    let q4_bb = triangles_bb(&fourth_quarter);

    let q1_el = packed_bvh(&first_quarter, total_nodes);
    let q2_el = packed_bvh(&second_quarter, total_nodes);
    let q3_el = packed_bvh(&third_quarter, total_nodes);
    let q4_el = packed_bvh(&fourth_quarter, total_nodes);

    let mut packed_bb = PackedBoundingBox::default();

    for (i, bb) in [q1_bb, q2_bb, q3_bb, q4_bb].iter().enumerate() {
        packed_bb.max = [
            simd::set(packed_bb.max[0], bb.max.0, i),
            simd::set(packed_bb.max[1], bb.max.1, i),
            simd::set(packed_bb.max[2], bb.max.2, i),
        ];
        packed_bb.min = [
            simd::set(packed_bb.min[0], bb.min.0, i),
            simd::set(packed_bb.min[1], bb.min.1, i),
            simd::set(packed_bb.min[2], bb.min.2, i),
        ];
    }

    let children = [
        Box::new(q1_el),
        Box::new(q2_el),
        Box::new(q3_el),
        Box::new(q4_el),
    ];

    PackedBvhElement::Node {
        packed_bb,
        children,
    }
}

fn triangles_bb(trs: &[Arc<Triangle>]) -> BoundingBox {
    trs.iter().fold(BoundingBox::default(), |acc, tr| {
        acc.combine(&tr.bounding_box())
    })
}

// preorder traversal of the binary tree
fn flatten_packed_bvh(element: &PackedBvhElement, array: &mut Vec<PackedBvhNodeWithChildrenIdxs>) {
    // This is the current element idx so we can come back later
    let current_idx = array.len();
    // We push right-index as 0 initially
    array.push(PackedBvhNodeWithChildrenIdxs(None, None, [0, 0, 0, 0]));
    match element {
        PackedBvhElement::Node {
            packed_bb,
            children,
        } => {
            array[current_idx].0 = Some(packed_bb.clone());

            let next_child = current_idx + 1;
            flatten_packed_bvh(&children[0], array);
            array[current_idx].2[0] = next_child;
            let next_child = array.len();
            flatten_packed_bvh(&children[1], array);
            array[current_idx].2[1] = next_child;
            let next_child = array.len();
            flatten_packed_bvh(&children[2], array);
            array[current_idx].2[2] = next_child;
            let next_child = array.len();
            flatten_packed_bvh(&children[3], array);
            array[current_idx].2[3] = next_child;
        }
        PackedBvhElement::Empty => { /* we stop */ }
        PackedBvhElement::Leaf {
            packed_primitives, ..
        } => {
            array[current_idx].0 = None;
            array[current_idx].1 = Some(packed_primitives.clone());
        }
    };
}
