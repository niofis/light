use serde::{Deserialize, Serialize};

use crate::{float::Float, geometry::Point};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LightSource {
    Point(Point, Float),
}
