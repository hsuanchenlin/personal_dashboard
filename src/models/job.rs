use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum JobStatus {
    Applied,
    Interviewing,
    Offer,
    Rejected,
}

impl JobStatus {
    pub fn label(&self) -> &'static str {
        match self {
            JobStatus::Applied => "Applied",
            JobStatus::Interviewing => "Interviewing",
            JobStatus::Offer => "Offer",
            JobStatus::Rejected => "Rejected",
        }
    }

    pub fn css_class(&self) -> &'static str {
        match self {
            JobStatus::Applied => "status-applied",
            JobStatus::Interviewing => "status-interviewing",
            JobStatus::Offer => "status-offer",
            JobStatus::Rejected => "status-rejected",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobListing {
    pub id: u32,
    pub company: String,
    pub title: String,
    pub location: String,
    pub status: JobStatus,
    pub applied_date: String,
}
