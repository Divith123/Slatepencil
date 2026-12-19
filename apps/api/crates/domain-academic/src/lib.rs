//! Rules for the academic side of an institution: classes, sections, academic years, the calendar,
//! attendance, homework, curriculum, timetables and the year rollover. Exams, the question bank and
//! report cards are here too.

#![forbid(unsafe_code)]

pub mod attendance;
pub mod calendar;
pub mod classes;
pub mod curriculum;
pub mod exams;
pub mod homework;
pub mod questions;
pub mod report_cards;
pub mod rollover;
pub mod timetable;
pub mod years;
