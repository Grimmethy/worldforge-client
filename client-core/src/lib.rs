//! Engine-agnostic client logic for worldforge-client.
//!
//! This crate holds all non-engine logic: game state, simulation
//! coordination, and data models. It must never depend on Godot,
//! godot-rust, or any other game engine.

pub mod controls;
pub mod raid;
