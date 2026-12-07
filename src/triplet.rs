use crate::fast_math::FastMath;
use crate::field::{MinutiaCoordType, MinutiaDistanceType};
use crate::minutia::MinutiaPoint;
use crate::param;
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy)]
pub struct TripletPair {
    pub similarity: i32,
    pub probe_idx: usize,
    pub candidate_idx: usize,
}

impl TripletPair {
    pub const SIMILARITY_MULTIPLIER: i32 = 1024;
}

impl PartialEq for TripletPair {
    fn eq(&self, other: &Self) -> bool {
        self.similarity == other.similarity
    }
}
impl Eq for TripletPair {}

impl PartialOrd for TripletPair {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Descending sort by similarity (matches C++ `m_similarity > other.m_similarity`)
impl Ord for TripletPair {
    fn cmp(&self, other: &Self) -> Ordering {
        other.similarity.cmp(&self.similarity)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TripletScalar {
    minutiae: [MinutiaPoint; 3],
    distances: u32, // (min << 16 | mid << 8 | max)
}

impl TripletScalar {
    pub fn new(minutiae: [MinutiaPoint; 3]) -> Self {
        let minutiae = Self::shift_clockwise(minutiae);

        let distance = |mpa: &MinutiaPoint, mpb: &MinutiaPoint| -> MinutiaDistanceType {
            let a = (mpa.x() - mpb.x()) as i32;
            let b = (mpa.y() - mpb.y()) as i32;
            FastMath::isqrt((a * a + b * b) as usize)
        };

        let mut d = [
            distance(&minutiae[0], &minutiae[1]),
            distance(&minutiae[1], &minutiae[2]),
            distance(&minutiae[2], &minutiae[0]),
        ];
        // Sort descending: d[0] = max, d[1] = mid, d[2] = min
        d.sort_by(|a, b| b.cmp(a));

        let distances = ((d[2] as u8 as u32) << 16)
            | ((d[1] as u8 as u32) << 8)
            | (d[0] as u8 as u32);

        Self {
            minutiae,
            distances,
        }
    }

    fn shift_clockwise(mut minutiae: [MinutiaPoint; 3]) -> [MinutiaPoint; 3] {
        let cx = (((minutiae[0].x() + minutiae[1].x()) / 2 + minutiae[2].x()) / 2) as MinutiaCoordType;
        let cy = (((minutiae[0].y() + minutiae[1].y()) / 2 + minutiae[2].y()) / 2) as MinutiaCoordType;

        let mut a0 = FastMath::atan2(minutiae[0].y() - cy, minutiae[0].x() - cx);
        let mut a1 = FastMath::atan2(minutiae[1].y() - cy, minutiae[1].x() - cx);
        let mut a2 = FastMath::atan2(minutiae[2].y() - cy, minutiae[2].x() - cx);

        if a0 > a2 {
            std::mem::swap(&mut a0, &mut a2);
            minutiae.swap(0, 2);
        }
        if a0 > a1 {
            std::mem::swap(&mut a0, &mut a1);
            minutiae.swap(0, 1);
        }
        if a1 > a2 {
            std::mem::swap(&mut a1, &mut a2);
            minutiae.swap(1, 2);
        }
        minutiae
    }

    #[inline]
    pub fn minutiae(&self) -> &[MinutiaPoint; 3] {
        &self.minutiae
    }

    #[inline]
    pub fn max_distance(&self) -> MinutiaDistanceType {
        (self.distances & 0xFF) as u8 as MinutiaDistanceType
    }

    #[inline]
    pub fn mid_distance(&self) -> MinutiaDistanceType {
        ((self.distances >> 8) & 0xFF) as u8 as MinutiaDistanceType
    }

    #[inline]
    pub fn min_distance(&self) -> MinutiaDistanceType {
        ((self.distances >> 16) & 0xFF) as u8 as MinutiaDistanceType
    }

    /// SWAR SkipMethod 2 from TripletScalar.cpp
    #[inline]
    pub fn skip_pair(&self, probe: &TripletScalar) -> bool {
        const SIGN_MASK: u32 = 0x80808080;
        let mut d = ((self.distances | SIGN_MASK).wrapping_sub(probe.distances))
            ^ ((self.distances ^ SIGN_MASK) & SIGN_MASK);

        let limit = param::MAXIMUM_LOCAL_DISTANCE;
        let b0 = (d & 0xFF) as u8 as i8;
        if b0 >= limit || b0 <= -limit {
            return true;
        }
        d >>= 8;
        let b1 = (d & 0xFF) as u8 as i8;
        if b1 >= limit || b1 <= -limit {
            return true;
        }
        d >>= 8;
        let b2 = (d & 0xFF) as u8 as i8;
        if b2 >= limit || b2 <= -limit {
            return true;
        }
        false
    }

    pub fn emplace_pair(
        &self,
        pairs: &mut Vec<TripletPair>,
        probe: &TripletScalar,
        probe_idx: usize,
        cand_idx: usize,
    ) {
        const SHIFTING: [[usize; 3]; 3] = [[0, 1, 2], [1, 2, 0], [2, 0, 1]];
        const BEST_S: i32 = TripletPair::SIMILARITY_MULTIPLIER
            * TripletPair::SIMILARITY_MULTIPLIER
            * TripletPair::SIMILARITY_MULTIPLIER;

        let mut best_s = BEST_S;

        for shift in SHIFTING.iter().take(param::MAXIMUM_ROTATIONS) {
            // Equation 7
            let mut directions_ok = true;
            for i in 0..3 {
                if FastMath::minimum_angle(
                    self.minutiae[i].angle(),
                    probe.minutiae[shift[i]].angle(),
                ) >= param::maximum_direction_difference()
                {
                    directions_ok = false;
                    break;
                }
            }
            if !directions_ok {
                continue;
            }

            // Equation 8
            let mut max_len_diff = 0i32;
            let mut cd = self.distances;
            let pd = probe.distances;
            let mut lengths_exceeded = false;

            for i in 0..3 {
                let c_byte = (cd & 0xFF) as u8 as MinutiaDistanceType;
                let p_byte = ((pd >> (shift[i] * 8)) & 0xFF) as u8 as MinutiaDistanceType;
                let d = FastMath::diff(c_byte, p_byte);
                if d >= param::MAXIMUM_LOCAL_DISTANCE {
                    lengths_exceeded = true;
                    break;
                }
                cd >>= 8;
                max_len_diff = max_len_diff.max(d as i32);
            }
            if lengths_exceeded {
                continue;
            }
            let lengths = (max_len_diff * TripletPair::SIMILARITY_MULTIPLIER)
                / (param::MAXIMUM_LOCAL_DISTANCE as i32);

            // Equation 10
            let s_rot = SHIFTING[1];
            let mut max_beta = 0i16;
            let mut beta_exceeded = false;
            for i in 0..3 {
                let j = s_rot[i];
                let c = FastMath::rotate_angle(self.minutiae[i].angle(), self.minutiae[j].angle());
                let p = FastMath::rotate_angle(
                    probe.minutiae[shift[i]].angle(),
                    probe.minutiae[shift[j]].angle(),
                );
                let d = FastMath::minimum_angle(c, p);
                if d >= param::maximum_angle_difference() {
                    beta_exceeded = true;
                    break;
                }
                max_beta = max_beta.max(d);
            }
            if beta_exceeded {
                continue;
            }
            let angles_beta = ((max_beta as i32) * TripletPair::SIMILARITY_MULTIPLIER)
                / (param::maximum_angle_difference() as i32);

            // Equation 9
            let mut max_alpha = 0i16;
            let mut alpha_exceeded = false;
            'outer: for i in 0..3 {
                for j in 0..3 {
                    if i == j {
                        continue;
                    }
                    let y = (self.minutiae[i].y() - self.minutiae[j].y()) as MinutiaCoordType;
                    let x = (self.minutiae[i].x() - self.minutiae[j].x()) as MinutiaCoordType;
                    let d = FastMath::rotate_angle(
                        self.minutiae[i].angle(),
                        FastMath::atan2(y, x),
                    );

                    let oy = (probe.minutiae[shift[i]].y() - probe.minutiae[shift[j]].y())
                        as MinutiaCoordType;
                    let ox = (probe.minutiae[shift[i]].x() - probe.minutiae[shift[j]].x())
                        as MinutiaCoordType;
                    let od = FastMath::rotate_angle(
                        probe.minutiae[shift[i]].angle(),
                        FastMath::atan2(oy, ox),
                    );

                    let ad = FastMath::minimum_angle(d, od);
                    if ad >= param::maximum_angle_difference() {
                        alpha_exceeded = true;
                        break 'outer;
                    }
                    max_alpha = max_alpha.max(ad);
                }
            }
            if alpha_exceeded {
                continue;
            }
            let angles_alpha = ((max_alpha as i32) * TripletPair::SIMILARITY_MULTIPLIER)
                / (param::maximum_angle_difference() as i32);

            let s = lengths * angles_beta * angles_alpha;
            if s < best_s {
                best_s = s;
                if best_s == 0 {
                    pairs.push(TripletPair {
                        similarity: TripletPair::SIMILARITY_MULTIPLIER,
                        probe_idx,
                        candidate_idx: cand_idx,
                    });
                    return;
                }
            }
        }

        if best_s != BEST_S {
            let sim = TripletPair::SIMILARITY_MULTIPLIER
                - (best_s
                    / (TripletPair::SIMILARITY_MULTIPLIER * TripletPair::SIMILARITY_MULTIPLIER));
            pairs.push(TripletPair {
                similarity: sim,
                probe_idx,
                candidate_idx: cand_idx,
            });
        }
    }
}

impl PartialEq for TripletScalar {
    fn eq(&self, other: &Self) -> bool {
        self.distances == other.distances
    }
}
impl Eq for TripletScalar {}

impl PartialOrd for TripletScalar {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TripletScalar {
    fn cmp(&self, other: &Self) -> Ordering {
        self.max_distance()
            .cmp(&other.max_distance())
            .then_with(|| self.mid_distance().cmp(&other.mid_distance()))
            .then_with(|| self.min_distance().cmp(&other.min_distance()))
    }
}
