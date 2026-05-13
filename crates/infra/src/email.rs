use async_trait::async_trait;
use common::AppConfig;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor, message::Mailbox,
    transport::smtp::authentication::Credentials,
};

#[async_trait]
pub trait EmailSender: Send + Sync {
    async fn send_confirmation(&self, to: &str, token: &str) -> Result<(), String>;
    async fn send_password_reset(&self, to: &str, token: &str) -> Result<(), String>;
}

/// SMTP email sender. Silently succeeds if SMTP is not configured.
pub struct SmtpSender {
    transport: Option<AsyncSmtpTransport<Tokio1Executor>>,
    from: Option<Mailbox>,
}

impl SmtpSender {
    pub fn new(cfg: &AppConfig) -> Self {
        let (transport, from) = match (
            &cfg.smtp_endpoint,
            &cfg.smtp_username,
            &cfg.smtp_password,
            &cfg.smtp_mail_from,
        ) {
            (Some(endpoint), Some(user), Some(pass), Some(from)) => {
                let from_mb: Mailbox = match from.parse() {
                    Ok(mb) => mb,
                    Err(e) => {
                        tracing::warn!("Invalid SMTP mail from: {e}");
                        return Self {
                            transport: None,
                            from: None,
                        };
                    }
                };
                let creds = Credentials::new(user.clone(), pass.clone());
                let t = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(endpoint.as_str())
                    .credentials(creds)
                    .build();
                (Some(t), Some(from_mb))
            }
            _ => {
                tracing::info!("SMTP not configured — email sending disabled");
                (None, None)
            }
        };
        Self { transport, from }
    }
}

#[async_trait]
impl EmailSender for SmtpSender {
    async fn send_confirmation(&self, to: &str, token: &str) -> Result<(), String> {
        let body = format!(
            "Please confirm your email by clicking the link below:\n\n\
             https://yourapi.com/authentication/confirmEmail?email={to}&token={token}"
        );
        self.send_email(to, "Confirm your email — Librum", &body)
            .await
    }

    async fn send_password_reset(&self, to: &str, token: &str) -> Result<(), String> {
        let body = format!(
            "Use the following token to reset your password: {token}\n\n\
             This token will expire in 1 hour."
        );
        self.send_email(to, "Reset your password — Librum", &body)
            .await
    }
}

impl SmtpSender {
    async fn send_email(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        let transport: &AsyncSmtpTransport<Tokio1Executor> = match &self.transport {
            Some(t) => t,
            None => return Ok(()),
        };
        let from: &Mailbox = match &self.from {
            Some(f) => f,
            None => return Ok(()),
        };
        let to_mb: Mailbox = to
            .parse()
            .map_err(|_e: lettre::address::AddressError| "invalid email".to_string())?;
        let msg = Message::builder()
            .from(from.clone())
            .to(to_mb)
            .subject(subject)
            .body(body.to_string())
            .map_err(|_e: lettre::error::Error| "failed to build message".to_string())?;
        let resp = transport.send(msg).await;
        match resp {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("failed to send: {e}")),
        }
    }
}
