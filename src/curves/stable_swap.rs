use crate::{
    error::{AmmError, AmmResult},
    state::PricingCurve,
};
use num_traits::Float;
pub struct StableSwap;

impl<T> PricingCurve<T> for StableSwap
where
    T: Float,
{
    fn calculate_invariant(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }
        let invariant = reserve_in + reserve_out;

        Ok(invariant)
    }

    fn get_amount_in(&self, reserve_in: T, reserve_out: T, amount_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        if amount_out >= reserve_out {
            return Err(AmmError::ExcessiveOutput);
        }

        let amp = T::from(100).unwrap(); // amplification coefficient

        let numerator = amount_out * reserve_in * amp;
        let denominator = reserve_out - (amount_out * amp);

        if denominator == T::zero() {
            return Err(AmmError::Overflow);
        }

        let amount_in = numerator / denominator;

        Ok(amount_in)
    }
    fn get_amount_out(&self, reserve_in: T, reserve_out: T, amount_in: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        if amount_in <= T::zero() {
            return Err(AmmError::InvalidInput);
        }

        let amp = T::from(100).ok_or(AmmError::Overflow)?; // amplification coefficient

        let numerator = amount_in * reserve_out * amp;
        let denominator = reserve_in + (amount_in * amp);

        if denominator == T::zero() {
            return Err(AmmError::Overflow);
        }

        let amount_out = numerator / denominator;

        Ok(amount_out)
    }

    fn spot_price(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        if reserve_in <= T::zero() || reserve_out <= T::zero() {
            return Err(AmmError::ZeroLiquidity);
        }

        let amp = T::from(100).ok_or(AmmError::Overflow)?;

        let price = (reserve_out * amp) / reserve_in;

        Ok(price)
    }
}
