//! Standalone StickS3 palette selection. Neither the draw nor its result is saved.

const BUCKETS: u32 = 6000;
const REJECTION_START: u32 = BUCKETS.wrapping_neg() % BUCKETS;

const OTHER_STANDARD_PAIRS: [(u8, u8); 12] = [
    (0, 0),
    (0, 1),
    (0, 2),
    (1, 0),
    (1, 1),
    (1, 3),
    (2, 1),
    (2, 2),
    (2, 3),
    (3, 0),
    (3, 2),
    (3, 3),
];

fn palette_for_bucket(bucket: u32) -> (u8, u8) {
    debug_assert!(bucket < BUCKETS);
    match bucket {
        0..=4475 => (1, 2),
        4476..=4875 => (0, 3),
        4876..=5275 => (3, 1),
        5276..=5675 => (2, 0),
        5676..=5975 => OTHER_STANDARD_PAIRS[((bucket - 5676) / 25) as usize],
        _ => (4, 4),
    }
}

pub fn choose(mut sample: impl FnMut() -> u32) -> (u8, u8) {
    loop {
        let value = sample();
        // Reject the short initial range so each bucket has exactly the
        // same number of accepted inputs in the full u32 domain.
        if value >= REJECTION_START {
            return palette_for_bucket(value % BUCKETS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BUCKETS, REJECTION_START, choose, palette_for_bucket};

    #[test]
    fn every_bucket_has_the_specified_palette_frequency() {
        let mut counts = [[0; 5]; 5];
        for bucket in 0..BUCKETS {
            let (felt, back) = palette_for_bucket(bucket);
            counts[felt as usize][back as usize] += 1;
        }
        assert_eq!(
            counts,
            [
                [25, 25, 25, 400, 0],
                [25, 25, 4476, 25, 0],
                [400, 25, 25, 25, 0],
                [25, 400, 25, 25, 0],
                [0, 0, 0, 0, 24],
            ],
        );
    }

    #[test]
    fn choose_redraws_the_short_range_without_modulo_bias() {
        let accepted_count = u64::from(u32::MAX) + 1 - u64::from(REJECTION_START);
        assert_eq!(accepted_count % u64::from(BUCKETS), 0);

        let mut samples = [0, REJECTION_START - 1, BUCKETS - 1].into_iter();
        assert_eq!(choose(|| samples.next().unwrap()), (4, 4));
        assert_eq!(samples.next(), None);

        for bucket in 0..BUCKETS {
            assert_eq!(choose(|| BUCKETS + bucket), palette_for_bucket(bucket));
        }
    }
}
