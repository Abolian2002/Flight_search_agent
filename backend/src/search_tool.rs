use rig::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Deserialize, Serialize)]
pub struct SearchArgs {
    pub query: String,
}

#[derive(Clone)]
pub struct WebSearchTool {
    api_key: Option<String>,
    http: reqwest::Client,
}

impl WebSearchTool {
    pub fn new(api_key: Option<String>) -> Self {
        Self {
            api_key,
            http: reqwest::Client::new(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    #[error("Search API error: {0}")]
    Api(String),
}

impl Tool for WebSearchTool {
    const NAME: &'static str = "web_search";
    type Args = SearchArgs;
    type Error = SearchError;
    type Output = String;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Search the web for real-time travel information, visa policies, local weather, and destination attractions.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "The search query, e.g. 'Singapore visa requirements for Chinese citizens'" }
                },
                "required": ["query"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let api_key = match &self.api_key {
            Some(key) => key,
            None => {
                return Ok(format!(
                    "【演示模式】Web Search 正在运行。查询内容：\"{}\"。\n（提示：在 .env 中配置 TAVILY_API_KEY 后可以获取真实网页搜索结果。当前返回默认签证提示：前往新加坡、日本、纽约等常见旅游目的地，请确保您的护照有效期在6个月以上并检查相应的电子签/免签政策。）",
                    args.query
                ));
            }
        };

        // Call Tavily Search API
        let response = self.http.post("https://api.tavily.com/search")
            .json(&json!({
                "api_key": api_key,
                "query": args.query,
                "search_depth": "basic",
                "include_answer": true,
                "max_results": 3
            }))
            .send()
            .await
            .map_err(|e| SearchError::Api(e.to_string()))?;

        if !response.status().is_success() {
            let err_text = response.text().await.unwrap_or_default();
            return Err(SearchError::Api(format!("Tavily returned error status: {}", err_text)));
        }

        let json_resp = response.json::<serde_json::Value>()
            .await
            .map_err(|e| SearchError::Api(e.to_string()))?;

        // Extract answer or results
        if let Some(answer) = json_resp.get("answer").and_then(|a| a.as_str()) {
            if !answer.is_empty() {
                return Ok(answer.to_string());
            }
        }

        // Fallback: concatenate snippets
        let mut results_summary = String::new();
        if let Some(results) = json_resp.get("results").and_then(|r| r.as_array()) {
            for (i, r) in results.iter().take(3).enumerate() {
                let title = r.get("title").and_then(|t| t.as_str()).unwrap_or("Untitled");
                let content = r.get("content").and_then(|c| c.as_str()).unwrap_or("");
                results_summary.push_str(&format!("[{}] {}: {}\n\n", i + 1, title, content));
            }
        }

        if results_summary.is_empty() {
            Ok("No search results found.".to_string())
        } else {
            Ok(results_summary)
        }
    }
}
