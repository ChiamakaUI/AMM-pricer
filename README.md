# AMM Pricer

A generic, `no_std`-compatible Automated Market Maker pricing engine written in Rust.

## Features

- Constant Product AMM (Uniswap-style)
- Simplified StableSwap curve
- Generic numeric trait abstraction
- Checked arithmetic for overflow safety
- Proper error handling
- Unit tests
- Property-based testing with proptest
- Designed for Solana program compatibility

## Design Goals

- Deterministic integer math
- No heap allocation
- `#![no_std]` compatible
- Overflow-safe
- Protocol-level correctness

## Pricing Curves

### Constant Product

Maintains invariant:

x * y = k

### StableSwap (Simplified)

Uses amplification coefficient `A` to reduce slippage around peg.

## Errors

- ZeroLiquidity
- InvalidInput
- Overflow

All math uses checked arithmetic.

## Testing Strategy

- Unit tests per curve
- Edge case testing (zero liquidity, overflow)
- Property-based testing:
  - Pool cannot be drained
  - Invariant non-decreasing
  - Monotonic output
  - Zero input behavior

## Example

```rust
let curve = ConstantProduct;

let amount_out = curve.get_amount_out(
    1_000_000,
    1_000_000,
    10_000
)?;
