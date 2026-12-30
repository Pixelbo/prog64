<p align="center">
  <img src="./crablang.png" alt="CrabLang" width="250">
</p>

# All you need is 64 bits

A software quality project implementing Linear Genetic Programming (LGP) in Rust on the CartPole environment.

Made by Boris HILKENS and Kevin KUZU.

## Running the program

```bash
cargo run --release
```

By default, the program runs an evolution and outputs the 10 best CartPole programs along with their operations.

### Configuration

Training parameters can be adjusted at the top of `lgp/src/main.rs`:
- `NB_GENERATIONS`: number of generations
- `NB_POPULATION`: population size
- `NB_THREADS`: number of threads used for parallel evaluation
- `SEED`: RNG seed (`0` uses the current UNIX timestamp; any fixed value ensures deterministic runs)

## Save and Load

The program automatically saves the last generation in `derniere_generation.json`.

To load a saved generation in Rust:
```rust
use prog64::storage::charger_generation;

let pop = charger_generation("derniere_generation.json").unwrap();
```

## Tests & Code Quality

Run all unit and integration tests:
```bash
cargo test
```

Code formatting, linting, and dependency checks are automated via GitHub Actions (`cargo fmt`, `cargo clippy`, `cargo audit`, `cargo deny`).

## Project Structure

- `env/`: CartPole environment and deterministic `PCGRng`
- `lgp/src/`: LGP core (`progamme`, `interpretor`, `selector`, `mutation`, `storage`, `main`)
- `lgp/tests/`: Integration tests (full evolution pipeline, determinism, and storage)

## Technical Notes

### Our program encoding (64 bits)

```text
Output                             => 2 bits
Operation (+, -, /, *)             => 2 bits
Register (4 registers)             => 3 bits
Input (x, x_dot, theta, theta_dot) => 3 bits
```

### Evolution loop

`Action -> Selection -> Mutation (repopulation) -> Action -> ...`

- **Action**: evaluates each program in parallel on CartPole to compute its score.
- **Selection**: `Truncation` by default, keeping the top percentage of the population.
- **Mutation**: `UniformMutation` by default, repopulating the rest of the generation from the selected programs.

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.