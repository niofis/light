use std::sync::Arc;

use ilios_types::bounding_box::{self, BoundingBox};
use ilios_types::float::Float;
use ilios_types::geometry::{Axis, Point, Triangle, Vector};
use ilios_types::ray::Ray;

use crate::geometry::PackedTriangles;
use crate::simd;
use crate::trace::Trace;

#[derive(Clone, Debug)]
pub struct BoundingVolumeHierarchy {
    root: BvhElement,
    array: Vec<BvhElementWithSkip>,
}

#[derive(Clone, Debug)]
enum BvhElement {
    Empty,
    Node {
        bounding_box: BoundingBox,
        left: Box<BvhElement>,
        right: Box<BvhElement>,
    },
    Leaf {
        primitives: Vec<Arc<Triangle>>,
        packed_primitives: Box<PackedTriangles>,
        bounding_box: BoundingBox,
    },
}

#[derive(Clone, Debug)]
#[repr(align(64))]
struct BvhElementWithSkip(Option<BoundingBox>, Option<Box<PackedTriangles>>, usize);

#[derive(Clone, Copy, Debug)]
pub enum BvhBuildMethod {
    Octree,
    Sah,
}

fn rec_trace<'a>(bvh: &'a BvhElement, ray: &Ray, prm_vec: &mut Vec<&'a PackedTriangles>) {
    match bvh {
        BvhElement::Empty => (),
        BvhElement::Node {
            bounding_box,
            left,
            right,
        } => {
            if bounding_box.intersect(ray) {
                rec_trace(left, ray, prm_vec);
                rec_trace(right, ray, prm_vec);
            }
        }
        BvhElement::Leaf {
            primitives: _,
            bounding_box,
            packed_primitives,
        } => {
            if bounding_box.intersect(ray) {
                prm_vec.push(packed_primitives)
            }
        }
    }
}

