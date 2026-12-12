# All you need is 64 bits
A software quality project implementing LGP.

Made by Boris HILKENS and Kevin KUZU.

## Running the program

Without editing the program, it outputs the 10 best cartpole programs and theirs operations.

## Save And Load
The program save automaticly the last generation in `derniere_generation.json`

### To load the data:
```rust
let data = fs::read_to_string("derniere_generation.json").unwrap();
let pop: Vec<Programme> = serde_json::from_str(&data).unwrap();
```

## Tests

to run the tests, run ```cargo test``` in your terminal.

## Technical notes

### A sequence of program is coded like this
Output                          => 2Bits
Opération + - / *               => 2Bits
Registre 4                      => 3Bits
Input : x x_dot theta theta_dot => 3Bits

### Sequence of action in main

Evolution is Action -> Selection -> Mutation (repopulation) -> Action -> ...

Action determine the score for each program using the env.
Selection is by default Truncation, it keeps the xx% of the best
Mutation repopulate the programs, by default, it is UniformMutation