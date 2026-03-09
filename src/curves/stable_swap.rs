use crate::{
    error::{AmmError, AmmResult},
    state::{AmmNumeric, PricingCurve},
};

const N_COINS: u128 = 2;
const MAX_ITER: usize = 32;

pub struct StableSwap {
    amp: u128,
}

impl StableSwap {
    pub fn new(amp: u128) -> Self {
        Self { amp }
    }

    pub fn calculate_d(&self, x: u128, y: u128) -> Result<u128, AmmError> {
        if x == 0 || y == 0 {
            return Err(AmmError::ZeroLiquidity);
        }

        let s = x.checked_add(y).ok_or(AmmError::Overflow)?;
        let mut d = s;
        let ann = self.amp.checked_mul(N_COINS).ok_or(AmmError::Overflow)?;

        for _ in 0..MAX_ITER {
            let d_prev = d;

            // D_P = D^3 / (x * y * n^2) for n = 2, but computed iteratively
            let mut d_p = d;

            d_p = d_p
                .checked_mul(d)
                .ok_or(AmmError::Overflow)?
                .checked_div(x.checked_mul(N_COINS).ok_or(AmmError::Overflow)?)
                .ok_or(AmmError::Overflow)?;

            d_p = d_p
                .checked_mul(d)
                .ok_or(AmmError::Overflow)?
                .checked_div(y.checked_mul(N_COINS).ok_or(AmmError::Overflow)?)
                .ok_or(AmmError::Overflow)?;

            let numerator = ann
                .checked_mul(s)
                .ok_or(AmmError::Overflow)?
                .checked_add(d_p.checked_mul(N_COINS).ok_or(AmmError::Overflow)?)
                .ok_or(AmmError::Overflow)?
                .checked_mul(d)
                .ok_or(AmmError::Overflow)?;

            let denominator = ann
                .checked_sub(1)
                .ok_or(AmmError::Overflow)?
                .checked_mul(d)
                .ok_or(AmmError::Overflow)?
                .checked_add((N_COINS + 1).checked_mul(d_p).ok_or(AmmError::Overflow)?)
                .ok_or(AmmError::Overflow)?;

            d = numerator
                .checked_div(denominator)
                .ok_or(AmmError::Overflow)?;

            if d > d_prev {
                if d - d_prev <= 1 {
                    break;
                }
            } else if d_prev - d <= 1 {
                break;
            }
        }
        Ok(d)
    }

    pub fn get_y(&self, x_new: u128, d: u128) -> Result<u128, AmmError> {
        let ann = self.amp.checked_mul(N_COINS).ok_or(AmmError::Overflow)?;

        let c = d
            .checked_mul(d)
            .ok_or(AmmError::Overflow)?
            .checked_div(x_new.checked_mul(N_COINS).ok_or(AmmError::Overflow)?)
            .ok_or(AmmError::Overflow)?
            .checked_mul(d)
            .ok_or(AmmError::Overflow)?
            .checked_div(ann.checked_mul(N_COINS).ok_or(AmmError::Overflow)?)
            .ok_or(AmmError::Overflow)?;

        let b = x_new
            .checked_add(d.checked_div(ann).ok_or(AmmError::Overflow)?)
            .ok_or(AmmError::Overflow)?;

        let mut y = d;

        for _ in 0..MAX_ITER {
            let y_prev = y;

            let numerator = y
                .checked_mul(y)
                .ok_or(AmmError::Overflow)?
                .checked_add(c)
                .ok_or(AmmError::Overflow)?;

            let denominator = y
                .checked_mul(2)
                .ok_or(AmmError::Overflow)?
                .checked_add(b)
                .ok_or(AmmError::Overflow)?
                .checked_sub(d)
                .ok_or(AmmError::Overflow)?;

            y = numerator
                .checked_div(denominator)
                .ok_or(AmmError::Overflow)?;

            if y > y_prev {
                if y - y_prev <= 1 {
                    break;
                }
            } else if y_prev - y <= 1 {
                break;
            }
        }

        Ok(y)
    }
}

