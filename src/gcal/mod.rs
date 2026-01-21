//! Google Calendar synchronization module for Patto tasks.
//!
//! This module provides functionality to sync Patto task deadlines
//! to Google Calendar events.

pub mod auth;
pub mod config;
pub mod event_mapper;
pub mod state;
pub mod sync;

pub use auth::*;
pub use config::*;
pub use event_mapper::*;
pub use state::*;
pub use sync::*;
