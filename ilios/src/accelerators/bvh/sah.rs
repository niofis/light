use std::sync::Arc;

use ilios_types::{
    bounding_box::BoundingBox,
    float::Float,
    geometry::{Axis, Triangle},
    ray::Ray,
};

use crate::{
    accelerators::bvh::types::{BvhElement, BvhNodeWithSkip},
    geometry::PackedTriangles,
};

pub fn build(prms: &[Arc<Triangle>], total_nodes: &mut usize) -> Vec<BvhNodeWithSkip> {
    let bvh = sah_grouping(&prms, total_nodes);
    let mut bvh_array: Vec<BvhNodeWithSkip> = vec![];
    flatten_bvh(&bvh, &mut bvh_array);
    bvh_array
}

pub fn trace<'a>(array: &'a [BvhNodeWithSkip], ray: &Ray, prm_vec: &mut Vec<&'a PackedTriangles>) {
    let mut idx = 0;
    let len = array.len();
    while idx < len {
        let BvhNodeWithSkip(bounding_box, primitives, scape_idx) = &array[idx];
        if let Some(bounding_box) = bounding_box
            && bounding_box.intersect(ray)
        {
            idx += 1;
            if let Some(primitives) = primitives {
                prm_vec.push(primitives);
            }
        } else {
            idx = *scape_idx
        }
    }
}

// preorder traversal of the binary tree
fn flatten_bvh(element: &BvhElement, array: &mut Vec<BvhNodeWithSkip>) {
    // This is the current element idx so we can come back later
    let current_idx = array.len();
    // We push right-index as 0 initially
    array.push(BvhNodeWithSkip(None, None, 0));
    match element {
        BvhElement::Node {
            left,
            right,
            bounding_box,
        } => {
            // keep adding to the array in preorder
            flatten_bvh(left, array);
            // when done it means that the next element in the array will be
            // the right child of the current element
            // let right_idx = array.len();
            // array[current_idx].1 = right_idx;
            // continue with the right subtree
            flatten_bvh(right, array);
            array[current_idx].0 = Some(bounding_box.clone());
            array[current_idx].2 = array.len();
        }
        BvhElement::Empty => { /* we stop */ }
        BvhElement::Leaf {
            bounding_box,
            packed_primitives,
            ..
        } => {
            array[current_idx].0 = Some(bounding_box.clone());
            array[current_idx].1 = Some(packed_primitives.clone());
            array[current_idx].2 = current_idx + 1;
        }
    };
}

fn sah_grouping(primitives: &[Arc<Triangle>], total_nodes: &mut usize) -> BvhElement {
    if primitives.is_empty() {
        return BvhElement::Empty;
    }

    if primitives.len() <= 4 {
        let pt = PackedTriangles::new(primitives);
        return BvhElement::Leaf {
            primitives: primitives.to_vec(),
            packed_primitives: Box::new(pt),
            bounding_box: primitives.iter().fold(BoundingBox::default(), |bb, prm| {
                bb.combine(&prm.bounding_box())
            }),
        };
    }

    *total_nodes += 1;
    let (left_group, right_group) = sah_split(primitives);

    BvhElement::Node {
        bounding_box: primitives.iter().fold(BoundingBox::default(), |bb, prm| {
            bb.combine(&prm.bounding_box())
        }),
        left: Box::new(sah_grouping(&left_group, total_nodes)),
        right: Box::new(sah_grouping(&right_group, total_nodes)),
    }
}

pub fn sah_split(primitives: &[Arc<Triangle>]) -> (Vec<Arc<Triangle>>, Vec<Arc<Triangle>>) {
    let mut min_point = primitives[0].bounding_box().centroid;
    let mut max_point = min_point.clone();

    for primitive in primitives {
        min_point = min_point.min(&primitive.bounding_box().centroid);
        max_point = max_point.max(&primitive.bounding_box().centroid);
    }

    let extents = &max_point - &min_point;

    let selected_axis = if extents.get_component(Axis::X) > extents.get_component(Axis::Y)
        && extents.get_component(Axis::X) > extents.get_component(Axis::Z)
    {
        Axis::X
    } else if extents.get_component(Axis::Y) > extents.get_component(Axis::Z) {
        Axis::Y
    } else {
        Axis::Z
    };

    let extent = extents.get_component(selected_axis);

    // Put all primitives in the different buckets
    const BUCKETS_COUNT: usize = 12;
    let mut buckets: [Vec<Arc<Triangle>>; BUCKETS_COUNT] = Default::default();
    let bucket_size = extent / ((BUCKETS_COUNT - 1) as Float);

    for primitive in primitives {
        let bucket_id = ((primitive
            .bounding_box()
            .centroid
            .get_component(selected_axis)
            - min_point.get_component(selected_axis))
            / bucket_size)
            .floor() as usize;
        buckets[bucket_id].push(primitive.clone());
    }

    // Calculate each bucket bounding box
    let buckets_bb = buckets
        .iter()
        .map(|primitives| {
            primitives.iter().fold(BoundingBox::default(), |bb, prm| {
                bb.combine(&prm.bounding_box())
            })
        })
        .collect::<Vec<BoundingBox>>();

    let partitions_costs = (1..BUCKETS_COUNT)
        .map(|pid| {
            let left_cost = buckets_bb[0..pid]
                .iter()
                .fold(BoundingBox::default(), |a, b| a.combine(b))
                .surface_area()
                * (buckets[0..pid]
                    .iter()
                    .fold(0, |acc, primitives| acc + primitives.len()) as Float);
            let right_cost = buckets_bb[pid..]
                .iter()
                .fold(BoundingBox::default(), |a, b| a.combine(b))
                .surface_area()
                * (buckets[pid..]
                    .iter()
                    .fold(0, |acc, primitives| acc + primitives.len()) as Float);
            left_cost + right_cost
        })
        .collect::<Vec<Float>>();

    let mut split_bucket = 0;
    let mut min_cost = Float::MAX;
    for idx in 0..(BUCKETS_COUNT - 1) {
        let cost = partitions_costs[idx];
        if cost < min_cost {
            min_cost = cost;
            split_bucket = idx + 1;
        }
    }

    let left_group: Vec<Arc<Triangle>> =
        buckets[0..split_bucket]
            .into_iter()
            .fold(Vec::new(), |mut acc, el| {
                acc.append(&mut el.clone());
                acc
            });

    let right_group: Vec<Arc<Triangle>> =
        buckets[split_bucket..]
            .into_iter()
            .fold(Vec::new(), |mut acc, el| {
                acc.append(&mut el.clone());
                acc
            });

    (left_group, right_group)
}
