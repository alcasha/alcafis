use crate::fast_math::FastMath;
use crate::field::{AngleType, MinutiaDistanceType};

pub const MAXIMUM_LOCAL_DISTANCE: MinutiaDistanceType = 12;
pub const MAXIMUM_GLOBAL_DISTANCE: MinutiaDistanceType = 12;
pub const MINIMUM_MINUTIAE: usize = 4;
pub const MAXIMUM_ROTATIONS: usize = 3;
pub const MAXIMUM_CONCURRENCY: usize = 256;
pub const ENABLE_SIMD: bool = false;

const MAXIMUM_ANGLE_DIFFERENCE_RAD: f32 = FastMath::PI / 6.0;
const MAXIMUM_DIRECTION_DIFFERENCE_RAD: f32 = FastMath::PI / 4.0;

pub const fn maximum_angle_difference() -> AngleType {
    const_round(MAXIMUM_ANGLE_DIFFERENCE_RAD * FastMath::RADIANS8)
}

pub const fn maximum_direction_difference() -> AngleType {
    const_round(MAXIMUM_DIRECTION_DIFFERENCE_RAD * FastMath::RADIANS8)
}

const fn const_round(x: f32) -> AngleType {
    (if x >= 0.0 { x + 0.5 } else { x - 0.5 }) as AngleType
}
