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

## In `client-core` so far

| | |
| --- | --- |
| `controls` | The camera decides where you face; the way the mouse or thumb last went is the side you swing from or guard; free look; walking and dodging |
| `raid` | How a goblin goes for you: weapon up, run in, a tell, the swing. From the tell on it cannot turn after you |

Rule numbers are not in this repo: they come from a pack in [mechanicsforge](https://github.com/Grimmethy/mechanicsforge) and are handed in. Both modules are ports of a playable page, [code-characters](https://github.com/Grimmethy/code-characters), where a fight can be tried in a browser. Nothing is drawn in Godot yet.

The phone game is played sideways: stick on the left, fight buttons on the right, the rest of the screen turns the camera.

## Build

```
cargo build --workspace
```

## License

MIT OR Apache-2.0 -- see [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).
