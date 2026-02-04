use crate::models::{
    job::{JobListing, JobStatus},
    mail::{Email, MailSummary},
    news::NewsArticle,
    stock::{PortfolioSummary, StockHolding},
};
use crate::providers::traits::*;

pub struct MockDataProvider;

impl MailProvider for MockDataProvider {
    fn get_mail_summary(&self) -> MailSummary {
        let emails = vec![
            Email {
                id: 1,
                from: "GitHub <notifications@github.com>".into(),
                subject: "[rust-lang/rust] Fix ICE in trait solver (#128394)".into(),
                preview: "dependabot[bot] opened a pull request in...".into(),
                timestamp: "2026-02-04 09:15".into(),
                read: false,
            },
            Email {
                id: 2,
                from: "AWS Alerts <no-reply@aws.amazon.com>".into(),
                subject: "CloudWatch Alarm: prod-api-latency".into(),
                preview: "ALARM: Average latency exceeded 200ms threshold...".into(),
                timestamp: "2026-02-04 08:42".into(),
                read: false,
            },
            Email {
                id: 3,
                from: "Sarah Chen <sarah.chen@techcorp.io>".into(),
                subject: "Re: Senior Rust Engineer - Interview Schedule".into(),
                preview: "Hi! We'd love to schedule your technical interview for...".into(),
                timestamp: "2026-02-04 07:30".into(),
                read: false,
            },
            Email {
                id: 4,
                from: "This Week in Rust <noreply@this-week-in-rust.org>".into(),
                subject: "This Week in Rust 583".into(),
                preview: "Hello and welcome to another issue of This Week in Rust!".into(),
                timestamp: "2026-02-03 18:00".into(),
                read: true,
            },
            Email {
                id: 5,
                from: "GitHub <notifications@github.com>".into(),
                subject: "[tokio-rs/axum] Release v0.8.2 published".into(),
                preview: "A new release has been published for axum...".into(),
                timestamp: "2026-02-03 14:20".into(),
                read: true,
            },
            Email {
                id: 6,
                from: "LinkedIn <messages-noreply@linkedin.com>".into(),
                subject: "3 new messages from recruiters".into(),
                preview: "You have new InMail messages waiting...".into(),
                timestamp: "2026-02-03 11:05".into(),
                read: true,
            },
            Email {
                id: 7,
                from: "Stripe <notifications@stripe.com>".into(),
                subject: "Your January 2026 payout has been sent".into(),
                preview: "A payout of $4,250.00 has been initiated to your bank...".into(),
                timestamp: "2026-02-02 09:00".into(),
                read: true,
            },
        ];

        let unread_count = emails.iter().filter(|e| !e.read).count() as u32;
        let total_count = emails.len() as u32;

        MailSummary {
            unread_count,
            total_count,
            recent_emails: emails,
        }
    }
}

impl JobProvider for MockDataProvider {
    fn get_job_listings(&self) -> Vec<JobListing> {
        vec![
            JobListing {
                id: 1,
                company: "TechCorp".into(),
                title: "Senior Rust Engineer".into(),
                location: "Remote".into(),
                status: JobStatus::Interviewing,
                applied_date: "2026-01-20".into(),
            },
            JobListing {
                id: 2,
                company: "Cloudflare".into(),
                title: "Systems Engineer".into(),
                location: "Austin, TX".into(),
                status: JobStatus::Applied,
                applied_date: "2026-01-28".into(),
            },
            JobListing {
                id: 3,
                company: "Figma".into(),
                title: "Platform Engineer".into(),
                location: "San Francisco, CA".into(),
                status: JobStatus::Offer,
                applied_date: "2026-01-05".into(),
            },
            JobListing {
                id: 4,
                company: "Vercel".into(),
                title: "Infrastructure Engineer".into(),
                location: "Remote".into(),
                status: JobStatus::Applied,
                applied_date: "2026-01-30".into(),
            },
            JobListing {
                id: 5,
                company: "Discord".into(),
                title: "Backend Engineer - Rust".into(),
                location: "San Francisco, CA".into(),
                status: JobStatus::Rejected,
                applied_date: "2026-01-10".into(),
            },
            JobListing {
                id: 6,
                company: "Oxide Computer".into(),
                title: "Software Engineer".into(),
                location: "Remote".into(),
                status: JobStatus::Interviewing,
                applied_date: "2026-01-15".into(),
            },
            JobListing {
                id: 7,
                company: "1Password".into(),
                title: "Rust Developer".into(),
                location: "Remote".into(),
                status: JobStatus::Applied,
                applied_date: "2026-02-01".into(),
            },
        ]
    }
}