fn non_rec_trace<'a>(
    array: &'a [BvhElementWithSkip],
    ray: &Ray,
    prm_vec: &mut Vec<&'a PackedTriangles>,
) {
    let mut idx = 0;
    let len = array.len();
    while idx < len {
        let BvhElementWithSkip(bounding_box, primitives, scape_idx) = &array[idx];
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

impl Trace for BoundingVolumeHierarchy {
    fn trace(&self, ray: &Ray) -> Option<Vec<&PackedTriangles>> {
        let mut idx_vec: Vec<&PackedTriangles> = Vec::with_capacity(256);

        // rec_trace(&self.root, ray, &mut idx_vec);
        non_rec_trace(&self.array, ray, &mut idx_vec);

        if idx_vec.is_empty() {
            None
        } else {
            Some(idx_vec)
        }
    }
}

fn octree_grouping(items: &[Arc<Triangle>]) -> BvhElement {
    if items.is_empty() {
        return BvhElement::Empty;
    }

    // Termination condition, checks the size of the items for this group
    // and returns a leaf node, which has no left/right children
    if items.len() <= 4 {
        let mut pt = PackedTriangles::default();
        for (i, triangle) in items.iter().enumerate() {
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
        return BvhElement::Leaf {
            primitives: items.to_vec(),
            packed_primitives: Box::new(pt),
            bounding_box: BoundingBox::default(),
        };
    }

    // Calculate the center for all the items
    let center: Vector = items
        .iter()
        .fold(Point(0.0, 0.0, 0.0), |acc, prm| {
            &prm.bounding_box().centroid + &acc
        })
        .into();
    let center = center / (items.len() as Float);

    // Return the section a particular point is in
    // The section is one of the eight octree regions
    let sector = |c: &Point| if c.0 >= center.0 { 1 } else { 0 } +
        if c.1 >= center.1 { 2 } else { 0 } +
        if c.2 >= center.2 { 4 } else { 0 };

    // Collects all the points for a given sector
    let in_sector = |s| {
        items
            .iter()
            .filter_map(|x| {
                if sector(&x.bounding_box().centroid) == s {
                    Some(x.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<Arc<Triangle>>>()
    };

    // All the sectors with their corresponding points
    let sectors = [
        in_sector(0),
        in_sector(1),
        in_sector(2),
        in_sector(3),
        in_sector(4),
        in_sector(5),
        in_sector(6),
        in_sector(7),
    ];

    // Gets the number of points on each sector
    let lens = sectors.iter().map(|s| s.len() as i64).collect::<Vec<i64>>();

    // Calculates the difference between opposite sectors on a given axis
    let xdiff =
        ((lens[0] + lens[2] + lens[4] + lens[6]) - (lens[1] + lens[3] + lens[5] + lens[7])).abs();
    let ydiff =
        ((lens[0] + lens[1] + lens[4] + lens[5]) - (lens[2] + lens[3] + lens[6] + lens[7])).abs();
    let zdiff =
        ((lens[0] + lens[1] + lens[2] + lens[3]) - (lens[4] + lens[5] + lens[6] + lens[7])).abs();

    let box_for_sectors = |sectors: [usize; 4]| {
        octree_grouping(
            &items
                .iter()
                .filter_map(|x| {
                    if sectors.contains(&sector(&x.bounding_box().centroid)) {
                        Some(x.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<Arc<Triangle>>>(),
        )
    };

    // Determinies which axis contains the smallest difference of points
    // This indicates what would be the best splitting position
    // Returns two boxes for this BVH node
    let (left, right) = if xdiff <= ydiff && xdiff <= zdiff {
        (box_for_sectors([0, 2, 4, 6]), box_for_sectors([1, 3, 5, 7]))
    } else if ydiff <= xdiff && ydiff <= zdiff {
        (box_for_sectors([0, 1, 4, 5]), box_for_sectors([2, 3, 6, 7]))
    } else {
        (box_for_sectors([0, 1, 2, 3]), box_for_sectors([4, 5, 6, 7]))
    };

    // The new BVH node with no primitives yet, but a split of space
    // The bounding box has no meaning right now, this is just a grouping of indexes
    BvhElement::Node {
        bounding_box: BoundingBox::default(),
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn sah_grouping(primitives: &[Arc<Triangle>], total_nodes: &mut usize) -> BvhElement {
    if primitives.is_empty() {
        return BvhElement::Empty;
    }

    *total_nodes += 1;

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

    BvhElement::Node {
        bounding_box: primitives.iter().fold(BoundingBox::default(), |bb, prm| {
            bb.combine(&prm.bounding_box())
        }),
        left: Box::new(sah_grouping(&left_group, total_nodes)),
        right: Box::new(sah_grouping(&right_group, total_nodes)),
    }
}

// Will simply recourse the BVH and update the building boxes accordingly
fn rebuild(prms: &[Arc<Triangle>], root: BvhElement, total_nodes: &mut usize) -> BvhElement {
    match root {
        BvhElement::Empty => BvhElement::Empty,
        BvhElement::Node { left, right, .. } => {
            // let t = Arc::get_mut(&mut total_nodes).unwrap();
            *total_nodes += 1;
            let left = rebuild(prms, *left, total_nodes);
            let right = rebuild(prms, *right, total_nodes);
            let mut bounding_box = BoundingBox::default();
            match &left {
                BvhElement::Empty => (),
                BvhElement::Node {
                    bounding_box: bb, ..
                } => bounding_box = bounding_box.combine(bb),
                BvhElement::Leaf {
                    bounding_box: bb, ..
                } => bounding_box = bounding_box.combine(bb),
            }

            match &right {
                BvhElement::Empty => (),
                BvhElement::Node {
                    bounding_box: bb, ..
                } => bounding_box = bounding_box.combine(bb),
                BvhElement::Leaf {
                    bounding_box: bb, ..
                } => bounding_box = bounding_box.combine(bb),
            }

            BvhElement::Node {
                left: Box::new(left),
                right: Box::new(right),
                bounding_box,
            }
        }
        BvhElement::Leaf {
            primitives,
            packed_primitives,
            ..
        } => {
            let bounding_box = primitives.iter().fold(BoundingBox::default(), |acc, p| {
                acc.combine(&p.bounding_box())
            });

            BvhElement::Leaf {
                primitives,
                packed_primitives,
                bounding_box,
            }
        }
    }
}

// preorder traversal of the binary tree
fn flatten_bvh(element: &BvhElement, array: &mut Vec<BvhElementWithSkip>) {
    // This is the current element idx so we can come back later
    let current_idx = array.len();
    // We push right-index as 0 initially
    array.push(BvhElementWithSkip(None, None, 0));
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

impl BoundingVolumeHierarchy {
    pub fn new(build_method: BvhBuildMethod, primitives: Vec<Triangle>) -> BoundingVolumeHierarchy {
        let len = primitives.len();
        if len == 0 {
            return BoundingVolumeHierarchy {
                // primitives,
                root: BvhElement::Empty,
                array: vec![],
            };
        }

        let mut total_nodes: usize = 0;
        let total_primitives = primitives.len();

        let bvh = {
            let prms: Vec<Arc<Triangle>> = primitives.into_iter().map(Arc::new).collect();

            match build_method {
                BvhBuildMethod::Octree => {
                    let root = octree_grouping(&prms);
                    rebuild(&prms, root, &mut total_nodes)
                }
                BvhBuildMethod::Sah => sah_grouping(&prms, &mut total_nodes),
            }
        };
        let mut bvh_array: Vec<BvhElementWithSkip> = vec![];
        flatten_bvh(&bvh, &mut bvh_array);
        eprintln!["bvh_array size: {}", bvh_array.len()];
        eprintln!(
            "size of BvhElementWithSkip = {}",
            size_of::<BvhElementWithSkip>()
        );
        eprintln!(
            "total_triangles: {}\ntotal_nodes: {}",
            total_primitives, total_nodes
        );
        BoundingVolumeHierarchy {
            root: bvh,
            array: bvh_array,
        }
    }
}
