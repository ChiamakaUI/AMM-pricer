mod state;

mod curves;
pub mod error;

pub use curves::{ConstantProduct, StableSwap};
pub use error::{AmmError, AmmResult};
pub use state::{AmmNumeric, PricingCurve};

#[derive(Debug)]
pub struct AmmPool<T: AmmNumeric, C: PricingCurve<T>> {
    pub reserve_a: T,
    pub reserve_b: T,
    pub curve: C,
}

impl<T: AmmNumeric, C: PricingCurve<T>> AmmPool<T, C> {
    pub fn new(reserve_a: T, reserve_b: T, curve: C) -> Self {
        Self {
            reserve_a,
            reserve_b,
            curve,
        }
    }

    pub fn swap_a_to_b(&mut self, amount_in: T) -> AmmResult<T> {
        let amount_out = self
            .curve
            .get_amount_out(self.reserve_a, self.reserve_b, amount_in)?;

        self.reserve_a = self
            .reserve_a
            .checked_add(&amount_in)
            .ok_or(AmmError::Overflow)?;

        self.reserve_b = self
            .reserve_b
            .checked_sub(&amount_out)
            .ok_or(AmmError::Overflow)?;

        Ok(amount_out)
    }

    pub fn swap_b_to_a(&mut self, amount_in: T) -> AmmResult<T> {
        let amount_out = self
            .curve
            .get_amount_out(self.reserve_b, self.reserve_a, amount_in)?;

        self.reserve_b = self
            .reserve_b
            .checked_add(&amount_in)
            .ok_or(AmmError::Overflow)?;

        self.reserve_a = self
            .reserve_a
            .checked_sub(&amount_out)
            .ok_or(AmmError::Overflow)?;

        Ok(amount_out)
    }

    pub fn get_price_a(&self) -> AmmResult<T> {
        self.curve.spot_price(self.reserve_a, self.reserve_b)
    }

    pub fn get_price_b(&self) -> AmmResult<T> {
        self.curve.spot_price(self.reserve_b, self.reserve_a)
    }

    pub fn quote_a_to_b(&self, amount_in: T) -> AmmResult<T> {
        self.curve
            .get_amount_out(self.reserve_a, self.reserve_b, amount_in)
    }

    pub fn quote_b_to_a(&self, amount_in: T) -> AmmResult<T> {
        self.curve
            .get_amount_out(self.reserve_b, self.reserve_a, amount_in)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_pool_constant_product() {
        let curve = ConstantProduct;
        let pool = AmmPool::new(1_000u128, 2_000u128, curve);

        assert_eq!(pool.reserve_a, 1_000u128);
        assert_eq!(pool.reserve_b, 2_000u128);
    }

    #[test]
    fn test_quote_a_to_b_constant_product() {
        let curve = ConstantProduct;
        let pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let quote = pool.quote_a_to_b(100u128).unwrap();

        assert!(quote > 0);
        assert!(quote < 1_000u128);
    }

    #[test]
    fn test_quote_b_to_a_constant_product() {
        let curve = ConstantProduct;
        let pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let quote = pool.quote_b_to_a(100u128).unwrap();

        assert!(quote > 0);
        assert!(quote < 1_000u128);
    }

    #[test]
    fn test_swap_a_to_b_updates_reserves_constant_product() {
        let curve = ConstantProduct;
        let mut pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let amount_out = pool.swap_a_to_b(100u128).unwrap();

        assert_eq!(pool.reserve_a, 1_100u128);
        assert_eq!(pool.reserve_b, 1_000u128 - amount_out);
        assert!(amount_out > 0);
    }

    #[test]
    fn test_swap_b_to_a_updates_reserves_constant_product() {
        let curve = ConstantProduct;
        let mut pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let amount_out = pool.swap_b_to_a(100u128).unwrap();

        assert_eq!(pool.reserve_b, 1_100u128);
        assert_eq!(pool.reserve_a, 1_000u128 - amount_out);
        assert!(amount_out > 0);
    }

    #[test]
    fn test_get_price_a_constant_product() {
        let curve = ConstantProduct;
        let pool = AmmPool::new(1_000u128, 2_000u128, curve);

        let price = pool.get_price_a().unwrap();

        assert_eq!(price, 2u128);
    }

    #[test]
    fn test_get_price_b_constant_product() {
        let curve = ConstantProduct;
        let pool = AmmPool::new(1_000u128, 2_000u128, curve);

        let price = pool.get_price_b().unwrap();

        assert_eq!(price, 0u128);
    }

    #[test]
    fn test_swap_a_to_b_zero_input_fails() {
        let curve = ConstantProduct;
        let mut pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let result = pool.swap_a_to_b(0u128);

        assert!(matches!(result, Err(AmmError::InvalidInput)));
    }

    #[test]
    fn test_swap_b_to_a_zero_input_fails() {
        let curve = ConstantProduct;
        let mut pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let result = pool.swap_b_to_a(0u128);

        assert!(matches!(result, Err(AmmError::InvalidInput)));
    }

    #[test]
    fn test_swap_changes_reserves() {
        let curve = ConstantProduct;
        let mut pool = AmmPool::new(1_000u128, 1_000u128, curve);

        let _ = pool.swap_a_to_b(100u128).unwrap();

        assert_ne!(pool.reserve_a, 1_000u128);
        assert_ne!(pool.reserve_b, 1_000u128);
    }

    #[test]
    fn test_quote_fails_on_zero_liquidity() {
        let curve = ConstantProduct;
        let pool = AmmPool::new(0u128, 1_000u128, curve);

        let result = pool.quote_a_to_b(100u128);

        assert!(matches!(result, Err(AmmError::ZeroLiquidity)));
    }

    #[test]
    fn test_swap_a_to_b_stableswap() {
        let curve = StableSwap::new(100);
        let mut pool = AmmPool::new(1_000_000u128, 1_000_000u128, curve);

        let amount_out = pool.swap_a_to_b(10_000u128).unwrap();

        assert_eq!(pool.reserve_a, 1_010_000u128);
        assert_eq!(pool.reserve_b, 1_000_000u128 - amount_out);
        assert!(amount_out > 0);
    }

    #[test]
    fn test_quote_a_to_b_stableswap() {
        let curve = StableSwap::new(100);
        let pool = AmmPool::new(1_000_000u128, 1_000_000u128, curve);

        let quote = pool.quote_a_to_b(10_000u128).unwrap();

        assert!(quote > 0);
        assert!(quote < 1_000_000u128);
    }

    #[test]
    fn test_get_price_a_stableswap() {
        let curve = StableSwap::new(100);
        let pool = AmmPool::new(1_000_000u128, 1_000_000u128, curve);

        let price = pool.get_price_a().unwrap();

        assert!(price > 0);
    }
}
