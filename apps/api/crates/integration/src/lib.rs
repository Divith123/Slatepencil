//! Adapters to the outside world.
//!
//! Today: outbound webhooks. An event becomes one delivery per subscribed endpoint
//! ([`webhooks::fan_out`]); deliveries are sent signed, to addresses that pass the address guard,
//! and retried with growing delays ([`webhooks::run_due`]); an endpoint that keeps failing, or that
//! says it is gone, is paused and its owner told ([`webhooks::PAUSED_TOPIC`]).
//!
//! Also here: outbound mail ([`mail`]), behind a trait, with a driver that sends nothing and one
//! that posts to Resend.
//!
//! Nothing here runs inside a request: a business transaction only writes to the outbox.

#![forbid(unsafe_code)]

pub mod mail;
pub mod push;
pub mod webhooks;
