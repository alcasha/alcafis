use crate::fingerprint::FingerprintTrait;
use crate::matcher::MatchSimilarity;
use crate::param;
use crate::template::Template;
use rayon::prelude::*;
use std::marker::PhantomData;

pub struct MatchMany<T> {
    pool: rayon::ThreadPool,
    _marker: PhantomData<T>,
}

impl<T> Default for MatchMany<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> MatchMany<T> {
    pub fn new() -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .min(param::MAXIMUM_CONCURRENCY);

        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap_or_else(|_| {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(1)
                    .build()
                    .unwrap()
            });

        Self {
            pool,
            _marker: PhantomData,
        }
    }

    pub fn concurrency(&self) -> usize {
        self.pool.current_num_threads()
    }
}

impl<T: Sync> MatchMany<T> {
    pub fn one_many<'a, I, F>(&self, probe: &T, candidates: &'a [T]) -> (u8, Option<&'a T>)
    where
        F: FingerprintTrait + Sync,
        T: Template<I, F>,
    {
        if candidates.is_empty() || probe.fingerprints().is_empty() {
            return (0, None);
        }

        let probe_fp = &probe.fingerprints()[0];

        self.pool.install(|| {
            candidates
                .par_iter()
                .filter(|c| !c.fingerprints().is_empty())
                .map_init(MatchSimilarity::new, |matcher, cand| {
                    let sim = matcher.compute_similarity(probe_fp, &cand.fingerprints()[0]);
                    (sim, Some(cand))
                })
                .reduce(
                    || (0u8, None),
                    |best, current| {
                        if current.1.is_some() && current.0 > best.0 {
                            current
                        } else {
                            best
                        }
                    },
                )
        })
    }

    pub fn many_many<I, F>(&self, scores: &mut [u8], templates: &[T])
    where
        F: FingerprintTrait + Sync,
        T: Template<I, F>,
    {
        let n = templates.len();
        if scores.len() != n * n {
            return;
        }

        self.pool.install(|| {
            scores.par_chunks_mut(n).enumerate().for_each_init(
                MatchSimilarity::new,
                |matcher, (i, row)| {
                    if templates[i].fingerprints().is_empty() {
                        return;
                    }
                    let t1 = &templates[i].fingerprints()[0];
                    for (j, t2_tmpl) in templates.iter().enumerate() {
                        if !t2_tmpl.fingerprints().is_empty() {
                            row[j] = matcher.compute_similarity(t1, &t2_tmpl.fingerprints()[0]);
                        }
                    }
                },
            );
        });
    }
}
