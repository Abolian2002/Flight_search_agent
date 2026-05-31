use std::{env, net::SocketAddr};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server_addr: SocketAddr,
    pub frontend_origin: String,
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: String,
    pub rapidapi_key: Option<String>,
    pub rapidapi_host: String,
    pub rapidapi_flights_url: String,
    pub tavily_api_key: Option<String>,
    pub demo_mode: bool,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let server_addr = env::var("SERVER_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:8080".to_string())
            .parse()?;

        Ok(Self {
            server_addr,
            frontend_origin: env::var("FRONTEND_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
            openai_api_key: env::var("OPENAI_API_KEY").ok().filter(|v| !v.is_empty()),
            openai_base_url: env::var("OPENAI_BASE_URL").ok().filter(|v| !v.is_empty()),
            openai_model: env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string()),
            rapidapi_key: env::var("RAPIDAPI_KEY").ok().filter(|v| !v.is_empty()),
            rapidapi_host: env::var("RAPIDAPI_HOST")
                .unwrap_or_else(|_| "tripadvisor16.p.rapidapi.com".to_string()),
            rapidapi_flights_url: env::var("RAPIDAPI_FLIGHTS_URL").unwrap_or_else(|_| {
                "https://tripadvisor16.p.rapidapi.com/api/v1/flights/searchFlights".to_string()
            }),
            tavily_api_key: env::var("TAVILY_API_KEY").ok().filter(|v| !v.is_empty()),
            demo_mode: env::var("DEMO_MODE")
                .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
                .unwrap_or(true),
        })
    }
}
