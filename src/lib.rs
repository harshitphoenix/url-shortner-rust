//! Crate root. Wires the public modules together.
//!
//! Architecture (clean, layered):
//!   api      → HTTP layer (handlers, DTOs, routing)
//!   service  → business logic (validation, code generation)
//!   repository → storage abstraction + concrete in-memory impl
//!   domain   → core types
//!   error    → unified error + HTTP mapping
//!   config   → runtime configuration

pub mod api;
pub mod config;
pub mod domain;
pub mod error;
pub mod repository;
pub mod service;
