use crate::models::mail::{Email, MailSummary};

pub async fn fetch_mail_summary() -> Result<MailSummary, String> {
    let email =
        std::env::var("GMAIL_ADDRESS").map_err(|_| "GMAIL_ADDRESS not set".to_string())?;
    let password =
        std::env::var("GMAIL_APP_PASSWORD").map_err(|_| "GMAIL_APP_PASSWORD not set".to_string())?;

    tokio::task::spawn_blocking(move || fetch_mail_imap(&email, &password))
        .await
        .map_err(|e| format!("Task join error: {e}"))?
}

fn fetch_mail_imap(email: &str, password: &str) -> Result<MailSummary, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| format!("TLS error: {e}"))?;
    let client = imap::connect(("imap.gmail.com", 993), "imap.gmail.com", &tls)
        .map_err(|e| format!("IMAP connect error: {e}"))?;
    let mut session = client
        .login(email, password)
        .map_err(|e| format!("IMAP login error: {}", e.0))?;

    let mailbox = session
        .select("INBOX")
        .map_err(|e| format!("Select INBOX error: {e}"))?;
    let exists = mailbox.exists;

    if exists == 0 {
        session.logout().ok();
        return Ok(MailSummary {
            unread_count: 0,
            total_count: 0,
            recent_emails: vec![],
        });
    }

    let unseen = session
        .search("UNSEEN")
        .map_err(|e| format!("Search UNSEEN error: {e}"))?;
    let unread_count = unseen.len() as u32;

    let start = if exists > 10 { exists - 9 } else { 1 };
    let set = format!("{start}:{exists}");
    let fetches = session
        .fetch(&set, "(ENVELOPE FLAGS BODY.PEEK[TEXT]<0.300>)")
        .map_err(|e| format!("Fetch error: {e}"))?;

    let mut emails = Vec::new();
    for (i, fetch) in fetches.iter().enumerate() {
        let envelope = match fetch.envelope() {
            Some(env) => env,
            None => continue,
        };

        let subject = envelope
            .subject
            .as_ref()
            .and_then(|s| std::str::from_utf8(s).ok())
            .unwrap_or("")
            .to_string();

        let from = envelope
            .from
            .as_ref()
            .and_then(|addrs| addrs.first())
            .map(|addr| {
                let name = addr
                    .name
                    .as_ref()
                    .and_then(|n| std::str::from_utf8(n).ok())
                    .unwrap_or("");
                let mailbox = addr
                    .mailbox
                    .as_ref()
                    .and_then(|m| std::str::from_utf8(m).ok())
                    .unwrap_or("");
                let host = addr
                    .host
                    .as_ref()
                    .and_then(|h| std::str::from_utf8(h).ok())
                    .unwrap_or("");
                if name.is_empty() {
                    format!("{mailbox}@{host}")
                } else {
                    format!("{name} <{mailbox}@{host}>")
                }
            })
            .unwrap_or_default();

        let date_str = envelope
            .date
            .as_ref()
            .and_then(|d| std::str::from_utf8(d).ok())
            .unwrap_or("");
        let timestamp = chrono::DateTime::parse_from_rfc2822(date_str)
            .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|_| date_str.to_string());

        let read = fetch
            .flags()
            .iter()
            .any(|f| matches!(f, imap::types::Flag::Seen));

        let preview = fetch
            .text()
            .and_then(|t| std::str::from_utf8(t).ok())
            .map(|s| s.split_whitespace().take(30).collect::<Vec<_>>().join(" "))
            .unwrap_or_default();

        emails.push(Email {
            id: (i + 1) as u32,
            from,
            subject,
            preview,
            timestamp,
            read,
        });
    }

    emails.reverse();
    let total_count = emails.len() as u32;

    session.logout().ok();

    Ok(MailSummary {
        unread_count,
        total_count,
        recent_emails: emails,
    })
}
