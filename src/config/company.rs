use laravel::config::Section;
use serde::Serialize;

/// The company data the website shows, as eraCms PHP `app` in `config/eraCms/website/option.php`. What is unset is not
/// shown.
#[derive(Clone, Section, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Company {
    #[env("ERACMS_COMPANY_LEGAL_NAME")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_name: Option<String>,
    #[env("ERACMS_COMPANY_ADDRESS")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[env("ERACMS_COMPANY_LOCALITY")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
    #[env("ERACMS_COMPANY_VAT")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat: Option<String>,
    #[env("ERACMS_COMPANY_PHONE")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[env("ERACMS_COMPANY_FAX")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fax: Option<String>,
    #[env("ERACMS_CONTACT_EMAIL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}