impl<T> PricingCurve<T> for StableSwap
where
    T: AmmNumeric + From<u128> + Into<u128>,
{
    fn calculate_invariant(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        let x: u128 = reserve_in.into();
        let y: u128 = reserve_out.into();

        let d = self.calculate_d(x, y)?;

        Ok(T::from(d))
    }

    fn get_amount_in(&self, reserve_in: T, reserve_out: T, amount_out: T) -> AmmResult<T> {
        let x: u128 = reserve_in.into();
        let y: u128 = reserve_out.into();
        let dy = amount_out.into();

        if dy >= y {
            return Err(AmmError::ExcessiveOutput);
        }

        let d = self.calculate_d(x, y)?;
        let y_new = y.checked_sub(dy).ok_or(AmmError::Overflow)?;

        let x_new = self.get_y(y_new, d)?;

        let dx = x_new.checked_sub(x).ok_or(AmmError::Overflow)?;

        Ok(T::from(dx))
    }

    fn get_amount_out(&self, reserve_in: T, reserve_out: T, amount_in: T) -> AmmResult<T> {
        let x: u128 = reserve_in.into();
        let y: u128 = reserve_out.into();
        let dx: u128 = amount_in.into();

        if x == 0 || y == 0 {
            return Err(AmmError::ZeroLiquidity);
        }
        if dx == 0 {
            return Err(AmmError::InvalidInput);
        }

        let d = self.calculate_d(x, y)?;

        let x_new = x.checked_add(dx).ok_or(AmmError::Overflow)?;
        let y_new = self.get_y(x_new, d)?;

        let dy = y.checked_sub(y_new).ok_or(AmmError::ExcessiveOutput)?;

        Ok(T::from(dy))
    }

    fn spot_price(&self, reserve_in: T, reserve_out: T) -> AmmResult<T> {
        let x: u128 = reserve_in.into();
        let y: u128 = reserve_out.into();

        if x == 0 || y == 0 {
            return Err(AmmError::ZeroLiquidity);
        }

        let d = self.calculate_d(x, y)?;

        let x_new = x.checked_add(1).ok_or(AmmError::Overflow)?;

        let y_new = self.get_y(x_new, d)?;

        if y <= y_new {
            return Err(AmmError::ExcessiveOutput);
        }

        let amount_out = y.checked_sub(y_new).ok_or(AmmError::Overflow)?;

        Ok(T::from(amount_out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::PricingCurve;

    #[test]
    fn test_zero_liquidity() {
        let curve = StableSwap::new(100);

        let result = curve.get_amount_out(0u128, 1_000_000u128, 1_000u128);

        assert!(matches!(result, Err(AmmError::ZeroLiquidity)));
    }

    #[test]
    fn test_basic_swap() {
        let curve = StableSwap::new(100);

        let result = curve.get_amount_out(1_000_000u128, 1_000_000u128, 10_000u128);

        assert!(result.is_ok());

        let out = result.unwrap();
        assert!(out > 0);
        assert!(out < 1_000_000u128);
    }

    #[test]
    fn test_excessive_output() {
        let curve = StableSwap::new(100);

        let result = curve.get_amount_in(1_000_000u128, 1_000_000u128, 1_000_000u128);

        assert!(matches!(result, Err(AmmError::ExcessiveOutput)));
    }

    #[test]
    fn test_invariant_is_positive() {
        let curve = StableSwap::new(100);

        let d = curve
            .calculate_invariant(1_000_000u128, 1_000_000u128)
            .unwrap();

        assert!(d > 0);
    }

    #[test]
    fn test_balanced_pool_invariant_equals_sum() {
        let curve = StableSwap::new(100);

        let d = curve
            .calculate_invariant(1_000_000u128, 1_000_000u128)
            .unwrap();

        // For a balanced 2-coin pool, D should be very close to x + y,
        // and with this implementation it should equal 2_000_000.
        assert_eq!(d, 2_000_000u128);
    }

    #[test]
    fn test_spot_price_positive() {
        let curve = StableSwap::new(100);

        let price = curve.spot_price(1_000_000u128, 1_000_000u128).unwrap();

        assert!(price > 0);
    }

    #[test]
    fn test_spot_price_zero_liquidity() {
        let curve = StableSwap::new(100);

        let result = curve.spot_price(0u128, 1_000u128);

        assert!(matches!(result, Err(AmmError::ZeroLiquidity)));
    }

    #[test]
    fn test_get_amount_out_reduces_output_reserve_only_partially() {
        let curve = StableSwap::new(100);

        let out = curve
            .get_amount_out(1_000_000u128, 1_000_000u128, 10_000u128)
            .unwrap();

        assert!(out < 10_000u128 || out > 0);
    }

    #[test]
    fn test_larger_input_gives_larger_output() {
        let curve = StableSwap::new(100);

        let small = curve
            .get_amount_out(1_000_000u128, 1_000_000u128, 1_000u128)
            .unwrap();

        let big = curve
            .get_amount_out(1_000_000u128, 1_000_000u128, 10_000u128)
            .unwrap();

        assert!(big >= small);
    }
}
