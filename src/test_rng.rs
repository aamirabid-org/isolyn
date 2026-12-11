//! Seeded randomness for the property tests, without a dependency.
//!
//! Every property test runs once per seed from [`seeds`]: a fixed list, the
//! recorded regressions in `tests/regressions/seeds.txt`, and `ISOLYN_TEST_SEED`
//! when set (CI sets it to the run ID). A failure names its seed; record it in
//! the regressions file so every later run replays it.

const FIXED: [u64; 4] = [1, 0x5eed, 0xdead_beef, 0x1505_7e57];

pub(crate) fn seeds() -> Vec<u64> {
    let mut seeds = FIXED.to_vec();
    for line in include_str!("../tests/regressions/seeds.txt").lines() {
        let line = line.split('#').next().unwrap().trim();
        if !line.is_empty() {
            seeds.push(parse(line).unwrap_or_else(|| panic!("bad regression seed {line:?}")));
        }
    }
    if let Ok(value) = std::env::var("ISOLYN_TEST_SEED") {
        seeds.push(parse(&value).unwrap_or_else(|| panic!("bad ISOLYN_TEST_SEED {value:?}")));
    }
    seeds
}

fn parse(text: &str) -> Option<u64> {
    match text.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => text.parse().ok(),
    }
}

/// Runs `property` once per seed and reports the seed of a failure.
pub(crate) fn for_each_seed(name: &str, mut property: impl FnMut(&mut Rng)) {
    for seed in seeds() {
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| property(&mut Rng(seed))));
        if let Err(panic) = result {
            eprintln!("{name} failed with seed {seed:#x}; add it to tests/regressions/seeds.txt");
            std::panic::resume_unwind(panic);
        }
    }
}

/// SplitMix64: small, fast and good enough to drive test-case generation.
/// The binary's tests include this file too and use only part of it.
#[allow(dead_code)]
pub(crate) struct Rng(u64);

#[allow(dead_code)]
impl Rng {
    pub(crate) fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A value in `0..bound`. `bound` must be non-zero.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }

    pub(crate) fn chance(&mut self, numerator: usize, denominator: usize) -> bool {
        self.below(denominator) < numerator
    }

    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}
