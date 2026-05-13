use axum::{
    Json, Router,
    extract::State,
    response::sse::{Event, Sse},
    routing::post,
};
use futures::stream::{Stream, StreamExt};
use infra::middleware::AuthUser;
use services::AiService;
use std::{convert::Infallible, sync::Arc};

pub fn routes(ai_service: Arc<AiService>) -> Router {
    Router::new()
        .route("/Ai/complete", post(complete))
        .with_state(ai_service)
}

async fn complete(
    _auth: AuthUser,
    State(svc): State<Arc<AiService>>,
    Json(body): Json<serde_json::Value>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, common::AppError> {
    let text = body["text"].as_str().unwrap_or("").to_string();
    let mode = body["mode"].as_str().unwrap_or("explain").to_string();

    if text.len() > 5000 {
        return Err(common::AppError::ai_request_too_long());
    }
    if text.len() < 2 {
        return Err(common::AppError::invalid_data("Text too short"));
    }

    let token = svc
        .openai_token()
        .ok_or_else(|| common::AppError::Internal("OpenAI not configured".into()))?
        .to_string();

    let stream = stream_text(token, text, mode).await?;
    Ok(Sse::new(stream))
}

async fn stream_text(
    token: String,
    text: String,
    mode: String,
) -> Result<impl Stream<Item = Result<Event, Infallible>>, common::AppError> {
    let system_prompt = match mode.as_str() {
        "translate" => "You are a translator. Translate the given text to English.",
        _ => "Explain the following text in simple terms. Be concise.",
    };

    let body = serde_json::json!({
        "model": "gpt-3.5-turbo",
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": text}
        ],
        "stream": true,
        "temperature": 0.7,
        "max_tokens": 500
    });

    let client = reqwest::Client::new();
    let resp = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {token}"))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| common::AppError::Internal(format!("OpenAI request failed: {e}")))?;

    let byte_stream = resp.bytes_stream();
    let event_stream = byte_stream.map(|chunk: Result<bytes::Bytes, reqwest::Error>| {
        let bytes = chunk.unwrap_or_default();
        let line = String::from_utf8_lossy(&bytes);

        // OpenAI SSE format: "data: {...}\n\n"
        let content = line
            .lines()
            .filter(|l| l.starts_with("data: ") && !l.contains("[DONE]"))
            .filter_map(|l| {
                let json_str = l.strip_prefix("data: ").unwrap_or("");
                serde_json::from_str::<serde_json::Value>(json_str).ok()
            })
            .filter_map(|v| {
                v["choices"][0]["delta"]["content"]
                    .as_str()
                    .map(|s| s.to_string())
            })
            .collect::<Vec<_>>()
            .join("");

        if content.is_empty() {
            Ok(Event::default().comment(""))
        } else {
            Ok(Event::default().data(content))
        }
    });

    Ok(event_stream)
}
