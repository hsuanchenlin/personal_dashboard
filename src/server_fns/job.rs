use crate::models::job::JobListing;
use leptos::prelude::*;

#[server(GetJobListings)]
pub async fn get_job_listings() -> Result<Vec<JobListing>, ServerFnError> {
    use crate::providers::{mock::MockDataProvider, traits::JobProvider};
    let provider = MockDataProvider;
    Ok(provider.get_job_listings())
}
