use std::sync::Arc;

use ilios_types::geometry::Triangle;
use ilios_types::ray::Ray;

use crate::accelerators::bvh::types::BvhData;
use crate::geometry::PackedTriangles;
use crate::trace::Trace;
mod octree;
mod sah;
mod sah_wide4;
mod types;

#[derive(Clone, Copy, Debug)]
pub enum BvhBuildMethod {
    Octree,
    Sah,
    SahWide4,
}

#[derive(Clone, Debug)]
pub struct BoundingVolumeHierarchy(pub BvhData);

impl Trace for BoundingVolumeHierarchy {
    fn trace(&self, ray: &Ray) -> Option<Vec<&PackedTriangles>> {
        let mut idx_vec: Vec<&PackedTriangles> = Vec::with_capacity(256);

        let BoundingVolumeHierarchy(bvh_data) = self;

        match bvh_data {
            BvhData::Empty => {}
            BvhData::Tree(bvh_element) => octree::trace(bvh_element, ray, &mut idx_vec),
            BvhData::Nodes(bvh_node_with_skips) => {
                sah::trace(bvh_node_with_skips, ray, &mut idx_vec)
            }

            BvhData::PackedNodes(items) => sah_wide4::trace(items, ray, &mut idx_vec),
        };

        if idx_vec.is_empty() {
            None
        } else {
            Some(idx_vec)
        }
    }
}

impl BoundingVolumeHierarchy {
    pub fn new(build_method: BvhBuildMethod, primitives: Vec<Triangle>) -> BoundingVolumeHierarchy {
        let total_primitives = primitives.len();
        if total_primitives == 0 {
            return BoundingVolumeHierarchy(BvhData::Empty);
        }

        let mut total_nodes: usize = 0;

        let bvh_data = {
            let prms: Vec<Arc<Triangle>> = primitives.into_iter().map(Arc::new).collect();

            match build_method {
                BvhBuildMethod::Octree => BvhData::Tree(octree::build(&prms, &mut total_nodes)),
                BvhBuildMethod::Sah => BvhData::Nodes(sah::build(&prms, &mut total_nodes)),
                BvhBuildMethod::SahWide4 => {
                    BvhData::PackedNodes(sah_wide4::build(&prms, &mut total_nodes))
                }
            }
        };

        eprintln!(
            "total_triangles: {}\ntotal_nodes: {}",
            total_primitives, total_nodes
        );

        BoundingVolumeHierarchy(bvh_data)
    }
}
