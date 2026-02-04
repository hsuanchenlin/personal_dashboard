use crate::models::{job::JobListing, mail::MailSummary, news::NewsArticle, stock::PortfolioSummary};

pub trait MailProvider {
    fn get_mail_summary(&self) -> MailSummary;
}

pub trait JobProvider {
    fn get_job_listings(&self) -> Vec<JobListing>;
}

pub trait NewsProvider {
    fn get_news_feed(&self) -> Vec<NewsArticle>;
}

pub trait StockProvider {
    fn get_portfolio(&self) -> PortfolioSummary;
}
