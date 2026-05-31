use std::sync::Arc;

use rig::{
    client::CompletionClient,
    completion::Prompt,
    providers::openai,
};

use crate::{
    config::AppConfig,
    error::AppError,
    flight_api::{FlightSearchClient, FlightSearchTool},
    models::{ChatRequest, ChatResponse},
    search_tool::WebSearchTool,
};

const PREAMBLE: &str = r#"You are a precise flight search and travel assistant.
Use the search_flights tool whenever the user asks for flight options, fares, cheapest flights, or departure choices.
Use the web_search tool to query real-time travel information, visa policies, local weather forecasts, or attraction guides at destinations.
Ask for missing origin or destination airport codes if they are not clear.
When flight results are available, summarize the cheapest and best tradeoff options in concise Chinese unless the user writes in another language.
Mention that demo results are placeholders if the provider is demo."#;

pub async fn run_agent(
    config: Arc<AppConfig>,
    flights: FlightSearchClient,
    request: ChatRequest,
) -> Result<ChatResponse, AppError> {
    if request.message.trim().is_empty() {
        return Err(AppError::BadRequest("message cannot be empty".to_string()));
    }

    if config.demo_mode {
        return Ok(ChatResponse {
            answer: demo_answer(&request.message),
            mode: "demo".to_string(),
        });
    }

    let api_key = config
        .openai_api_key
        .as_deref()
        .ok_or(AppError::MissingOpenAiKey)?;

    let mut builder = openai::Client::builder().api_key(api_key);
    if let Some(base_url) = &config.openai_base_url {
        builder = builder.base_url(base_url);
    }
    let client = builder.build().map_err(|e| AppError::Agent(e.to_string()))?;
    let completions_client = client.completions_api();
    let agent = completions_client
        .agent(config.openai_model.clone())
        .preamble(PREAMBLE)
        .tool(FlightSearchTool::new(flights))
        .tool(WebSearchTool::new(config.tavily_api_key.clone()))
        .max_tokens(900)
        .build();

    let prompt_string = build_prompt_with_context(&request);
    let answer = agent
        .prompt(prompt_string)
        .await
        .map_err(|e| AppError::Agent(e.to_string()))?;

    Ok(ChatResponse {
        answer,
        mode: "agent".to_string(),
    })
}

fn build_prompt_with_context(request: &ChatRequest) -> String {
    let mut context = String::new();
    
    // Add User query
    context.push_str("[USER QUERY]\n");
    context.push_str(&request.message);
    context.push_str("\n\n");
    
    // Check if we have panel context
    let has_panel_ctx = request.source.is_some() 
        || request.destination.is_some() 
        || request.date.is_some() 
        || request.adults.is_some() 
        || request.currency.is_some() 
        || request.nonstop.is_some();
        
    if has_panel_ctx {
        context.push_str("[CURRENT DASHBOARD CONTEXT]\n");
        context.push_str("The user has the following choices configured on the left control panel. Use them as default/starting parameters unless they tell you otherwise:\n");
        if let Some(ref src) = request.source {
            context.push_str(&format!("- Origin Airport: {}\n", src));
        }
        if let Some(ref dest) = request.destination {
            context.push_str(&format!("- Destination Airport: {}\n", dest));
        }
        if let Some(ref date) = request.date {
            context.push_str(&format!("- Selected Departure Date: {}\n", date));
        }
        if let Some(adults) = request.adults {
            context.push_str(&format!("- Passenger Count: {}\n", adults));
        }
        if let Some(ref curr) = request.currency {
            context.push_str(&format!("- Preferred Currency: {}\n", curr));
        }
        if let Some(nonstop) = request.nonstop {
            context.push_str(&format!("- Direct Flights Only: {}\n", nonstop));
        }
        context.push_str("\n");
    }
    
    // Check if we have weather/telemetry context
    if let Some(ref tel) = request.telemetry {
        context.push_str("[WEATHER & METEOROLOGICAL TELEMETRY]\n");
        context.push_str("Here is the current live telemetry for the route on the dashboard. You can use this to answer questions about weather, delays, and winds directly:\n");
        
        if let Some(ref dep) = tel.departure_weather {
            let src = request.source.as_deref().unwrap_or("Origin");
            context.push_str(&format!("- Weather at {} ({:.1}°C, {}, Wind: {:.1} km/h)\n", src, dep.temp, dep.condition, dep.windspeed));
        }
        if let Some(ref arr) = tel.arrival_weather {
            let dest = request.destination.as_deref().unwrap_or("Destination");
            context.push_str(&format!("- Weather at {} ({:.1}°C, {}, Wind: {:.1} km/h)\n", dest, arr.temp, arr.condition, arr.windspeed));
        }
        context.push_str(&format!("- Route Wind Profile: {}\n", tel.route_wind));
        context.push_str(&format!("- Airspace Status / Delay Probability: {}\n", tel.delay_probability));
        context.push_str("\n");
    }
    
    context
}

fn demo_answer(message: &str) -> String {
    format!(
        "当前运行在 DEMO_MODE=true，未调用 OpenAI Agent。你可以在右侧结构化搜索中查看示例航班；关闭 DEMO_MODE 并配置 OPENAI_API_KEY 与 RAPIDAPI_KEY 后，我会用 Rig Agent 解析这类请求：{message}"
    )
}
