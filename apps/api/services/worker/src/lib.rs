//! The worker process: everything that must happen because something was committed, and must not
//! happen inside the request that committed it.
//!
//! - [`consumers`] takes each announced event that asks for mail, file removal or a count, once
//!   however often the outbox delivers it.
//! - [`handlers::FanOut`] turns an announced event into one webhook delivery per subscribed endpoint.
//! - [`deliver`] sends the deliveries that are due, signed, to addresses that pass the guard
//!   (the port of the legacy `DeliveryDispatcher`).
//! - [`metrics`] publishes queue depth and age for the operator.
//!
//! Forgetting old rows (deliveries, delivered events, expired keys and answers) is not done here:
//! the `maintenance` service owns it, so that one process at a time does it.

#![forbid(unsafe_code)]

pub mod config;
pub mod consumers;
pub mod deliver;
pub mod handlers;
pub mod metrics;
pub mod storage;
pub mod words;
