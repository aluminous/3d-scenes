//! The maze: its plan, what its rooms are, and how both become something to walk through.

mod build;
mod choose;
pub mod plan;

pub use build::{Exit, Maze, Place};
pub use plan::{Door, Form, Kind, Level, Mood, Plan, Room, Style, LANDMARKS, VAULT};
