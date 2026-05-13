use serde::Deserialize;

/// The client sends RFC 6902 JSON Patch arrays like:
/// `[{ "op": "replace", "path": "name", "value": "NewName" }]`
#[derive(Debug, Deserialize)]
pub struct JsonPatchOp {
    pub op: String,
    pub path: String,
    pub value: serde_json::Value,
}

pub type UserPatchRequest = Vec<JsonPatchOp>;

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    /// Note: the client sends `"Input"` (capital I), not `"input"`.
    #[serde(rename = "Input")]
    pub input: String,
}
