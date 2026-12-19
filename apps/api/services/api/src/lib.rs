//! The Slatepencil HTTP API.
//!
//! A request passes four gates before it touches data, in this order:
//!
//! 1. the body limit, the timeout and the panic catcher ([`app`]);
//! 2. a signed session cookie that the sign-in library issued ([`extract::access`]);
//! 3. the caller's membership, which fixes the workspace: **tenant, actor and role come from the
//!    verified session and the membership row, never from the request body or a client id**;
//! 4. the route's permission, checked by `authz`.
//!
//! Handlers then run in a transaction bound to that workspace ([`persistence::tenant`]).
//!
//! Sign-in itself (passwords, one-time codes, passkeys, SSO) stays with the existing library for
//! now: this API recognises the session it issued and issues none of its own.

#![forbid(unsafe_code)]

pub mod academic;
pub mod accounting;
pub mod admissions;
pub mod ai;
pub mod app;
pub mod attendance;
pub mod auth;
pub mod bulk;
pub mod calendar;
pub mod canteen;
pub mod cards;
pub mod certificates;
pub mod classes;
pub mod config;
pub mod curriculum;
pub mod data_records;
pub mod email;
pub mod error;
pub mod events;
pub mod exams;
pub mod extract;
pub mod fees;
pub mod forms;
pub mod gate;
pub mod homework;
pub mod hostel;
pub mod http;
pub mod integrations;
pub mod ledger;
pub mod library;
pub mod limit;
pub mod messages;
pub mod notices;
pub mod onboarding;
pub mod openapi;
pub mod payroll;
pub mod portal;
pub mod profile;
pub mod questions;
pub mod records;
pub mod reference;
pub mod report_cards;
pub mod requests;
pub mod rollover;
pub mod routes;
pub mod scholarships;
pub mod search;
pub mod security;
pub mod shared;
pub mod staff;
pub mod state;
pub mod storage;
pub mod students;
pub mod sync;
pub mod timetable;
pub mod transport;
pub mod web;
pub mod workflows;
pub mod workspace;
