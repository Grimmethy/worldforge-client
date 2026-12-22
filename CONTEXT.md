# Context

Glossary of terms used throughout the worldforge-client codebase
and documentation.

## Session

One play session against the Rust core. A Session owns the
connection to `worldforge-server` (when online), the local
sandbox state (when offline), and the lifecycle of the
`client-core` instance that simulates the world for that play.

## client-core

The engine-agnostic Rust crate (`client-core`) that holds all
non-engine logic: game state, simulation, data models, and the
event surface (`thinking` / `ready`). It never depends on Godot,
godot-rust, or any other game engine, so it can be tested with
`cargo test` alone.

## bridge

The `godot-bridge` crate, a GDExtension built with godot-rust
that adapts `client-core` to Godot. It converts Godot signals
into calls on `client-core` and pushes `client-core` events back
into the Godot scene tree. It owns no game logic.

## take-over

The player taking control of any character in the world, from a
continent-scale avatar down to an infant toddling around the
house. The `client-core` exposes a `take_over` request; the
bridge forwards it to Godot, which updates the active character
node.

## thinking

An event emitted by `client-core` while it is computing a turn
or an AI decision. The bridge propagates it to Godot so the UI
can show a "thinking" indicator. The client never polls for it;
it reacts to the event.

## ready

An event emitted by `client-core` when a previously requested
computation (a turn, an AI decision) has finished and the result
is available. The bridge propagates it to Godot so the UI can
update and the next turn can begin. Paired with `thinking`.
