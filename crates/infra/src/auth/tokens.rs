use rand::Rng;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    ConfirmEmail,
    ResetPassword,
}

impl TokenType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenType::ConfirmEmail => "confirm_email",
            TokenType::ResetPassword => "reset_password",
        }
    }
}

/// Generate a random 32-byte hex token for email confirmation / password reset.
pub fn generate_token() -> String {
    let mut rng = rand::thread_rng();
    let bytes: [u8; 32] = rng.r#gen();
    hex::encode(&bytes)
}

// Simple hex encoder (avoids adding hex crate dependency)
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
