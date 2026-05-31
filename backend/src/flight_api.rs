use std::sync::Arc;

use chrono::{Duration, Utc};
use reqwest::header::{HeaderMap, HeaderValue};
use rig::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    config::AppConfig,
    models::{FlightOption, SearchFlightsRequest, SearchFlightsResponse, SearchQuery, TelemetryData, AirportWeather},
};

#[derive(Clone)]
pub struct FlightSearchClient {
    http: reqwest::Client,
    config: Arc<AppConfig>,
}

impl FlightSearchClient {
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self {
            http: reqwest::Client::new(),
            config,
        }
    }

    pub async fn search(
        &self,
        request: SearchFlightsRequest,
    ) -> Result<SearchFlightsResponse, FlightSearchError> {
        let query = normalize_request(request)?;

        // Fetch real-time weather coordinates
        let dep_coords = get_coordinates(&query.source);
        let arr_coords = get_coordinates(&query.destination);

        let dep_weather = if let Some((lat, lon)) = dep_coords {
            fetch_weather(&self.http, lat, lon).await
        } else {
            None
        };

        let arr_weather = if let Some((lat, lon)) = arr_coords {
            fetch_weather(&self.http, lat, lon).await
        } else {
            None
        };

        // Determine wind conditions and delay probability based on weather
        let route_wind = match (&dep_weather, &arr_weather) {
            (Some(dep), Some(arr)) => {
                let avg_wind = (dep.windspeed + arr.windspeed) / 2.0;
                if avg_wind > 15.0 {
                    format!("HEADWIND // {:.0} KT // CAUTION", avg_wind)
                } else {
                    format!("TAILWIND // {:.0} KT // OPTIMAL", avg_wind)
                }
            }
            _ => "TAILWIND // 8 KT // OPTIMAL".to_string(),
        };

        let delay_probability = match (&dep_weather, &arr_weather) {
            (Some(dep), Some(arr)) => {
                let mut prob = 5;
                if dep.condition.contains("Rain") || dep.condition.contains("Snow") { prob += 15; }
                if arr.condition.contains("Rain") || arr.condition.contains("Snow") { prob += 15; }
                if dep.windspeed > 20.0 || arr.windspeed > 20.0 { prob += 20; }
                format!("< {}% // NORMAL STATUS", prob)
            }
            _ => "< 5% // NORMAL STATUS".to_string(),
        };

        let telemetry = TelemetryData {
            departure_weather: dep_weather,
            arrival_weather: arr_weather,
            route_wind,
            delay_probability,
        };

        if self.config.demo_mode {
            return Ok(demo_response(query, telemetry));
        }

        let api_key = match self.config.rapidapi_key.as_deref() {
            Some(key) => key,
            None => {
                return Ok(demo_response(query, telemetry));
            }
        };

        let mut headers = HeaderMap::new();
        headers.insert(
            "X-RapidAPI-Host",
            HeaderValue::from_str(&self.config.rapidapi_host)
                .map_err(|e| FlightSearchError::BadHeader(e.to_string()))?,
        );
        headers.insert(
            "X-RapidAPI-Key",
            HeaderValue::from_str(api_key)
                .map_err(|e| FlightSearchError::BadHeader(e.to_string()))?,
        );

        let mut params = vec![
            ("fromId", format!("{}.AIRPORT", query.source)),
            ("toId", format!("{}.AIRPORT", query.destination)),
            ("departDate", query.date.to_string()),
            ("adults", query.adults.to_string()),
            ("cabinClass", query.cabin_class.clone()),
            ("currency_code", query.currency.clone()),
        ];

        if query.nonstop {
            params.push(("stops", "none".to_string()));
        }

        let response = self
            .http
            .get(&self.config.rapidapi_flights_url)
            .headers(headers)
            .query(&params)
            .send()
            .await?
            .error_for_status()
            .map_err(|e| FlightSearchError::UpstreamStatus(e.to_string()))?;

        let data = response.json::<Value>().await?;
        let mut flights = extract_flights(&data);
        flights.sort_by(|a, b| a.price.total_cmp(&b.price));
        flights.truncate(8);

        if flights.is_empty() {
            return Err(FlightSearchError::NoFlights);
        }

        Ok(SearchFlightsResponse {
            summary: summarize(&query, &flights),
            query,
            provider: "booking-com15-rapidapi".to_string(),
            flights,
            telemetry,
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FlightSearchArgs {
    pub source: String,
    pub destination: String,
    pub date: Option<String>,
    pub adults: Option<u8>,
    pub seniors: Option<u8>,
    pub currency: Option<String>,
    pub cabin_class: Option<String>,
    pub nonstop: Option<bool>,
    pub max_results: Option<usize>,
}

#[derive(Clone)]
pub struct FlightSearchTool {
    client: FlightSearchClient,
}

impl FlightSearchTool {
    pub fn new(client: FlightSearchClient) -> Self {
        Self { client }
    }
}

impl Tool for FlightSearchTool {
    const NAME: &'static str = "search_flights";
    type Args = FlightSearchArgs;
    type Error = FlightSearchError;
    type Output = SearchFlightsResponse;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Search one-way flights between two IATA airport codes.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "source": { "type": "string", "description": "Origin IATA airport code, for example JFK" },
                    "destination": { "type": "string", "description": "Destination IATA airport code, for example LAX" },
                    "date": { "type": "string", "description": "Departure date in YYYY-MM-DD format" },
                    "adults": { "type": "integer", "description": "Adult passenger count" },
                    "currency": { "type": "string", "description": "Three-letter currency code, for example USD" },
                    "nonstop": { "type": "boolean", "description": "Whether to prefer nonstop flights" },
                    "max_results": { "type": "integer", "description": "Maximum result count" }
                },
                "required": ["source", "destination"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        let date = args
            .date
            .as_deref()
            .map(chrono::NaiveDate::parse_from_str_for)
            .transpose()
            .map_err(|_| FlightSearchError::InvalidDate)?;

        self.client
            .search(SearchFlightsRequest {
                source: args.source,
                destination: args.destination,
                date,
                adults: args.adults,
                seniors: args.seniors,
                currency: args.currency,
                cabin_class: args.cabin_class,
                nonstop: args.nonstop,
                max_results: args.max_results,
            })
            .await
    }
}

trait ParseDate {
    fn parse_from_str_for(input: &str) -> Result<chrono::NaiveDate, chrono::ParseError>;
}

impl ParseDate for chrono::NaiveDate {
    fn parse_from_str_for(input: &str) -> Result<chrono::NaiveDate, chrono::ParseError> {
        chrono::NaiveDate::parse_from_str(input, "%Y-%m-%d")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FlightSearchError {
    #[error("source and destination must be valid three-letter IATA airport codes")]
    InvalidAirport,
    #[error("date must use YYYY-MM-DD")]
    InvalidDate,
    #[error("RapidAPI key is missing. Set RAPIDAPI_KEY or enable DEMO_MODE=true.")]
    MissingRapidApiKey,
    #[error("invalid RapidAPI header: {0}")]
    BadHeader(String),
    #[error("flight API request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("flight API returned an error: {0}")]
    UpstreamStatus(String),
    #[error("no flights were found for this route")]
    NoFlights,
}

fn normalize_request(request: SearchFlightsRequest) -> Result<SearchQuery, FlightSearchError> {
    let source = normalize_airport(&request.source)?;
    let destination = normalize_airport(&request.destination)?;
    let date = request
        .date
        .unwrap_or_else(|| (Utc::now() + Duration::days(30)).date_naive());
    let cabin_class = request
        .cabin_class
        .unwrap_or_else(|| "ECONOMY".to_string())
        .to_uppercase();

    Ok(SearchQuery {
        source,
        destination,
        date,
        adults: request.adults.unwrap_or(1).clamp(1, 9),
        currency: request
            .currency
            .unwrap_or_else(|| "USD".to_string())
            .to_uppercase(),
        nonstop: request.nonstop.unwrap_or(false),
        cabin_class,
    })
}

fn normalize_airport(input: &str) -> Result<String, FlightSearchError> {
    let code = input.trim().to_uppercase();
    if code.len() == 3 && code.chars().all(|c| c.is_ascii_alphabetic()) {
        Ok(code)
    } else {
        Err(FlightSearchError::InvalidAirport)
    }
}

fn demo_response(query: SearchQuery, telemetry: TelemetryData) -> SearchFlightsResponse {
    let dep_coords = get_coordinates(&query.source).unwrap_or((39.9, 116.4));
    let arr_coords = get_coordinates(&query.destination).unwrap_or((40.7, -74.0));
    
    let distance = calculate_distance(dep_coords.0, dep_coords.1, arr_coords.0, arr_coords.1);
    
    // Cruising speed 800 km/h + 0.5h takeoff/landing
    let flight_hours = (distance / 850.0) + 0.5;
    
    // Choose realistic airlines for region
    let (primary_airline, budget_airline, middle_airline) = get_airlines_for_route(&query.source, &query.destination);
    
    let mut flights = Vec::new();
    
    // Flight 1: Direct / Fast choice
    let stops1 = if distance > 10000.0 { 1 } else { 0 };
    let duration_hours1 = flight_hours + (stops1 as f64 * 1.5);
    let dur_mins1 = (duration_hours1 * 60.0) as u32;
    let dur_str1 = format!("{}h {}m", dur_mins1 / 60, dur_mins1 % 60);
    // Price relative to distance: ~0.08 USD per km
    let price1 = (distance * 0.08 + 120.0).round();
    
    flights.push(FlightOption {
        airline: primary_airline,
        flight_number: format!("{}{}", &query.source[0..1], 100 + (distance as u32 % 899)),
        departure: format!("{}T08:15:00", query.date),
        arrival: format!("{}T{:02}:{:02}:00", query.date, (8 + dur_mins1 / 60) % 24, dur_mins1 % 60),
        duration: dur_str1,
        stops: stops1,
        price: price1,
        currency: query.currency.clone(),
        booking_url: None,
    });
    
    // Flight 2: Budget Choice
    let stops2 = if distance > 6000.0 { 2 } else { 1 };
    let duration_hours2 = flight_hours + (stops2 as f64 * 2.5);
    let dur_mins2 = (duration_hours2 * 60.0) as u32;
    let dur_str2 = format!("{}h {}m", dur_mins2 / 60, dur_mins2 % 60);
    let price2 = (distance * 0.05 + 60.0).round();
    
    flights.push(FlightOption {
        airline: budget_airline,
        flight_number: format!("{}{}", &query.destination[0..1], 500 + (distance as u32 % 499)),
        departure: format!("{}T13:40:00", query.date),
        arrival: format!("{}T{:02}:{:02}:00", query.date, (13 + dur_mins2 / 60) % 24, dur_mins2 % 60),
        duration: dur_str2,
        stops: stops2,
        price: price2,
        currency: query.currency.clone(),
        booking_url: None,
    });
    
    // Flight 3: Connecting Choice
    let stops3 = 1;
    let duration_hours3 = flight_hours + 2.0;
    let dur_mins3 = (duration_hours3 * 60.0) as u32;
    let dur_str3 = format!("{}h {}m", dur_mins3 / 60, dur_mins3 % 60);
    let price3 = (distance * 0.065 + 90.0).round();
    
    flights.push(FlightOption {
        airline: middle_airline,
        flight_number: format!("EK{:03}", 300 + (distance as u32 % 99)),
        departure: format!("{}T18:45:00", query.date),
        arrival: format!("{}T{:02}:{:02}:00", query.date, (18 + dur_mins3 / 60) % 24, dur_mins3 % 60),
        duration: dur_str3,
        stops: stops3,
        price: price3,
        currency: query.currency.clone(),
        booking_url: None,
    });
    
    SearchFlightsResponse {
        summary: summarize(&query, &flights),
        query,
        provider: "demo".to_string(),
        flights,
        telemetry,
    }
}

fn calculate_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0; // Earth radius in km
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

fn get_airlines_for_route(source: &str, dest: &str) -> (String, String, String) {
    let source = source.trim().to_uppercase();
    let dest = dest.trim().to_uppercase();
    
    let primary = match source.as_str() {
        "CAN" => "China Southern (中国南航)".to_string(),
        "SHA" => "China Eastern (中国东航)".to_string(),
        "PEK" => "Air China (中国国航)".to_string(),
        "TFU" => "Sichuan Airlines (四川航空)".to_string(),
        "JFK" => "Delta Air Lines (达美航空)".to_string(),
        "LHR" => "British Airways (英国航空)".to_string(),
        "NRT" => "Japan Airlines (日本航空)".to_string(),
        "SIN" => "Singapore Airlines (新加坡航空)".to_string(),
        _ => "Global Express".to_string(),
    };
    
    let budget = match dest.as_str() {
        "CAN" | "SHA" | "PEK" | "TFU" => "Spring Airlines (春秋航空)".to_string(),
        "SIN" | "NRT" => "Scoot (酷航)".to_string(),
        "LHR" => "Ryanair (瑞安航空)".to_string(),
        "JFK" => "JetBlue (捷蓝航空)".to_string(),
        _ => "AeroBudget".to_string(),
    };
    
    let middle = "Emirates (阿联酋航空)".to_string();
    
    (primary, budget, middle)
}

fn get_coordinates(code: &str) -> Option<(f64, f64)> {
    match code.trim().to_uppercase().as_str() {
        "CAN" => Some((23.39, 113.30)),
        "SHA" => Some((31.20, 121.34)),
        "PEK" => Some((40.08, 116.58)),
        "TFU" => Some((30.31, 104.44)),
        "JFK" => Some((40.64, -73.78)),
        "LHR" => Some((51.47, -0.45)),
        "NRT" => Some((35.78, 140.39)),
        "SIN" => Some((1.36, 103.99)),
        _ => None,
    }
}

async fn fetch_weather(client: &reqwest::Client, lat: f64, lon: f64) -> Option<AirportWeather> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code,wind_speed_10m",
        lat, lon
    );
    let resp = client.get(&url).send().await.ok()?.json::<serde_json::Value>().await.ok()?;
    let current = resp.get("current")?;
    let temp = current.get("temperature_2m")?.as_f64()?;
    let code = current.get("weather_code")?.as_i64()?;
    let windspeed = current.get("wind_speed_10m")?.as_f64()?;
    
    let condition = match code {
        0 => "Clear",
        1..=3 => "Partly Cloudy",
        45 | 48 => "Foggy",
        51..=55 => "Drizzle",
        61..=65 => "Rainy",
        71..=75 => "Snowy",
        80..=82 => "Showers",
        _ => "Overcast",
    }.to_string();

    Some(AirportWeather { temp, condition, windspeed })
}

fn summarize(query: &SearchQuery, flights: &[FlightOption]) -> String {
    match flights.iter().min_by(|a, b| a.price.total_cmp(&b.price)) {
        Some(best) => format!(
            "{} to {} on {}: cheapest option is {} {} with {}.",
            query.source, query.destination, query.date, best.price, best.currency, best.airline
        ),
        None => format!(
            "{} to {} on {}: no flights found.",
            query.source, query.destination, query.date
        ),
    }
}

fn extract_flights(data: &Value) -> Vec<FlightOption> {
    let mut flights = Vec::new();
    
    let offers = match data.pointer("/data/flightOffers") {
        Some(Value::Array(arr)) => arr,
        _ => return flights,
    };
    
    for offer in offers {
        if let Some(flight) = parse_flight_offer(offer) {
            flights.push(flight);
        }
    }
    
    flights
}

fn parse_flight_offer(offer: &Value) -> Option<FlightOption> {
    // 1. Get the price
    let price_val = offer.pointer("/priceBreakdown/total")?;
    let units = price_val.get("units")?.as_f64()?;
    let nanos = price_val.get("nanos")?.as_f64().unwrap_or(0.0);
    let price = units + (nanos / 1_000_000_000.0);
    
    let currency = price_val.get("currencyCode")?.as_str()?.to_string();
    
    // 2. Get segments (should have at least one for departure flight)
    let segment = offer.pointer("/segments")?.as_array()?.first()?;
    
    let departure = segment.get("departureTime")?.as_str()?.to_string();
    let arrival = segment.get("arrivalTime")?.as_str()?.to_string();
    
    // Duration in formatted string: totalTime is in seconds
    let total_time_sec = segment.get("totalTime")?.as_u64()?;
    let hours = total_time_sec / 3600;
    let minutes = (total_time_sec % 3600) / 60;
    let duration = format!("{}h {}m", hours, minutes);
    
    // Stops count: legs count minus 1
    let legs = segment.get("legs")?.as_array()?;
    let stops = legs.len().saturating_sub(1);
    
    // Airline names and flight numbers: from legs carriersData
    let mut airlines = Vec::new();
    let mut flight_numbers = Vec::new();
    
    for leg in legs {
        if let Some(Value::Array(carriers)) = leg.get("carriersData") {
            if let Some(carrier) = carriers.first() {
                if let Some(name) = carrier.get("name").and_then(|n| n.as_str()) {
                    airlines.push(name.to_string());
                }
                
                // Flight number
                let carrier_code = carrier.get("code").and_then(|c| c.as_str()).unwrap_or("");
                let flight_num = leg.pointer("/flightInfo/flightNumber")
                    .and_then(|n| {
                        if n.is_string() {
                            n.as_str().map(|s| s.to_string())
                        } else {
                            n.as_i64().map(|i| i.to_string())
                        }
                    })
                    .unwrap_or_default();
                
                if !flight_num.is_empty() {
                    if !carrier_code.is_empty() {
                        flight_numbers.push(format!("{}{}", carrier_code, flight_num));
                    } else {
                        flight_numbers.push(flight_num);
                    }
                }
            }
        }
    }
    
    airlines.dedup();
    let airline = if airlines.is_empty() {
        "Unknown Airline".to_string()
    } else {
        airlines.join(" / ")
    };
    
    let flight_number = if flight_numbers.is_empty() {
        "N/A".to_string()
    } else {
        flight_numbers.join(" / ")
    };
    
    let booking_url = None;
    
    Some(FlightOption {
        airline,
        flight_number,
        departure,
        arrival,
        duration,
        stops,
        price,
        currency,
        booking_url,
    })
}
