use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;

#[test]
fn six_over_four_bars_is_two_two_one_one_in_some_order() {
    for seed in 0..20 {
        let mut shares = spread(6, 4, &mut StdRng::seed_from_u64(seed));
        assert_eq!(shares.iter().sum::<usize>(), 6);
        shares.sort_unstable();
        assert_eq!(shares, [1, 1, 2, 2]);
    }
}

#[test]
fn fewer_than_the_bars_leaves_some_empty() {
    let shares = spread(1, 3, &mut StdRng::seed_from_u64(1));
    assert_eq!(shares.iter().sum::<usize>(), 1);
    assert_eq!(shares.len(), 3);
}

#[test]
fn the_extra_bars_change_with_the_seed() {
    let first = spread(2, 4, &mut StdRng::seed_from_u64(0));
    let differs = (1..20).any(|s| spread(2, 4, &mut StdRng::seed_from_u64(s)) != first);
    assert!(differs);
}
