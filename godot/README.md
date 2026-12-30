# godot/

This directory holds the Godot project files. It handles
rendering and touch input only; all game logic lives in the
`client-core` crate and is exposed to Godot through the
`godot-bridge` GDExtension.

See `docs/adr/0001-engine-agnostic-layering.md` for the
three-layer layout this directory is part of.
