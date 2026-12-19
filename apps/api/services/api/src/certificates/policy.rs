//! The permissions the certificate routes ask for. `certificates.view` reads and prints the
//! register, `certificates.edit` prepares drafts and replacements, `certificates.delete` throws a
//! draft away; issuing and revoking sign for the institution, which is `settings.signing`. Templates
//! are read by those who read the register and written by those who run the institution.

use crate::extract::access::Policy;

/// `certificates.view`: the register.
pub(super) struct CertificatesView;
impl Policy for CertificatesView {
    const ANY_OF: &'static [&'static str] = &["certificates.view"];
}

/// `certificates.edit`: preparing drafts and replacements.
pub(super) struct CertificatesEdit;
impl Policy for CertificatesEdit {
    const ANY_OF: &'static [&'static str] = &["certificates.edit"];
}

/// `certificates.delete`: throwing a draft away.
pub(super) struct CertificatesDelete;
impl Policy for CertificatesDelete {
    const ANY_OF: &'static [&'static str] = &["certificates.delete"];
}

/// `settings.signing`: signing for the institution, by issuing and revoking.
pub(super) struct SettingsSigning;
impl Policy for SettingsSigning {
    const ANY_OF: &'static [&'static str] = &["settings.signing"];
}

/// `settings.workspace`: writing templates.
pub(super) struct SettingsWorkspace;
impl Policy for SettingsWorkspace {
    const ANY_OF: &'static [&'static str] = &["settings.workspace"];
}

/// Reading templates, to prepare from them: the register's readers and those who write them.
pub(super) struct TemplatesView;
impl Policy for TemplatesView {
    const ANY_OF: &'static [&'static str] = &["certificates.view", "settings.workspace"];
}
