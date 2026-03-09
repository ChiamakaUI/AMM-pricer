use proptest::prelude::*;
use amm_pricer::{ConstantProduct, PricingCurve, StableSwap};

proptest! {
    #[test]
    fn constant_product_never_drains_pool(
        reserve_in in 1u128..1_000_000u128,
        reserve_out in 1u128..1_000_000u128,
        amount_in in 1u128..100_000u128,
    ) {
        let curve = ConstantProduct;

        let result = curve.get_amount_out(reserve_in, reserve_out, amount_in);

        if let Ok(output) = result {
            prop_assert!(output < reserve_out);
        }
    }
}

proptest! {
    #[test]
    fn invariant_non_decreasing(
        reserve_in in 1000u128..1_000_000u128,
        reserve_out in 1000u128..1_000_000u128,
        amount_in in 1u128..10_000u128,
    ) {
        let curve = ConstantProduct;

        let k_before = curve.calculate_invariant(reserve_in, reserve_out).unwrap();

        if let Ok(amount_out) = curve.get_amount_out(reserve_in, reserve_out, amount_in) {

            let new_reserve_in = reserve_in + amount_in;
            let new_reserve_out = reserve_out - amount_out;

            let k_after = curve.calculate_invariant(new_reserve_in, new_reserve_out).unwrap();

            prop_assert!(k_after >= k_before);
        }
    }
}

proptest! {
    #[test]
    fn stable_swap_never_drains_pool(
        reserve_in in 1_000u128..1_000_000u128,
        reserve_out in 1_000u128..1_000_000u128,
        amount_in in 1u128..10_000u128,
        amp in 1u128..500u128,
    ) {
        let curve = StableSwap::new(amp);

        let result = curve.get_amount_out(reserve_in, reserve_out, amount_in);

        if let Ok(output) = result {
            prop_assert!(output < reserve_out);
        }
    }
}

proptest! {
    #[test]
    fn zero_input_returns_zero(
        reserve_in in 1_000u128..1_000_000u128,
        reserve_out in 1_000u128..1_000_000u128,
    ) {
        let curve = ConstantProduct;

        let result = curve.get_amount_out(reserve_in, reserve_out, 0);

        if let Ok(output) = result {
            prop_assert_eq!(output, 0);
        }
    }
}

proptest! {
    #[test]
    fn larger_input_gives_larger_output(
        reserve_in in 10_000u128..1_000_000u128,
        reserve_out in 10_000u128..1_000_000u128,
        amount_small in 1u128..1_000u128,
        amount_big in 1_001u128..10_000u128,
    ) {
        let curve = ConstantProduct;

        let out_small = curve.get_amount_out(reserve_in, reserve_out, amount_small);
        let out_big = curve.get_amount_out(reserve_in, reserve_out, amount_big);

        if let (Ok(o1), Ok(o2)) = (out_small, out_big) {
            prop_assert!(o2 >= o1);
        }
    }
}