![Flight Search Cyber-Terminal](images/flight.png)

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.80%2B-orange.svg?style=for-the-badge&logo=rust" alt="Rust Version" />
  <img src="https://img.shields.io/badge/Axum-0.8-blue?style=for-the-badge&logo=rust" alt="Axum Version" />
  <img src="https://img.shields.io/badge/Rig%20Agent-0.37-green?style=for-the-badge" alt="Rig Framework" />
  <img src="https://img.shields.io/badge/License-MIT-black.svg?style=for-the-badge" alt="License" />
</p>

---

# 🌌 Flight Search AI Agent & Cyber-Terminal

An advanced, real-time flight search agent and interactive cyberpunk heads-up-display (HUD) dashboard. This project features a decoupled architecture: a robust **Rust backend** utilizing the **Rig AI Agent Framework** and **Axum** to manage state, tool call scheduling, and external APIs; and a lightweight, visually striking **vanilla HTML/CSS/JS frontend** for real-time telemetry rendering and conversational travel assistance.

---

## 🌟 Key Features / 核心特性

- **Rig-Powered AI Travel Agent**: A multi-tool LLM agent implemented using Rust's `rig` framework. It interprets natural language inputs, makes autonomous decisions to invoke flight search tools or web search engines, and outputs travel summaries.
- **Glassmorphic Sci-Fi HUD**: A futuristic, responsive dashboard interface styled with CSS glassmorphism, glowing grid systems, telemetry overlays, and neon indicator animations.
- **Real-Time Data Integration**:
  - **Flights**: Connects with TripAdvisor APIs (via `booking-com15` on RapidAPI) to retrieve live ticket offers, pricing, durations, and booking links.
  - **Weather**: Fetches live departure and arrival airport weather data from the free Open-Meteo API.
  - **Web Search**: Utilizes Tavily Search API to query destination travel advisories, visa requirements, or attraction details.
- **Telemetry Context Sync**: Automatically binds frontend panel telemetry (origin, destination, dates, currency, and local weather) to the AI Agent chat payload. The agent responds intelligently based on the dashboard's active state without requiring re-entry.
- **Offline Demo Mode**: Zero-config execution. Test-drive the frontend's layout and mock backend APIs out of the box without configuring paid API credentials.

---

## 🛠️ Architecture / 系统架构

The application is structured into three clean decoupled layers:
1. **API Router Layer (Axum)**: Handles REST endpoints, manages CORS policies, and exposes routes.
2. **AI Agent Layer (Rig)**: Binds the OpenAI LLM (`gpt-4o-mini` by default) with custom tools (`search_flights`, `web_search`).
3. **Provider Layer**: Integrates upstream API clients (RapidAPI, Open-Meteo, Tavily) with strict error management and data normalization.

```mermaid
graph TD
    A["Vanilla JS Client Panel (Port 5173)"] -->|REST JSON Payload| B["Axum HTTP Router (Port 8080)"]
    B --> C["Rig AI Agent Coordinator"]
    C -->|Completion Prompt| D["OpenAI API / LLM"]
    C -->|web_search tool| E["Tavily Search API"]
    C -->|search_flights tool| F["RapidAPI TripAdvisor Client"]
    B -->|direct_search api| F
    B -->|Telemetry Engine| G["Open-Meteo Weather API"]
    
    style A fill:#1a103c,stroke:#00f0ff,stroke-width:2px,color:#fff
    style B fill:#0d1117,stroke:#ff007f,stroke-width:2px,color:#fff
    style C fill:#182236,stroke:#39ff14,stroke-width:2px,color:#fff
    style D fill:#24292e,stroke:#fff,stroke-width:1px,color:#fff
    style E fill:#24292e,stroke:#fff,stroke-width:1px,color:#fff
    style F fill:#24292e,stroke:#fff,stroke-width:1px,color:#fff
    style G fill:#24292e,stroke:#fff,stroke-width:1px,color:#fff
```

---

## 💻 Tech Stack / 技术栈

