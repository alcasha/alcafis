use crate::fast_math::FastMath;
use crate::field::{AngleSize, AngleType, MinutiaKeyType};
use crate::fingerprint::FingerprintTrait;
use crate::minutia::{MinutiaPointPair, MinutiaPointPairRenderable};
use crate::param;
use crate::triplet::TripletPair;
use std::collections::HashSet;

pub struct Match {
    triplet_pairs: Vec<TripletPair>,
    probe_dupes: HashSet<MinutiaKeyType>,
    candidate_dupes: HashSet<MinutiaKeyType>,
    pairs: Vec<MinutiaPointPair>,
}

pub type MatchSimilarity = Match;

impl Default for Match {
    fn default() -> Self {
        Self::new()
    }
}

impl Match {
    pub fn new() -> Self {
        Self {
            triplet_pairs: Vec::with_capacity(100),
            probe_dupes: HashSet::new(),
            candidate_dupes: HashSet::new(),
            pairs: Vec::with_capacity(100),
        }
    }

    fn collect_pairs<F: FingerprintTrait>(&mut self, probe: &F, candidate: &F) -> bool {
        let probe_t = probe.triplets();
        let candidate_t = candidate.triplets();
        self.triplet_pairs.clear();

        // Local matching 5.1.1-2
        for (p_idx, p) in probe_t.iter().enumerate() {
            let min_dist = p
                .max_distance()
                .saturating_sub(param::MAXIMUM_LOCAL_DISTANCE);
            let max_dist = p
                .max_distance()
                .saturating_add(param::MAXIMUM_LOCAL_DISTANCE);

            let start = candidate_t.partition_point(|c| c.max_distance() < min_dist);
            if start >= candidate_t.len() {
                continue;
            }
            let end =
                candidate_t[start..].partition_point(|c| c.max_distance() <= max_dist) + start;

            for (c_idx, cand) in candidate_t.iter().enumerate().take(end).skip(start) {
                if !cand.skip_pair(p) {
                    cand.emplace_pair(&mut self.triplet_pairs, p, p_idx, c_idx);
                }
            }
        }

        if self.triplet_pairs.len() < param::MINIMUM_MINUTIAE {
            return false;
        }

        // Local matching 5.1.3-5
        self.triplet_pairs.sort();
        self.probe_dupes.clear();
        self.candidate_dupes.clear();
        self.pairs.clear();

        for tp in &self.triplet_pairs {
            let pm = probe_t[tp.probe_idx].minutiae();
            let cm = candidate_t[tp.candidate_idx].minutiae();
            let sim_pct = ((tp.similarity as f32) / 10.0).round() as i32;
            for i in 0..3 {
                let dp = self.probe_dupes.insert(pm[i].key());
                let dc = self.candidate_dupes.insert(cm[i].key());
                if !dp && !dc {
                    continue;
                }
                self.pairs.push(MinutiaPointPair {
                    probe: pm[i],
                    candidate: cm[i],
                    similarity: sim_pct,
                });
            }
        }
        true
    }

