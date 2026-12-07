use crate::field::Dimensions;
use crate::minutia::Minutia;
use crate::triplet::TripletScalar;

pub type TripletType = TripletScalar;

pub trait FingerprintTrait {
    fn create(dimensions: Dimensions, minutiae: Vec<Minutia>, triplets_cap: usize) -> Self;
    fn minutiae_count(&self) -> usize;
    fn triplets(&self) -> &[TripletType];
    fn triplets_mut(&mut self) -> &mut Vec<TripletType>;
}

#[derive(Debug, Clone)]
pub struct Fingerprint {
    minutiae_count: usize,
    triplets: Vec<TripletType>,
}

impl FingerprintTrait for Fingerprint {
    fn create(_dimensions: Dimensions, minutiae: Vec<Minutia>, triplets_cap: usize) -> Self {
        Self {
            minutiae_count: minutiae.len(),
            triplets: Vec::with_capacity(triplets_cap),
        }
    }

    fn minutiae_count(&self) -> usize {
        self.minutiae_count
    }

    fn triplets(&self) -> &[TripletType] {
        &self.triplets
    }

    fn triplets_mut(&mut self) -> &mut Vec<TripletType> {
        &mut self.triplets
    }
}

#[derive(Debug, Clone)]
pub struct FingerprintRenderable {
    inner: Fingerprint,
    dimensions: Dimensions,
    minutiae: Vec<Minutia>,
}

impl FingerprintRenderable {
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    pub fn minutiae(&self) -> &[Minutia] {
        &self.minutiae
    }
}

impl FingerprintTrait for FingerprintRenderable {
    fn create(dimensions: Dimensions, minutiae: Vec<Minutia>, triplets_cap: usize) -> Self {
        let count = minutiae.len();
        Self {
            inner: Fingerprint {
                minutiae_count: count,
                triplets: Vec::with_capacity(triplets_cap),
            },
            dimensions,
            minutiae,
        }
    }

    fn minutiae_count(&self) -> usize {
        self.inner.minutiae_count()
    }

    fn triplets(&self) -> &[TripletType] {
        self.inner.triplets()
    }

    fn triplets_mut(&mut self) -> &mut Vec<TripletType> {
        self.inner.triplets_mut()
    }
}
