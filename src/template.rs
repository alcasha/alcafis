use crate::field::Dimensions;
use crate::fingerprint::FingerprintTrait;
use crate::minutia::{Minutia, MinutiaPoint};
use crate::triplet::TripletScalar;
use delaunator::{triangulate, Point};

pub const MAXIMUM_FINGERPRINTS: usize = 8;
pub const MINIMUM_MINUTIAE: usize = 2;
pub const MAXIMUM_MINUTIAE: usize = 128;

pub trait Template<I, F: FingerprintTrait> {
    fn id(&self) -> &I;
    fn fingerprints(&self) -> &[F];
    fn fingerprints_mut(&mut self) -> &mut Vec<F>;

    fn clear(&mut self) {
        self.fingerprints_mut().clear();
    }

    fn load_minutiae(&mut self, dimensions: Dimensions, fps: Vec<Vec<Minutia>>) -> bool {
        for minutiae in fps {
            if minutiae.len() < MINIMUM_MINUTIAE {
                eprintln!("load_minutiae: minutiae count < MINIMUM_MINUTIAE");
                return false;
            }
            if minutiae.len() > MAXIMUM_MINUTIAE {
                eprintln!("load_minutiae: minutiae count > MAXIMUM_MINUTIAE");
                return false;
            }

            let points: Vec<Point> = minutiae
                .iter()
                .map(|m| Point {
                    x: m.x as f64,
                    y: m.y as f64,
                })
                .collect();

            let result = triangulate(&points);
            let num_triangles = result.triangles.len() / 3;

            let mut fp = F::create(dimensions, minutiae.clone(), num_triangles);
            let t = fp.triplets_mut();

            if !result.triangles.is_empty() {
                let mut i = result.triangles.len() - 3;
                loop {
                    let a = result.triangles[i];
                    if a != 0 {
                        let b = result.triangles[i + 1];
                        let c = result.triangles[i + 2];
                        t.push(TripletScalar::new([
                            MinutiaPoint::new(dimensions, &minutiae[a]),
                            MinutiaPoint::new(dimensions, &minutiae[b]),
                            MinutiaPoint::new(dimensions, &minutiae[c]),
                        ]));
                    }
                    if i == 0 {
                        break;
                    }
                    i -= 3;
                }
            }

            t.shrink_to_fit();
            t.sort();
            self.fingerprints_mut().push(fp);
        }
        true
    }
}
