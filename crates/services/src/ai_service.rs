pub struct AiService {
    openai_token: Option<String>,
    #[allow(dead_code)]
    deepl_token: Option<String>,
}

impl AiService {
    pub fn new(openai_token: Option<String>, deepl_token: Option<String>) -> Self {
        Self {
            openai_token,
            deepl_token,
        }
    }

    pub fn has_openai(&self) -> bool {
        self.openai_token.is_some()
    }

    pub fn openai_token(&self) -> Option<&str> {
        self.openai_token.as_deref()
    }
}