    pub fn compute_similarity<F: FingerprintTrait>(&mut self, probe: &F, candidate: &F) -> u8 {
        if !self.collect_pairs(probe, candidate) {
            return 0;
        }

        let mut max_matched = 0usize;
        let max_global_sq =
            (param::MAXIMUM_GLOBAL_DISTANCE as f32) * (param::MAXIMUM_GLOBAL_DISTANCE as f32);

        for (idx1, p1) in self.pairs.iter().enumerate() {
            let theta = (p1.candidate.angle() - p1.probe.angle()) as AngleType;
            let cos_theta = FastMath::cos(theta);
            let sin_theta = FastMath::sin(theta);

            let mut matched = 1usize;
            let mut min_rem = self.pairs.len() - 1;

            for (idx2, p2) in self.pairs.iter().enumerate() {
                if idx1 == idx2 {
                    continue;
                }

                // 5.2.2
                let dx = (p2.probe.x() - p1.probe.x()) as f32;
                let dy = (p2.probe.y() - p1.probe.y()) as f32;
                let x = (p1.candidate.x() as f32) + cos_theta * dx - sin_theta * dy;
                let y = (p1.candidate.y() as f32) + sin_theta * dx + cos_theta * dy;
                let a = x - (p2.candidate.x() as f32);
                let b = y - (p2.candidate.y() as f32);
                let c = a * a + b * b;
                if c > max_global_sq {
                    continue;
                }

                let wrapped_angle = ((p2.probe.angle() + theta) as AngleSize) as AngleType;
                if FastMath::minimum_angle(wrapped_angle, p2.candidate.angle())
                    > param::maximum_direction_difference()
                {
                    continue;
                }

                let p_rot = FastMath::rotate_angle(p1.probe.angle(), p2.probe.angle());
                let c_rot = FastMath::rotate_angle(p1.candidate.angle(), p2.candidate.angle());
                if FastMath::minimum_angle(p_rot, c_rot) > param::maximum_angle_difference() {
                    continue;
                }

                matched += 1;
                min_rem = min_rem.saturating_sub(1);
                if matched + min_rem < param::MINIMUM_MINUTIAE {
                    break;
                }
            }

            max_matched = max_matched.max(matched);
        }

        if max_matched > param::MINIMUM_MINUTIAE {
            let num = max_matched * max_matched * 100;
            let den = probe.minutiae_count() * candidate.minutiae_count();
            if let Some(val) = num.checked_div(den) {
                return val.min(255) as u8;
            }
        }
        0
    }

    pub fn compute_renderable<F: FingerprintTrait>(
        &mut self,
        probe: &F,
        candidate: &F,
    ) -> HashSet<MinutiaPointPairRenderable> {
        let mut result = HashSet::new();
        if !self.collect_pairs(probe, candidate) {
            return result;
        }

        let max_global_sq =
            (param::MAXIMUM_GLOBAL_DISTANCE as f32) * (param::MAXIMUM_GLOBAL_DISTANCE as f32);

        for (idx1, p1) in self.pairs.iter().enumerate() {
            let theta = (p1.candidate.angle() - p1.probe.angle()) as AngleType;
            let cos_theta = FastMath::cos(theta);
            let sin_theta = FastMath::sin(theta);

            let mut matched = 1usize;
            let mut min_rem = self.pairs.len() - 1;

            for (idx2, p2) in self.pairs.iter().enumerate() {
                if idx1 == idx2 {
                    continue;
                }

                let dx = (p2.probe.x() - p1.probe.x()) as f32;
                let dy = (p2.probe.y() - p1.probe.y()) as f32;
                let x = (p1.candidate.x() as f32) + cos_theta * dx - sin_theta * dy;
                let y = (p1.candidate.y() as f32) + sin_theta * dx + cos_theta * dy;
                let a = x - (p2.candidate.x() as f32);
                let b = y - (p2.candidate.y() as f32);
                if a * a + b * b > max_global_sq {
                    continue;
                }

                let wrapped_angle = ((p2.probe.angle() + theta) as AngleSize) as AngleType;
                if FastMath::minimum_angle(wrapped_angle, p2.candidate.angle())
                    > param::maximum_direction_difference()
                {
                    continue;
                }

                let p_rot = FastMath::rotate_angle(p1.probe.angle(), p2.probe.angle());
                let c_rot = FastMath::rotate_angle(p1.candidate.angle(), p2.candidate.angle());
                if FastMath::minimum_angle(p_rot, c_rot) > param::maximum_angle_difference() {
                    continue;
                }

                matched += 1;
                min_rem = min_rem.saturating_sub(1);
                if matched + min_rem < param::MINIMUM_MINUTIAE {
                    break;
                }

                result.insert(MinutiaPointPairRenderable {
                    probe: p2.probe,
                    candidate: p2.candidate,
                    similarity: p2.similarity,
                });
            }
        }
        result
    }
}
