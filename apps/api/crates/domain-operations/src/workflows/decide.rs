//! Who may decide the step a request is at.

use super::RouteStep;

/// The person deciding.
#[derive(Debug, Clone, Copy)]
pub struct Decider<'a> {
    /// Their membership.
    pub member_id: &'a str,
    /// The role they hold.
    pub role: &'a str,
}

/// Everything the rule reads.
#[derive(Debug, Clone, Copy)]
pub struct DecideInput<'a> {
    /// The person deciding.
    pub member: Decider<'a>,
    /// The step the request is at.
    pub step: &'a RouteStep,
    /// The role its route escalates to.
    pub escalate_role: Option<&'a str>,
    /// The person its route escalates to.
    pub escalate_member_id: Option<&'a str>,
    /// How many times this step has been escalated.
    pub escalations: i32,
    /// People this step was handed to.
    pub handed_to: &'a [String],
    /// Whoever made the request.
    pub requester_id: Option<&'a str>,
    /// Members who approved an earlier step of the same request.
    pub earlier_approvers: &'a [String],
}

/// Whether a member may decide the step a case is at. The person who made the request never may,
/// nor anyone who approved an earlier step of it. Beyond those the step names, a case that was
/// escalated can be decided by whoever it was escalated to, and a step can be handed to a person.
///
/// ```
/// use domain_operations::workflows::{DecideInput, Decider, RouteStep, may_decide_step};
///
/// let step = RouteStep { name: "Head".into(), roles: vec!["admin".into()], member_ids: vec![] };
/// let input = DecideInput {
///     member: Decider { member_id: "m1", role: "admin" },
///     step: &step, escalate_role: None, escalate_member_id: None, escalations: 0,
///     handed_to: &[], requester_id: Some("m2"), earlier_approvers: &[],
/// };
/// assert!(may_decide_step(&input));
/// assert!(!may_decide_step(&DecideInput { requester_id: Some("m1"), ..input }));
/// ```
#[must_use]
pub fn may_decide_step(input: &DecideInput<'_>) -> bool {
    let member = input.member;
    if input.requester_id == Some(member.member_id) {
        return false;
    }
    if input
        .earlier_approvers
        .iter()
        .any(|a| a == member.member_id)
    {
        return false;
    }
    let named = input.step.roles.iter().any(|r| r == member.role)
        || input.step.member_ids.iter().any(|m| m == member.member_id)
        || input.handed_to.iter().any(|m| m == member.member_id);
    let escalated_to = input.escalations > 0
        && (input.escalate_role == Some(member.role)
            || input.escalate_member_id == Some(member.member_id));
    named || escalated_to
}
