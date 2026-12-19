//! Which list a request names.

use api_contract::ApiError;

use super::dataset::Dataset;

/// The list an address names (`ExportDatasetParam`: `@IsIn(EXPORT_DATASETS, { message })`).
///
/// # Errors
///
/// "Choose a list to download."
pub fn dataset_param(id: &str) -> Result<Dataset, ApiError> {
    Dataset::from_id(id).ok_or_else(|| ApiError::invalid("Choose a list to download."))
}