### Backend (Rust)
- **Framework**: [Axum v0.8](https://github.com/tokio-rs/axum) (HTTP routing and web server)
- **Agent Orchestrator**: [Rig Agent Framework v0.37](https://github.com/0xPlayground/rig) (Tool calling and OpenAI integration)
- **Runtime**: [Tokio v1.51](https://github.com/tokio-rs/tokio) (Asynchronous runtime)
- **HTTP Client**: [Reqwest v0.13](https://github.com/seanmonstar/reqwest) (API requests)
- **Serialization**: [Serde JSON v1.0](https://github.com/serde-rs/json)

### Frontend (Vanilla Web)
- **Logic**: Vanilla ES Modules JavaScript (No bulky modern build pipelines, lightning fast load time)
- **Styles**: Custom futuristic CSS featuring keyframe neon glows, scanline backdrops, and flex-grid telemetry headers.
- **Typography**: Google Fonts integration (`Orbitron`, `Outfit`, `Space Mono`).

---

## 🔧 Environment Configuration / 环境配置

Copy `.env.example` into a new `.env` file in the root directory to customize your settings.

```bash
cp .env.example .env
```

| Environment Variable | Description | Required in Demo Mode | Default Value / Example |
| :--- | :--- | :--- | :--- |
| `DEMO_MODE` | Set to `true` to use mock endpoints (no API keys required). | **No** | `true` |
| `SERVER_ADDR` | Host socket address for the Axum backend. | No | `127.0.0.1:8080` |
| `FRONTEND_ORIGIN` | CORS allowed origin header. | No | `http://localhost:5173` |
| `OPENAI_API_KEY` | OpenAI API access token for Rig agent completions. | Yes (when `DEMO_MODE=false`) | `sk-proj-xxxxxxxxxx` |
| `OPENAI_BASE_URL` | Override endpoint for custom OpenAI reverse proxies. | No | `https://api.openai.com/v1` |
| `OPENAI_MODEL` | LLM model used by the Rig Agent. | No | `gpt-4o-mini` |
| `RAPIDAPI_KEY` | RapidAPI credential key for TripAdvisor flight lookups. | Yes (when `DEMO_MODE=false`) | `your-rapidapi-key` |
| `RAPIDAPI_HOST` | Host parameter for flight API provider. | No | `tripadvisor16.p.rapidapi.com` |
| `RAPIDAPI_FLIGHTS_URL`| Endpoint for TripAdvisor flight query parameters. | No | `https://tripadvisor16.p.rapidapi.com/api/v1/flights/searchFlights` |
| `TAVILY_API_KEY` | API Key for Tavily Search engine (fallback to mock info if missing). | No | `tvly-xxxxxxxxxx` |

---

## 🚀 Quick Start / 快速开始

### 1. Backend Setup (Rust)
Ensure you have the latest Rust toolchain installed. Navigate to the project root and run:

```bash
# Build and run the backend executable
cargo run -p flight-search-backend
```

The Axum backend will initialize and listen on `http://127.0.0.1:8080`.

### 2. Frontend Setup (Static Server)
Open a separate terminal window and launch the frontend using Python's built-in static server (as defined in `package.json`):

```bash
cd frontend
# Run the local server using npm/python
npm run dev
```

Open your browser and navigate to `http://localhost:5173` to explore the Cyber-Terminal interface.

---

## 🔌 API Documentation / API 接口文档

### 1. Health Status
Check the status of the server and detect whether it is running on demo mode.
- **Endpoint**: `GET /health`
- **Response**:
```json
{
  "ok": true,
  "demo_mode": true,
  "model": "gpt-4o-mini"
}
```

### 2. Structured Flight Search
Submit specific destination criteria to fetch parsed flights and route weather data.
- **Endpoint**: `POST /api/search`
- **Request Body**:
```json
{
  "source": "CAN",
  "destination": "SIN",
  "date": "2026-06-30",
  "adults": 1,
  "cabin_class": "ECONOMY",
  "currency": "USD",
  "nonstop": false
}
```
- **Response Body**:
```json
{
  "query": {
    "source": "CAN",
    "destination": "SIN",
    "date": "2026-06-30",
    "adults": 1,
    "currency": "USD",
    "nonstop": false,
    "cabin_class": "ECONOMY"
  },
  "provider": "booking-com15-rapidapi",
  "summary": "CAN to SIN on 2026-06-30: cheapest option is 121.02 USD with Spring Airlines.",
  "flights": [
    {
      "airline": "Spring Airlines",
      "flight_number": "9C8621",
      "departure": "2026-06-30T10:45:00",
      "arrival": "2026-06-30T15:15:00",
      "duration": "4h 30m",
      "stops": 0,
      "price": 121.02,
      "currency": "USD",
      "booking_url": null
    }
  ],
  "telemetry": {
    "departure_weather": {
      "temp": 28.5,
      "condition": "Rainy",
      "windspeed": 22.1
    },
    "arrival_weather": {
      "temp": 30.2,
      "condition": "Clear",
      "windspeed": 12.5
    },
    "route_wind": "HEADWIND // 17 KT // CAUTION",
    "delay_probability": "< 40% // NORMAL STATUS"
  }
}
```

### 3. Agent Chat
Send messages to the Rig AI Agent along with current telemetry and choices.
- **Endpoint**: `POST /api/chat`
- **Request Body**:
```json
{
  "message": "Are there flights available, and is the weather good for flight operations?",
  "source": "CAN",
  "destination": "SIN",
  "date": "2026-06-30",
  "adults": 1,
  "currency": "USD",
  "nonstop": false,
  "telemetry": {
    "departure_weather": {
      "temp": 28.5,
      "condition": "Rainy",
      "windspeed": 22.1
    },
    "arrival_weather": {
      "temp": 30.2,
      "condition": "Clear",
      "windspeed": 12.5
    },
    "route_wind": "HEADWIND // 17 KT // CAUTION",
    "delay_probability": "< 40% // NORMAL STATUS"
  }
}
```
- **Response Body**:
```json
{
  "answer": "根据当前面板的参数，从广州白云机场(CAN)飞往新加坡樟宜机场(SIN)的航班已检索完成。最优惠的选择为春秋航空(Spring Airlines) 9C8621，价格仅为 121.02 USD。\n\n天气与航路情报：\n- 广州(CAN)目前有雨，风速达 22.1 km/h，可能会造成轻微进港限制；\n- 新加坡(SIN)天气晴朗，温度约 30.2°C；\n- 平均航路风 profile 显示 HEADWIND // 17 KT 逆风阻力，总体延误概率在 40% 以下，状态正常。建议按计划出行！",
  "mode": "agent"
}
```

---

## 📂 Project Directory Structure / 项目目录结构

```text
Flight_search_agent/
├── backend/                  # Rust Web Backend
│   ├── Cargo.toml            # Project dependencies
│   ├── .env                  # Port & Secret variables
│   └── src/
│       ├── main.rs           # Axum router setup & server bootstrap
│       ├── config.rs         # Environment configuration parser
│       ├── agent.rs          # Rig AI Agent and prompts builder
│       ├── search_tool.rs    # Tavily Web Search Tool implementation
│       ├── flight_api.rs     # TripAdvisor & Open-Meteo clients
│       ├── models.rs         # Shared structs & DTOs
│       └── error.rs          # Custom HTTP & App Errors mapper
│
├── frontend/                 # Decoupled Web HUD Client
│   ├── index.html            # Main markup page
│   ├── package.json          # Node script aliases (using python server)
│   └── src/
│       ├── app.js            # Reactive terminal logic & dynamic fetch calls
│       ├── styles.css        # Glassmorphic cyberpunk styling sheet
│       └── cyber_airplane.png
│
├── images/
│   └── flight.png            # Application HUD demo screenshot
│
├── .env.example              # Template for API credentials
└── README.md                 # Project handbook
```

---

## 📝 License / 授权协议

Distributed under the MIT License. See `LICENSE` for more information.
