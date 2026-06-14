//! # rustpulse-core
//!
//! Shared domain types and pure logic for RustPulse. This crate is
//! deliberately small and dependency-light: it holds the database entity
//! structs, the JSON DTOs returned by the API, and the deterministic
//! scoring / status functions (which are unit tested here).
//!
//! Keeping the *logic* (trending score, security status) separate from the
//! web and SQL layers means it can be tested in isolation and reused by the
//! API, the worker, and any future ingestion job.

pub mod db;
pub mod dto;
pub mod error;
pub mod models;
pub mod scoring;
pub mod security;

pub use error::{Error, Result};
