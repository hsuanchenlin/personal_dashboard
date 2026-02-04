use crate::models::mail::MailSummary;
use leptos::prelude::*;

#[server(GetMailSummary)]
pub async fn get_mail_summary() -> Result<MailSummary, ServerFnError> {
    use crate::providers::{mock::MockDataProvider, traits::MailProvider};
    let provider = MockDataProvider;
    Ok(provider.get_mail_summary())
}
