# worldforge-client

Phone-first Godot client over a Rust core (hex map, take over
any character, Android and web export, offline play).

## Layout

Three layers, engine-agnostic at the core:

1. **`client-core/`** -- Rust crate, all non-engine logic.
2. **`godot-bridge/`** -- GDExtension via godot-rust.
3. **`godot/`** -- Godot project, rendering and touch input only.

See [ADR 0001](docs/adr/0001-engine-agnostic-layering.md) for
the layering decision and [CONTEXT.md](CONTEXT.md) for the
glossary.

## Build

```
cargo build --workspace
```

## License

MIT OR Apache-2.0 -- see [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).
