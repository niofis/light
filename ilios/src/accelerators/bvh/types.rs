use std::sync::Arc;

use ilios_types::{bounding_box::BoundingBox, geometry::Triangle};

use crate::{
    geometry::PackedTriangles,
    simd::{self, F32x4},
};

#[derive(Clone, Debug)]
pub enum BvhElement {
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
#[repr(C, align(64))]
pub struct BvhNodeWithSkip(
    pub Option<BoundingBox>,
    pub Option<Box<PackedTriangles>>,
    pub usize,
);

#[derive(Clone, Debug)]
pub enum BvhData {
    Empty,
    Tree(BvhElement),
    Nodes(Vec<BvhNodeWithSkip>),
    PackedNodes(Vec<PackedBvhNodeWithChildrenIdxs>),
}

#[derive(Clone, Debug)]
#[repr(C, align(64))]
pub struct PackedBvhNodeWithChildrenIdxs(
    pub Option<PackedBoundingBox>,
    pub Option<Box<PackedTriangles>>,
    pub [usize; 4],
);

#[derive(Clone, Debug)]
pub enum PackedBvhElement {
    Empty,
    Node {
        packed_bb: PackedBoundingBox,
        children: [Box<PackedBvhElement>; 4],
    },
    Leaf {
        packed_primitives: Box<PackedTriangles>,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct PackedBoundingBox {
    pub min: [F32x4; 3],
    pub max: [F32x4; 3],
}

impl Default for PackedBoundingBox {
    fn default() -> PackedBoundingBox {
        PackedBoundingBox {
            min: [simd::default(), simd::default(), simd::default()],
            max: [simd::default(), simd::default(), simd::default()],
        }
    }
}
