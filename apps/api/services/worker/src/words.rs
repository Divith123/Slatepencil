//! The institution's words, as the mail names things.

use domain_institution::vocabulary::{Terms, say};
use domain_operations::mail::Words;

/// What `terms` call the six things a message names.
///
/// The vocabulary ported to `domain-institution` carries nouns and labels, not the names of
/// modules. The timetable's name is the one module name the mail uses, and the legacy gives it a
/// word of its own only to a training provider ("Sessions"); everyone else says "Timetable".
///
/// ```
/// use domain_institution::vocabulary::Terms;
/// use worker::words::words_of;
///
/// let words = words_of(&Terms::default(), "school");
/// assert_eq!(words.institution_one, "School");
/// assert_eq!(words.parent_many, "Parents");
/// assert_eq!(words_of(&Terms::default(), "training").timetable, "Sessions");
/// ```
#[must_use]
pub fn words_of(terms: &Terms, institution_type: &str) -> Words {
    Words {
        institution_one: say("{Institution}", terms),
        guardian_one: say("{Guardian}", terms),
        parent_many: say("{Parent.many}", terms),
        notice_one: say("{Notice}", terms),
        notice_many: say("{Notice.many}", terms),
        timetable: if institution_type == "training" {
            "Sessions"
        } else {
            "Timetable"
        }
        .to_owned(),
    }
}
