use crate::{
    error::{AmmError, AmmResult},
    state::PricingCurve,
};
use num_traits::Float;

pub struct ConstantProduct;

impl<T: Float> PricingCurve<T> for ConstantProduct {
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

        let denominator = reserve_out - amount_out;

        if denominator == T::zero() {
            return Err(AmmError::Overflow);
        }

        let amount_in = (amount_out * reserve_in) / denominator;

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

        let denominator = reserve_in + amount_in;

        if denominator == T::zero() {
            return Err(AmmError::Overflow);
        }

        let amount_out = (amount_in * reserve_out) / denominator;

        if amount_out >= reserve_out {
            return Err(AmmError::InsufficientOutput);
        }
        Ok(amount_out)
    }

    fn calculate_invariant(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }
        let invariant = reserve_in * reserve_out;

        Ok(invariant)
    }

    fn spot_price(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        let price = reserve_out / reserve_in;

        Ok(price)
    }
}
