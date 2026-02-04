use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Email {
    pub id: u32,
    pub from: String,
    pub subject: String,
    pub preview: String,
    pub timestamp: String,
    pub read: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MailSummary {
    pub unread_count: u32,
    pub total_count: u32,
    pub recent_emails: Vec<Email>,
}
