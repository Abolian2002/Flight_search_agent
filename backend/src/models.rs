use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub demo_mode: bool,
    pub model: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchFlightsRequest {
    pub source: String,
    pub destination: String,
    pub date: Option<NaiveDate>,
    pub adults: Option<u8>,
    pub seniors: Option<u8>,
    pub currency: Option<String>,
    pub cabin_class: Option<String>,
    pub nonstop: Option<bool>,
    pub max_results: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchQuery {
    pub source: String,
    pub destination: String,
    pub date: NaiveDate,
    pub adults: u8,
    pub currency: String,
    pub nonstop: bool,
    pub cabin_class: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlightOption {
    pub airline: String,
    pub flight_number: String,
    pub departure: String,
    pub arrival: String,
    pub duration: String,
    pub stops: usize,
    pub price: f64,
    pub currency: String,
    pub booking_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AirportWeather {
    pub temp: f64,
    pub condition: String,
    pub windspeed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryData {
    pub departure_weather: Option<AirportWeather>,
    pub arrival_weather: Option<AirportWeather>,
    pub route_wind: String,
    pub delay_probability: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchFlightsResponse {
    pub query: SearchQuery,
    pub provider: String,
    pub summary: String,
    pub flights: Vec<FlightOption>,
    pub telemetry: TelemetryData,
}

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub source: Option<String>,
    pub destination: Option<String>,
    pub date: Option<String>,
    pub adults: Option<u8>,
    pub currency: Option<String>,
    pub nonstop: Option<bool>,
    pub telemetry: Option<TelemetryData>,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub answer: String,
    pub mode: String,
}
