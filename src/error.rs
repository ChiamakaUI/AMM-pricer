use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum AmmError {
    #[error("Zero liquidity in pool")]
    ZeroLiquidity,

    #[error("Input amount must be greater than zero")]
    InvalidInput,

    #[error("Math overflow occurred")]
    Overflow,

    #[error("Insufficient output amount")]
    InsufficientOutput,

    #[error("Invalid reserve amounts")]
    InvalidReserves,

    #[error("Insufficient input amount")]
    InsufficientInput,

    #[error("Invalid swap: output would exceed reserves")]
    ExcessiveOutput,
}

pub type AmmResult<T> = Result<T, AmmError>;