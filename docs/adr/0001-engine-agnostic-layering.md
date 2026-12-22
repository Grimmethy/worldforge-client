# ADR 0001: Engine-agnostic layering

- **Status**: Accepted
- **Date**: 2026-12-06

## Context

The worldforge-client project is a phone-first Godot client
over a Rust simulation core. The owner wants as much of the
client as possible to be engine-agnostic so that another engine
could replace Godot in the future, and so that the simulation
logic can be tested without any GUI at all.

## Decision

The repository is split into three layers, each in its own
directory or crate:

1. **`client-core/`** -- a Rust crate holding all non-engine
   logic: game state, simulation, data models, and the event
   surface (`thinking` / `ready`). It never depends on Godot,
   godot-rust, or any other engine.

2. **`godot-bridge/`** -- a Rust crate that builds a GDExtension
   via godot-rust. It only adapts `client-core` to Godot: it
   forwards Godot signals into `client-core` calls and pushes
   `client-core` events back into the Godot scene tree.

3. **`godot/`** -- the Godot project directory. It owns
   rendering, UI, and touch input only. It consumes the
   GDExtension produced by `godot-bridge`.

Dependencies point one way: `godot` uses `godot-bridge`, which
uses `client-core`. The core never reaches back toward the
engine.

## Consequences

- The core is testable with `cargo test` without Godot, without
  a display, and without network access.
- The engine layer could be swapped (e.g. for another engine)
  by rewriting only `godot-bridge` and `godot/`.
- Android and web exports come from `godot/`; the core is
  engine-agnostic and does not know about either target.
- The three-layer layout is documented here and in
  `CONTEXT.md` (glossary) and referenced from `README.md`.
