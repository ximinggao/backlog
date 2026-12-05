use auth_dal::users::{schema::TrimmedUser, transactions::get::GetByUniqueId};
use glue::errors::NanoServiceError;

pub async fn get_by_unique_id<T: GetByUniqueId>(
    id: String,
) -> Result<TrimmedUser, NanoServiceError> {
    let user = T::get_by_unique_id(id).await?;
    Ok(user.into())
}
