use crate::models::mail::MailSummary;
use leptos::prelude::*;

#[server(GetMailSummary)]
pub async fn get_mail_summary() -> Result<MailSummary, ServerFnError> {
    let use_real = std::env::var("USE_REAL_APIS")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if use_real {
        match crate::providers::gmail::fetch_mail_summary().await {
            Ok(summary) => Ok(summary),
            Err(e) => {
                eprintln!("Gmail API error, falling back to mock: {e}");
                use crate::providers::{mock::MockDataProvider, traits::MailProvider};
                Ok(MockDataProvider.get_mail_summary())
            }
        }
    } else {
        use crate::providers::{mock::MockDataProvider, traits::MailProvider};
        Ok(MockDataProvider.get_mail_summary())
    }
}
