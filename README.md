# Rust Economy Optimizer

Author: Elijah Rutherford

A configuration-driven resource economy simulator and optimizer written entirely in Rust.

The capstone application is located in `assn7/`.

## Run

```powershell
cd assn7
cargo run
```

## Development checks

Run these commands from `assn7/`:

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build
cargo test
```

## Phase one: Rust capstone

- [x] Initialize binary crate and establish project layout.
- [ ] Define validated resource quantities, resources, inventories, producer and consumer definitions, and economy state.
- [ ] Load and validate economy configuration from a file.
- [ ] Implement purchases, production, consumption, and simulation ticks.
- [ ] Implement quantity and production-rate goals and greedy action ranking.
- [ ] Implement manual, advisor, and automatic terminal modes.
- [ ] Add end-to-end tests, example configurations, and usage documentation.
- [ ] Run final formatting, linting, build, and test checks.

Add unit tests during each implementation milestone.

## Phase two: Analysis of Programming Languages

Potential extensions include production chains, technologies, competing demand,
alternate optimization strategies, multi-step planning, scheduling, and parallel
evaluation. Final scope depends on the course requirements.
