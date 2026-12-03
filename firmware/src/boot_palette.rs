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
        0..=4499 => (1, 2),
        4500..=4919 => (0, 3),
        4920..=5339 => (3, 1),
        5340..=5759 => (2, 0),
        5760..=5975 => OTHER_STANDARD_PAIRS[((bucket - 5760) / 18) as usize],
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
                [18, 18, 18, 420, 0],
                [18, 18, 4500, 18, 0],
                [420, 18, 18, 18, 0],
                [18, 420, 18, 18, 0],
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
