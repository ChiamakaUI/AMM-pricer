use crate::error::AmmResult;
use num_traits::Float;

pub trait PricingCurve<T: Float> {
    fn get_amount_out(&self, reserve_in: T, reserve_out: T, amount_in: T) -> AmmResult<T>;
    fn get_amount_in(&self, reserve_in: T, reserve_out: T, amount_out: T) -> AmmResult<T>;
    fn spot_price(&self, reserve_in: T, reserve_out: T) -> AmmResult<T>;
    fn calculate_invariant(&self, reserve_in: T, reserve_out: T) -> AmmResult<T>;
}
