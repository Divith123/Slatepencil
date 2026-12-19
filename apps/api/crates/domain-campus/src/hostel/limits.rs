//! What the hostel's text fields and numbers are limited to.

/// The longest each field may be, and the bounds of a room and a leave.
#[derive(Debug, Clone, Copy)]
pub struct HostelLimits {
    /// A building's or a person's name.
    pub name_max: usize,
    /// A building's short code.
    pub code_max: usize,
    /// A room's or a bed's label.
    pub label_max: usize,
    /// A phone number.
    pub phone_max: usize,
    /// The reason for a leave.
    pub reason_max: usize,
    /// A note.
    pub note_max: usize,
    /// Who collects a resident on leave.
    pub collected_by_max: usize,
    /// The lowest floor.
    pub floor_min: i64,
    /// The highest floor.
    pub floor_max: i64,
    /// Beds that can be made together when a room is added.
    pub beds_per_room_max: i64,
    /// The longest leave that can be asked for in one go.
    pub leave_max_nights: i64,
}

/// The limits the hostel keeps to.
pub const HOSTEL_LIMITS: HostelLimits = HostelLimits {
    name_max: 80,
    code_max: 12,
    label_max: 20,
    phone_max: 40,
    reason_max: 300,
    note_max: 300,
    collected_by_max: 120,
    floor_min: -5,
    floor_max: 99,
    beds_per_room_max: 20,
    leave_max_nights: 90,
};
