//! The permissions the payroll office asks for.

use crate::extract::access::Policy;

/// `payroll.view`: reading the leave, time, salaries, runs and claims of the whole staff.
pub(super) struct PayrollView;
impl Policy for PayrollView {
    const ANY_OF: &'static [&'static str] = &["payroll.view"];
}

/// `payroll.edit`: changing any of them.
pub(super) struct PayrollEdit;
impl Policy for PayrollEdit {
    const ANY_OF: &'static [&'static str] = &["payroll.edit"];
}

/// `payroll.delete`: deleting a draft pay run.
pub(super) struct PayrollDelete;
impl Policy for PayrollDelete {
    const ANY_OF: &'static [&'static str] = &["payroll.delete"];
}