impl NewsProvider for MockDataProvider {
    fn get_news_feed(&self) -> Vec<NewsArticle> {
        vec![
            NewsArticle {
                id: 1,
                title: "Rust 1.85 stabilizes async closures and trait method dispatch".into(),
                source: "Hacker News".into(),
                url: "#".into(),
                topic: "Rust".into(),
                published: "2026-02-04 08:00".into(),
            },
            NewsArticle {
                id: 2,
                title: "WebAssembly Component Model reaches 1.0 milestone".into(),
                source: "Ars Technica".into(),
                url: "#".into(),
                topic: "WASM".into(),
                published: "2026-02-03 16:30".into(),
            },
            NewsArticle {
                id: 3,
                title: "Claude 4 sets new benchmarks in code generation tasks".into(),
                source: "Hacker News".into(),
                url: "#".into(),
                topic: "AI".into(),
                published: "2026-02-03 14:00".into(),
            },
            NewsArticle {
                id: 4,
                title: "Linux 6.13 brings major io_uring performance improvements".into(),
                source: "LWN.net".into(),
                url: "#".into(),
                topic: "Systems".into(),
                published: "2026-02-03 10:15".into(),
            },
            NewsArticle {
                id: 5,
                title: "Leptos 0.8: Full-stack Rust web framework hits stability".into(),
                source: "Hacker News".into(),
                url: "#".into(),
                topic: "Rust".into(),
                published: "2026-02-02 22:00".into(),
            },
            NewsArticle {
                id: 6,
                title: "Scaling distributed systems with CRDTs: lessons from production".into(),
                source: "InfoQ".into(),
                url: "#".into(),
                topic: "Systems".into(),
                published: "2026-02-02 11:30".into(),
            },
            NewsArticle {
                id: 7,
                title: "OpenAI releases GPT-5 with native tool use capabilities".into(),
                source: "TechCrunch".into(),
                url: "#".into(),
                topic: "AI".into(),
                published: "2026-02-01 09:00".into(),
            },
            NewsArticle {
                id: 8,
                title: "Wasmtime 28 adds shared-everything linking support".into(),
                source: "Bytecode Alliance".into(),
                url: "#".into(),
                topic: "WASM".into(),
                published: "2026-01-31 15:00".into(),
            },
            NewsArticle {
                id: 9,
                title: "Postgres 18 beta introduces native vector search".into(),
                source: "Hacker News".into(),
                url: "#".into(),
                topic: "Systems".into(),
                published: "2026-01-30 12:00".into(),
            },
            NewsArticle {
                id: 10,
                title: "The case for memory-safe languages in embedded systems".into(),
                source: "Embedded.com".into(),
                url: "#".into(),
                topic: "Rust".into(),
                published: "2026-01-29 08:45".into(),
            },
        ]
    }
}

impl StockProvider for MockDataProvider {
    fn get_portfolio(&self) -> PortfolioSummary {
        let holdings = vec![
            StockHolding {
                symbol: "AAPL".into(),
                name: "Apple Inc.".into(),
                shares: 15.0,
                price: 238.42,
                change: 3.18,
                change_percent: 1.35,
            },
            StockHolding {
                symbol: "MSFT".into(),
                name: "Microsoft Corp.".into(),
                shares: 10.0,
                price: 452.80,
                change: -2.45,
                change_percent: -0.54,
            },
            StockHolding {
                symbol: "NVDA".into(),
                name: "NVIDIA Corp.".into(),
                shares: 8.0,
                price: 892.15,
                change: 28.50,
                change_percent: 3.30,
            },
            StockHolding {
                symbol: "TSLA".into(),
                name: "Tesla Inc.".into(),
                shares: 12.0,
                price: 285.30,
                change: -8.70,
                change_percent: -2.96,
            },
            StockHolding {
                symbol: "VOO".into(),
                name: "Vanguard S&P 500 ETF".into(),
                shares: 20.0,
                price: 528.90,
                change: 4.20,
                change_percent: 0.80,
            },
        ];

        let total_value: f64 = holdings.iter().map(|h| h.shares * h.price).sum();
        let total_change: f64 = holdings.iter().map(|h| h.shares * h.change).sum();
        let total_cost: f64 = holdings
            .iter()
            .map(|h| h.shares * (h.price - h.change))
            .sum();
        let total_change_percent = (total_change / total_cost) * 100.0;

        PortfolioSummary {
            total_value,
            total_change,
            total_change_percent,
            holdings,
        }
    }
}
