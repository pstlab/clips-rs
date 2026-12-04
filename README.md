# clips-rs

Safe, idiomatic Rust bindings for the [CLIPS](https://clipsrules.net) expert system.

This repository is a Cargo workspace containing two crates:
- **`clips-rs-sys`** (library name `clips_sys`): Low-level, unsafe FFI bindings generated via `bindgen` to the bundled CLIPS 6.4.2 C API.
- **`clips-rs`** (library name `clips`): A safe, idiomatic Rust wrapper around `clips-rs-sys`, providing memory-safe handles, lifetime-checked builders, and closures for user-defined functions (UDFs).

## Features
- Bundled CLIPS 6.4.2 C source code with automatic compilation and FFI binding generation via `bindgen`.
- Idiomatic builder APIs (`FactBuilder`, `FactModifier`, `MultifieldBuilder`) checked at compile time.
- Automatic memory management via reference-counted handles (`Environment`, `Fact`, `Multifield`).
- Safe registration of Rust closures as CLIPS user-defined functions (`Environment::add_udf`).
- Compile-time thread isolation (`Environment` and its handles are `!Send` and `!Sync`; each thread must instantiate its own `Environment`).

## Requirements
Because `clips-rs-sys` compiles the bundled CLIPS C source and generates bindings at build time, you need:
- A C compiler (`gcc` or `clang`)
- `libclang` (required by `bindgen`)

*(Optional)* If you want to build against a custom local copy of the CLIPS C source instead of the bundled version, set the `CLIPS_SOURCE_DIR` environment variable to the directory containing the CLIPS core `.c` and `.h` files.

## Installation
Add `clips-rs` to your `Cargo.toml`:

```toml
[dependencies]
clips-rs = "0.1.0"
```

The package is published as `clips-rs`, and its Rust library target is imported as `clips`.

## Quick Start

```rust
use clips::{ClipsError, ClipsValue, Environment, Type};

fn main() -> Result<(), ClipsError> {
    let mut env = Environment::new()?;

    // Register a Rust closure as a CLIPS user-defined function
    env.add_udf(
        "double",
        vec![Type::INTEGER | Type::VOID],
        1,
        1,
        vec![vec![Type::INTEGER]],
        |_env, ctx| {
            if let Some(ClipsValue::Integer(n)) = ctx.get_next_argument(Type::INTEGER) {
                ClipsValue::Integer(n * 2)
            } else {
                ClipsValue::Void()
            }
        },
    )?;

    // Define templates and rules
    env.load_from_str(
        r#"
        (deftemplate person (slot name) (slot age))

        (defrule print-double-age
            (person (name ?name) (age ?age))
            =>
            (printout t ?name " doubled age: " (double ?age) crlf))
        "#,
    )?;

    // Build and assert a fact
    let alice = env
        .fact_builder("person")?
        .put_symbol("name", "Alice")?
        .put_int("age", 30)?
        .assert()?;

    // Modify an existing fact
    let alice = env
        .fact_modifier(&alice)?
        .put_int("age", 31)?
        .modify()?;

    // Run the inference engine (-1 = no firing limit)
    env.run(-1);

    // Explicitly retract the fact from the knowledge base
    env.retract_fact(alice)?;

    Ok(())
}
```

## Running Tests

```bash
cargo test
```

## License
The Rust crates (`clips-rs` and `clips-rs-sys`) are licensed under the [MIT License](LICENSE).

The bundled CLIPS 6.4.2 C source code in `clips-sys/clips_source/` is in the Public Domain.