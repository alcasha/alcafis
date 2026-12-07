use crate::field::{AngleSize, AngleType, MinutiaCoordSize, MinutiaCoordType, MinutiaDistanceType};
use once_cell::sync::Lazy;

pub struct FastMath;

impl FastMath {
    pub const PI: f32 = std::f32::consts::PI;
    pub const TWO_PI: f32 = Self::PI * 2.0;
    pub const RADIANS8: f32 = 255.0 / Self::TWO_PI;
    pub const TWO_PI8: AngleType = 255;

    #[inline]
    pub fn diff<T: PartialOrd + std::ops::Sub<Output = T>>(a: T, b: T) -> T {
        if b > a {
            b - a
        } else {
            a - b
        }
    }

    pub fn isqrt(x: usize) -> MinutiaDistanceType {
        static TABLE: Lazy<Vec<MinutiaDistanceType>> = Lazy::new(|| {
            const MAX: usize = (MinutiaCoordSize::MAX as usize + 1)
                * (MinutiaCoordSize::MAX as usize + 1)
                * 2;
            (0..MAX)
                .map(|i| (i as f64).sqrt().round() as MinutiaDistanceType)
                .collect()
        });
        TABLE[x]
    }

    pub fn atan2(x: MinutiaCoordType, y: MinutiaCoordType) -> AngleType {
        const MIN: i32 = -(MinutiaCoordSize::MAX as i32);
        const MAX: i32 = MinutiaCoordSize::MAX as i32;
        const SPAN: usize = (MAX - MIN) as usize;

        static TABLE: Lazy<Vec<AngleType>> = Lazy::new(|| {
            let mut v = vec![0 as AngleType; SPAN * SPAN];
            for xi in MIN..MAX {
                for yi in MIN..MAX {
                    let t = (xi as f32).atan2(yi as f32);
                    let idx = ((xi - MIN) as usize) * SPAN + ((yi - MIN) as usize);
                    v[idx] = (t * FastMath::RADIANS8).round() as AngleType;
                }
            }
            v
        });

        debug_assert!((x as i32) > MIN && (x as i32) < MAX);
        debug_assert!((y as i32) > MIN && (y as i32) < MAX);
        let idx = ((x as i32 - MIN) as usize) * SPAN + ((y as i32 - MIN) as usize);
        TABLE[idx]
    }

    pub fn cos(theta: AngleType) -> f32 {
        const MIN: i32 = -(AngleSize::MAX as i32);
        const MAX: i32 = AngleSize::MAX as i32;

        static TABLE: Lazy<Vec<f32>> = Lazy::new(|| {
            (MIN..=MAX)
                .map(|i| ((i as f32) / FastMath::RADIANS8).cos())
                .collect()
        });

        debug_assert!((theta as i32) >= MIN && (theta as i32) <= MAX);
        TABLE[(theta as i32 - MIN) as usize]
    }

    pub fn sin(theta: AngleType) -> f32 {
        const MIN: i32 = -(AngleSize::MAX as i32);
        const MAX: i32 = AngleSize::MAX as i32;

        static TABLE: Lazy<Vec<f32>> = Lazy::new(|| {
            (MIN..=MAX)
                .map(|i| ((i as f32) / FastMath::RADIANS8).sin())
                .collect()
        });

        debug_assert!((theta as i32) >= MIN && (theta as i32) <= MAX);
        TABLE[(theta as i32 - MIN) as usize]
    }

    pub fn degrees_to_radians(theta: u16) -> AngleSize {
        const FACTOR: f32 = FastMath::PI / 180.0 * FastMath::RADIANS8;
        ((theta as f32) * FACTOR).round() as AngleSize
    }

    #[inline]
    pub fn minimum_angle(a: AngleType, b: AngleType) -> AngleType {
        let d = Self::diff(a, b);
        d.min(Self::TWO_PI8 - d)
    }

    #[inline]
    pub fn rotate_angle(a: AngleType, b: AngleType) -> AngleType {
        if b > a {
            b - a
        } else {
            b - a + Self::TWO_PI8
        }
    }
}
