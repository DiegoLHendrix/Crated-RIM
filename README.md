# Crated-RIM

Inventory manager written in Rust.

Crated-RIM (Rust Inventory Manager) keeps track of what you own and where it
is: locations, the rooms inside them, and the items in each room.

> **Status:** early development. The storage library is being built first, and
> the desktop app will be built on top of it.

## Building Source

Requires at least [Rust 1.100.0](https://rustup.rs/).

```bash
git clone https://github.com/DiegoLHendrix/Crated-RIM.git
cd Crated-RIM
cargo build           # debug build
cargo build --release # release build
```

The repository includes a `rust-toolchain.toml`, so `rustup` selects the correct
toolchain, with `rustfmt` and `clippy`, the first time you build.

### Tests and lints

```bash
cargo test            # unit, integration and doc tests
cargo test --doc      # doc tests only
cargo lint            # alias for cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

### Logging

Crated uses [`tracing`](https://docs.rs/tracing). Set `RUST_LOG` to choose how
much is printed:

```bash
RUST_LOG=debug cargo run
RUST_LOG=warn,crated_core=trace cargo run
```

## Project layout

```
crates/
  crated-core/     storage library, no UI dependency
    src/
      config.rs      where Crated keeps its files
      settings.rs    user preferences, saved as TOML
      error.rs       CoreError and the crate's Result alias
      database/      one SQLite connection, migrations and queries
      model/         plain data types (Location, ...)
    tests/           integration tests
```

`crated-core` never depends on a UI crate. That keeps the database logic
testable without opening a window, and lets any front end use it.

Database changes go through migrations in `database/migrations.rs`. Add a new
step at the end of the list and never edit one that has already shipped.

## License

Crated-RIM is licensed under the
[GNU Affero General Public License v3.0](LICENSE).