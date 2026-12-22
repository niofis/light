use std::sync::Arc;

use ilios_types::{
    bounding_box::BoundingBox,
    float::Float,
    geometry::{Point, Triangle, Vector},
    ray::Ray,
};

use crate::{accelerators::bvh::types::BvhElement, geometry::PackedTriangles, simd};

pub fn build(prms: &[Arc<Triangle>], total_nodes: &mut usize) -> BvhElement {
    let root = octree_grouping(&prms);
    rebuild(&prms, root, total_nodes)
}

pub fn trace<'a>(bvh: &'a BvhElement, ray: &Ray, prm_vec: &mut Vec<&'a PackedTriangles>) {
    match bvh {
        BvhElement::Empty => (),
        BvhElement::Node {
            bounding_box,
            left,
            right,
        } => {
            if bounding_box.intersect(ray) {
                trace(left, ray, prm_vec);
                trace(right, ray, prm_vec);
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
