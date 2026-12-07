use crate::fast_math::FastMath;
use crate::field::{
    AngleSize, AngleType, Dimensions, MinutiaCoordSize, MinutiaCoordType, MinutiaKeyType,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MinutiaType {
    Invalid = 0,
    RidgeEnding = 1,
    RidgeBifurcation = 2,
}

impl From<u8> for MinutiaType {
    fn from(v: u8) -> Self {
        match v {
            1 => MinutiaType::RidgeEnding,
            2 => MinutiaType::RidgeBifurcation,
            _ => MinutiaType::Invalid,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Minutia {
    pub minutia_type: MinutiaType,
    pub x: u16,
    pub y: u16,
    pub angle: u16, // degrees
}

impl Minutia {
    pub fn new(minutia_type: MinutiaType, x: u16, y: u16, angle: u16) -> Self {
        Self {
            minutia_type,
            x,
            y,
            angle,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct MinutiaPoint {
    x: MinutiaCoordSize,
    y: MinutiaCoordSize,
    angle: AngleSize,
}

impl MinutiaPoint {
    pub fn new(dimensions: Dimensions, minutia: &Minutia) -> Self {
        let sx = ((minutia.x as f32) * (256.0 / dimensions.0 as f32)).round() as MinutiaCoordSize;
        let sy = ((minutia.y as f32) * (256.0 / dimensions.1 as f32)).round() as MinutiaCoordSize;
        let angle = FastMath::degrees_to_radians(minutia.angle);
        Self {
            x: sx,
            y: sy,
            angle,
        }
    }

    #[inline]
    pub fn x(&self) -> MinutiaCoordType {
        self.x as MinutiaCoordType
    }

    #[inline]
    pub fn y(&self) -> MinutiaCoordType {
        self.y as MinutiaCoordType
    }

    #[inline]
    pub fn angle(&self) -> AngleType {
        self.angle as AngleType
    }

    #[inline]
    pub fn key(&self) -> MinutiaKeyType {
        ((self.x as MinutiaKeyType) << 8) | (self.y as MinutiaKeyType)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MinutiaPointPair {
    pub probe: MinutiaPoint,
    pub candidate: MinutiaPoint,
    pub similarity: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MinutiaPointPairRenderable {
    pub probe: MinutiaPoint,
    pub candidate: MinutiaPoint,
    pub similarity: i32,
}
