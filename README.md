# AMM Pricer

A modular, `no_std`-compatible Automated Market Maker (AMM) engine written in Rust. This library provides a unified interface for different pricing curves, allowing you to simulate or build decentralized exchange logic with deterministic integer math.

## Project Architecture

The project is structured to separate mathematical formulas from the pool's state management:

* **`AmmPool<T, C>`**: The core state container in `lib.rs`. It manages token reserves (`reserve_a`, `reserve_b`) and executes swaps using a generic pricing curve.
* **`PricingCurve` Trait**: A standardized interface for different AMM models (Constant Product, StableSwap).
* **`AmmNumeric` Trait**: A numeric abstraction layer ensuring all calculations support checked arithmetic for maximum safety.
* **Newton's Method Solver**: A robust iterative solver used by the StableSwap curve to maintain accuracy between pegged assets.

---

## Features

* **Dual-Curve Support**:
* **Constant Product**: The classic $x \cdot y = k$ model used by Uniswap v2.
* **StableSwap**: A high-efficiency curve for pegged assets (e.g., Stablecoins) using an amplification coefficient ($A$).


* **State Management**: Real-time reserve updates, price quotes, and spot price calculations.
* **Safety**: Full use of `checked_*` arithmetic to prevent overflows/underflows in financial operations.
* **Environment Agnostic**: Designed for both standard Rust applications and `no_std` environments like **Solana** or **Polkadot**.

---

## Mathematical Performance

| Feature | Constant Product | StableSwap |
| --- | --- | --- |
| **Best For** | Volatile pairs (ETH/BTC) | Pegged assets (USDC/USDT) |
| **Price Impact** | Higher (Curved) | Lower (Flat near peg) |
| **Slippage** | Standard | Optimized via $A$ factor |

---

## Usage Example

```rust
use amm_pricer::{AmmPool, ConstantProduct, PricingCurve};

fn main() {
    // 1. Initialize a Constant Product Pool (1:1 ratio)
    let curve = ConstantProduct;
    let mut pool = AmmPool::new(1_000_000u128, 1_000_000u128, curve);

    // 2. Get a quote for a swap
    let amount_in = 100_000u128;
    let quote = pool.quote_a_to_b(amount_in).unwrap();
    println!("Quote: You will receive {} tokens", quote);

    // 3. Execute the swap (updates pool reserves)
    let out = pool.swap_a_to_b(amount_in).expect("Swap failed");
    
    assert_eq!(pool.reserve_a, 1_100_000); // Reserve increased
    println!("Swap executed. Received: {}", out);
}

```

---

## Testing Strategy

The project includes an extensive test suite ensuring logic and state correctness:

* **Pool State Tests**: Verifies that reserves update correctly after swaps (`test_swap_a_to_b_updates_reserves`).
* **Edge Case Handling**: Ensures swaps fail on zero liquidity or invalid inputs.
* **Convergence Tests**: Validates that the StableSwap Newton solver converges on the correct invariant.
* **Property-Based Testing**: Uses `proptest` (in `tests/property_tests.rs`) to verify:
* **Invariant non-decreasing**: The pool's "K" value never drops.
* **Monotonicity**: Larger inputs always yield larger or equal outputs.
* **Pool Integrity**: Swaps cannot drain more than is available in the reserves.



To run the tests:

```bash
cargo test

```

---

## Error Handling

The library uses a specialized `AmmError` enum:

* `ZeroLiquidity`: Triggered if a reserve is 0.
* `InvalidInput`: Triggered if `amount_in` is 0.
* `ExcessiveOutput`: Triggered if a quote exceeds available reserves.
* `Overflow`: Triggered by math reaching the limits of the numeric type.