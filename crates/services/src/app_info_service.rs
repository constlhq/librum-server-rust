pub struct AppInfoService;

impl AppInfoService {
    pub fn new() -> Self {
        Self
    }

    pub fn health(&self) -> &'static str {
        "Librum-Server is not a web application, so it's not supposed to have a main page. This page is just for health-status checking."
    }

    /// Fetches the latest Librum client version from GitHub.
    /// Matches the original C# implementation:
    /// - GET /repos/Librum-Reader/Librum/releases (list, not /latest)
    /// - Takes `.First().name` from the JSON array
    /// - Removes first 2 characters ("v.") from the version string
    /// - Returns "0" on any failure
    pub async fn latest_version(&self) -> String {
        let client = reqwest::Client::new();
        let resp = match client
            .get("https://api.github.com/repos/Librum-Reader/Librum/releases")
            .header("User-Agent", "Librum/1.0.0")
            .send()
            .await
        {
            Ok(r) => r,
            Err(_) => return "0".to_string(),
        };

        let body = match resp.text().await {
            Ok(b) => b,
            Err(_) => return "0".to_string(),
        };

        let json_list: Vec<serde_json::Value> = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(_) => return "0".to_string(),
        };

        let name = match json_list.first().and_then(|v| v["name"].as_str()) {
            Some(n) => n,
            None => return "0".to_string(),
        };

        // Original: name[2..] — removes "v." prefix (exactly 2 chars)
        if name.len() > 2 {
            name[2..].to_string()
        } else {
            name.to_string()
        }
    }
}
