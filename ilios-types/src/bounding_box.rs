use crate::{
    float::Float,
    geometry::{Point, Vector},
};
use std::ops::{self};

use super::{
    float::{MAX, MIN},
    ray::Ray,
};

#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    pub min: Point,
    pub max: Point,
    pub centroid: Point,
}

impl ops::Index<usize> for BoundingBox {
    type Output = Point;

    fn index(&self, rhs: usize) -> &Self::Output {
        match rhs {
            0 => &self.min,
            _ => &self.max,
        }
    }
}

impl BoundingBox {
    pub fn new(min: Point, max: Point) -> BoundingBox {
        let centroid = Point(
            (min.0 + max.0) / 2.0,
            (min.1 + max.1) / 2.0,
            (min.2 + max.2) / 2.0,
        );
        BoundingBox { min, max, centroid }
    }
    pub fn default() -> BoundingBox {
        BoundingBox {
            min: Point(MAX, MAX, MAX),
            max: Point(MIN, MIN, MIN),
            centroid: Point::default(),
        }
    }

    #[inline]
    pub fn intersect(&self, ray: &Ray) -> bool {
        let Ray {
            origin,
            direction: _,
            direction_reciprocal,
            max_distance: _,
            refraction_index: _,
        } = ray;
        let BoundingBox { min, max, .. } = self;
        let [dxi, dyi, dzi] = *direction_reciprocal;
        let (x_near, x_far) = if dxi < 0.0 {
            (max.0, min.0)
        } else {
            (min.0, max.0)
        };
        let (y_near, y_far) = if dyi < 0.0 {
            (max.1, min.1)
        } else {
            (min.1, max.1)
        };
        let (z_near, z_far) = if dzi < 0.0 {
            (max.2, min.2)
        } else {
            (min.2, max.2)
        };

        let (t_x_near, t_y_far) = ((x_near - origin.0) * dxi, (y_far - origin.1) * dyi);
        if t_x_near > t_y_far {
            return false;
        }

        let (t_y_near, t_x_far) = ((y_near - origin.1) * dyi, (x_far - origin.0) * dxi);

        if t_y_near > t_x_far {
            return false;
        }

        let tmin = if t_y_near > t_x_near {
            t_y_near
        } else {
            t_x_near
        };
        let tmax = if t_y_far < t_x_far { t_y_far } else { t_x_far };

        let (t_z_near, t_z_far) = ((z_near - origin.2) * dzi, (z_far - origin.2) * dzi);

        !(t_z_near > tmax) & !(tmin > t_z_far)
    }

    pub fn combine(&self, rhs: &BoundingBox) -> BoundingBox {
        let min = Point(
            self.min.0.min(rhs.min.0),
            self.min.1.min(rhs.min.1),
            self.min.2.min(rhs.min.2),
        );
        let max = Point(
            self.max.0.max(rhs.max.0),
            self.max.1.max(rhs.max.1),
            self.max.2.max(rhs.max.2),
        );
        BoundingBox::new(min, max)
    }

    pub fn surface_area(&self) -> Float {
        let Vector(x, y, z) = &self.max - &self.min;
        2.0 * (x * y + x * z + y * z)
    }
}
