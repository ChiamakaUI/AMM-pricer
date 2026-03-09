use crate::{
    error::{AmmError, AmmResult},
    state::{AmmNumeric, PricingCurve},
};

pub struct ConstantProduct;

impl<T: AmmNumeric> PricingCurve<T> for ConstantProduct {
    fn get_amount_in(&self, reserve_in: T, reserve_out: T, amount_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        if amount_out <= T::zero() {
            return Err(AmmError::InsufficientInput);
        }

        if amount_out >= reserve_out {
            return Err(AmmError::ExcessiveOutput);
        }

        let numerator = amount_out
            .checked_mul(&reserve_in)
            .ok_or(AmmError::Overflow)?;

        let denominator = reserve_out
            .checked_sub(&amount_out)
            .ok_or(AmmError::Overflow)?;

        if denominator == T::zero() {
            return Err(AmmError::Overflow);
        }

        let amount_in = numerator
            .checked_div(&denominator)
            .ok_or(AmmError::Overflow)?;

        if amount_in >= reserve_in {
            return Err(AmmError::InsufficientOutput);
        }

        Ok(amount_in)
    }

    fn get_amount_out(&self, reserve_in: T, reserve_out: T, amount_in: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        if amount_in <= T::zero() {
            return Err(AmmError::InvalidInput);
        }

        let numerator = amount_in
            .checked_mul(&reserve_out)
            .ok_or(AmmError::Overflow)?;

        let denominator = reserve_in
            .checked_add(&amount_in)
            .ok_or(AmmError::Overflow)?;

        if denominator == T::zero() {
            return Err(AmmError::Overflow);
        }

        let amount_out = numerator
            .checked_div(&denominator)
            .ok_or(AmmError::Overflow)?;

        if amount_out >= reserve_out {
            return Err(AmmError::InsufficientOutput);
        }
        Ok(amount_out)
    }

    fn calculate_invariant(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        let invariant = reserve_in
            .checked_mul(&reserve_out)
            .ok_or(AmmError::Overflow)?;

        Ok(invariant)
    }

    fn spot_price(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        let price = reserve_out
            .checked_div(&reserve_in)
            .ok_or(AmmError::Overflow)?;

        Ok(price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_liquidity() {
        let curve = ConstantProduct;

        let result = curve.get_amount_out(0, 1_000_000, 1000);

        assert_eq!(result, Err(AmmError::ZeroLiquidity));
    }

    #[test]
    fn test_basic_swap() {
        let curve = ConstantProduct;
        let out = curve.get_amount_out(1000, 1000, 100).unwrap();
        assert!(out > 0);
        assert!(out < 1000);
    }

    #[test]
    fn test_invariant() {
        let curve = ConstantProduct;

        let k = curve.calculate_invariant(1000, 2000).unwrap();

        assert_eq!(k, 2_000_000);
    }

    #[test]
    fn test_spot_price() {
        let curve = ConstantProduct;

        let price = curve.spot_price(1_000, 2_000).unwrap();

        assert_eq!(price, 2);
    }

    #[test]
    fn test_spot_price_zero_liquidity() {
        let curve = ConstantProduct;
        let result = curve.spot_price(0, 1000);

        assert!(matches!(result, Err(AmmError::ZeroLiquidity)));
    }
}
