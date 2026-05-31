const API_BASE = window.FLIGHT_API_BASE ?? 'http://127.0.0.1:8080';

const PRESET_CITIES = [
  { name: '北京', code: 'PEK' },
  { name: '上海', code: 'SHA' },
  { name: '广州', code: 'CAN' },
  { name: '成都', code: 'TFU' },
  { name: '纽约', code: 'JFK' },
  { name: '伦敦', code: 'LHR' },
  { name: '东京', code: 'NRT' },
  { name: '新加坡', code: 'SIN' }
];

const state = {
  source: 'CAN',
  destination: 'JFK',
  date: todayPlusThirty(),
  adults: 1,
  currency: 'USD',
  nonstop: false,
  message: 'CAN 到 JFK，下个月出发，优先价格低',
  answer: '',
  results: null,
  health: null,
  error: '',
  loadingSearch: false,
  loadingChat: false
};

const root = document.querySelector('#root');

render();
loadHealth();

async function loadHealth() {
  try {
    const response = await fetch(`${API_BASE}/health`);
    state.health = await response.json();
  } catch {
    state.health = null;
  }
  render();
}

function render() {
  root.innerHTML = `
    <main class="terminal-shell">
      <div class="glow-border"></div>
      
      <!-- Top Navigation / Status Header -->
      <header class="terminal-header">
        <div class="brand-zone">
          <div class="radar-ping">
            <span class="ping-circle"></span>
            <span class="ping-core"></span>
          </div>
          <span class="brand-title">AIR FLIGHT DESK</span>
          <span class="brand-sub">// SYSTEM VERSION 2.5</span>
        </div>
        
        <div class="telemetry-bar" aria-label="System status telemetry">
          <div class="telemetry-item">
            <span class="label">MODEL:</span>
            <span class="value cyan-text">${escapeHtml(state.health?.model ?? 'GPT-5.5')}</span>
          </div>
          <div class="telemetry-item">
            <span class="label">RADAR:</span>
            <span class="value green-text">${state.health?.demo_mode ? 'MOCK FLIGHTS' : 'LIVE API'}</span>
          </div>
          <div class="telemetry-item">
            <span class="label">STATUS:</span>
            <span class="value ${state.health?.ok ? 'status-ok' : 'status-err'}">
              ${state.health?.ok ? 'ONLINE' : 'CONNECTING'}
            </span>
          </div>
        </div>
      </header>

      <!-- Main Workspace -->
      <section class="dashboard-grid">
        
        <!-- Left Column: Flight Query Panel -->
        <div class="control-panel panel-query">
          <form id="search-form">
            <div class="panel-header">
              <span class="panel-index">01</span>
              <h2>FLIGHT CONTROLLER // 航班路线</h2>
            </div>

            <div class="route-selector">
              ${airportField('ORIGIN // 起飞', 'source', state.source)}
              <div class="route-divider">
                <div class="line"></div>
                <span class="plane-icon">✈</span>
                <div class="line"></div>
              </div>
              ${airportField('DEST // 到达', 'destination', state.destination)}
            </div>

            <div class="params-grid">
              <div class="form-group">
                <label for="date">DATE // 出发日期</label>
                <input id="date" value="${escapeHtml(state.date)}" type="date" />
              </div>
              <div class="form-group">
                <label for="adults">PASSENGERS // 乘客</label>
                <div class="number-input-wrapper">
                  <input id="adults" min="1" max="9" value="${state.adults}" type="number" />
                </div>
              </div>
              <div class="form-group">
                <label for="currency">CURRENCY // 币种</label>
                <select id="currency">
                  ${['USD', 'CNY', 'EUR', 'GBP'].map((item) => `<option ${state.currency === item ? 'selected' : ''}>${item}</option>`).join('')}
                </select>
              </div>
            </div>

            <div class="options-bar">
              <label class="glow-checkbox">
                <input id="nonstop" ${state.nonstop ? 'checked' : ''} type="checkbox" />
                <span class="checkbox-box"></span>
                <span class="checkbox-label">DIRECT FLIGHTS ONLY // 仅看直飞</span>
              </label>
            </div>

            <button type="submit" class="glow-btn btn-search" ${state.loadingSearch ? 'disabled' : ''}>
              <span class="btn-scanline"></span>
              <span class="btn-text">
                ${state.loadingSearch ? 'SCANNING RADAR...' : `SCAN FLIGHTS: ${state.source} → ${state.destination}`}
              </span>
            </button>

            <!-- Route Radar Telemetry Widget to fill blank space -->
            ${renderTelemetry()}
          </form>
        </div>

        <!-- Right Column: AI Terminal -->
        <div class="control-panel panel-agent">
          <div class="panel-header">
            <span class="panel-index">02</span>
            <h2>AI NAVIGATOR TERMINAL // 智能飞行助理</h2>
          </div>
          
          <div class="radar-widget">
            <img src="/src/cyber_airplane.png" class="radar-img" alt="Radar navigation path illustration" />
            <div class="radar-grid-overlay"></div>
            <div class="radar-sweep"></div>
          </div>

          <form id="chat-form" class="chat-terminal">
            <textarea id="message" placeholder="输入行程偏好，例如: 帮我看看下个月从上海去东京，周五出发，不要早班机...">${escapeHtml(state.message)}</textarea>
            
            <button type="submit" class="glow-btn btn-chat" ${state.loadingChat ? 'disabled' : ''}>
              <span class="btn-scanline"></span>
              <span class="btn-text">
                ${state.loadingChat ? 'RUNNING PROMPT...' : 'TRANSMIT ROUTE SPEC'}
              </span>
            </button>
          </form>

          <div class="agent-console">
            <div class="console-header">
              <span class="dot-red"></span>
              <span class="dot-yellow"></span>
              <span class="dot-green"></span>
              <span class="console-title">ASSISTANT CONSOLE</span>
            </div>
            <div class="console-body">
              <p>${state.answer ? escapeHtml(state.answer) : 'System ready. Enter your travel query or specify criteria on the left and submit.'}</p>
            </div>
          </div>
        </div>

      </section>

      <!-- Status/Error Notification -->
      ${state.error ? `
        <div class="alert-box error-alert">
          <span class="alert-icon">⚠️</span>
          <span class="alert-text">${escapeHtml(state.error)}</span>
        </div>
      ` : ''}

      <!-- Flight Board / Results Section -->
      <section class="results-board">
        <div class="board-header">
          <div class="board-title-group">
            <span class="pulse-dot"></span>
            <h2>FLIGHT BOARD // 实时航班动态看板</h2>
          </div>
          ${state.results ? `
            <div class="provider-badge">
              <span class="label">DATASOURCE:</span>
              <span class="value">${escapeHtml(state.results.provider.toUpperCase())}</span>
            </div>
          ` : ''}
        </div>
        
        <div class="board-summary">
          ${state.results?.summary ? escapeHtml(state.results.summary) : 'Enter destination or click presets and run SCAN FLIGHTS to view options.'}
        </div>

        <div class="flight-tickets-grid">
          ${(state.results?.flights ?? []).map(flightCard).join('')}
        </div>
      </section>
    </main>
  `;

  bindEvents();
}

function bindEvents() {
  document.querySelector('#search-form').addEventListener('submit', runSearch);
  document.querySelector('#chat-form').addEventListener('submit', runChat);
  for (const id of ['source', 'destination', 'date', 'adults', 'currency', 'message']) {
    const el = document.querySelector(`#${id}`);
    if (el) {
      el.addEventListener('input', (event) => {
        let value = event.target.value;
        if (id === 'adults') {
          state[id] = Number(value);
        } else if (id === 'source' || id === 'destination') {
          state[id] = value.toUpperCase().slice(0, 3);
          // auto update AI chat prompt
          state.message = `${state.source} 到 ${state.destination}，下个月出发，优先价格低`;
          document.querySelector('#message').value = state.message;
        } else {
          state[id] = value;
        }
      });
    }
  }
  document.querySelector('#nonstop').addEventListener('change', (event) => {
    state.nonstop = event.target.checked;
  });

  // Handle Preset City Tag clicks
  document.querySelectorAll('.preset-tag').forEach(tag => {
    tag.addEventListener('click', (event) => {
      event.preventDefault();
      const targetId = tag.dataset.target;
      const code = tag.dataset.code;
      state[targetId] = code;
      
      // Auto update AI chat prompt helper
      state.message = `${state.source} 到 ${state.destination}，下个月出发，优先价格低`;
      render();
    });
  });
}

async function runSearch(event) {
  event.preventDefault();
  state.error = '';
  state.loadingSearch = true;
  render();

  try {
    const response = await fetch(`${API_BASE}/api/search`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        source: state.source,
        destination: state.destination,
        date: state.date,
        adults: state.adults,
        currency: state.currency,
        nonstop: state.nonstop
      })
    });
    const payload = await response.json();
    if (!response.ok) throw new Error(payload.error ?? 'Search failed');
    state.results = payload;
  } catch (error) {
    state.error = error instanceof Error ? error.message : 'Search failed';
  } finally {
    state.loadingSearch = false;
    render();
  }
}

async function runChat(event) {
  event.preventDefault();
  state.error = '';
  state.loadingChat = true;
  render();

  try {
    const response = await fetch(`${API_BASE}/api/chat`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        message: state.message,
        source: state.source,
        destination: state.destination,
        date: state.date,
        adults: state.adults,
        currency: state.currency,
        nonstop: state.nonstop,
        telemetry: state.results?.telemetry ?? null
      })
    });
    const payload = await response.json();
    if (!response.ok) throw new Error(payload.error ?? '提交失败');
    
    // Parse response and auto trigger search if agent replied with markdown or parsed answer
    state.answer = payload.answer;
    
    // Also trigger search in background if agent replies successfully to sync search result board
    runSearchBackground();
  } catch (error) {
    state.error = error instanceof Error ? error.message : '提交失败';
  } finally {
    state.loadingChat = false;
    render();
  }
}

// Background search to update results board when chatting
async function runSearchBackground() {
  try {
    const response = await fetch(`${API_BASE}/api/search`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        source: state.source,
        destination: state.destination,
        date: state.date,
        adults: state.adults,
        currency: state.currency,
        nonstop: state.nonstop
      })
    });
    const payload = await response.json();
    if (response.ok) {
      state.results = payload;
      render();
    }
  } catch (e) {
    console.error("Background search error:", e);
  }
}

function airportField(label, id, value) {
  return `
    <div class="airport-field-wrapper">
      <label class="airport-label" for="${id}">${label}</label>
      <input id="${id}" class="airport-input" maxlength="3" value="${escapeHtml(value)}" />
      <div class="presets-row">
        ${PRESET_CITIES.map(c => `
          <button type="button" class="preset-tag ${value === c.code ? 'active' : ''}" data-target="${id}" data-code="${c.code}">
            ${c.name}
          </button>
        `).join('')}
      </div>
    </div>
  `;
}

function flightCard(flight, index) {
  return `
    <article class="boarding-pass" key="${index}">
      <div class="ticket-header">
        <div class="airline-info">
          <span class="airline-icon">✈</span>
          <span class="airline-name">${escapeHtml(flight.airline)}</span>
          <span class="flight-no">${escapeHtml(flight.flight_number)}</span>
        </div>
        <div class="ticket-class">ECONOMY Class</div>
      </div>

      <div class="ticket-body">
        <div class="airport-code-zone">
          <div class="city-time">
            <span class="code">${escapeHtml(state.source)}</span>
            <span class="time">${escapeHtml(formatTime(flight.departure))}</span>
          </div>
          <div class="flight-duration-path">
            <span class="duration-text">${escapeHtml(flight.duration)}</span>
            <div class="radar-line">
              <span class="dot start"></span>
              <span class="radar-line-path"></span>
              <span class="dot end"></span>
            </div>
            <span class="stops-badge ${flight.stops === 0 ? 'nonstop' : ''}">
              ${flight.stops === 0 ? 'NON-STOP' : `${flight.stops} STOP${flight.stops > 1 ? 'S' : ''}`}
            </span>
          </div>
          <div class="city-time tar">
            <span class="code">${escapeHtml(state.destination)}</span>
            <span class="time">${escapeHtml(formatTime(flight.arrival))}</span>
          </div>
        </div>

        <div class="ticket-divider">
          <span class="notch left"></span>
          <span class="dotted-line"></span>
          <span class="notch right"></span>
        </div>

        <div class="ticket-footer">
          <div class="price-tag">
            <span class="curr">${escapeHtml(flight.currency)}</span>
            <span class="amount">${Number(flight.price).toFixed(2)}</span>
          </div>
          <div class="booking-zone">
            ${flight.booking_url ? `
              <a href="${escapeHtml(flight.booking_url)}" target="_blank" class="book-btn">BOOK SEAT</a>
            ` : `
              <span class="book-btn disabled">SYSTEM MOCK</span>
            `}
          </div>
        </div>
      </div>
    </article>
  `;
}

function todayPlusThirty() {
  const date = new Date();
  date.setDate(date.getDate() + 30);
  return date.toISOString().slice(0, 10);
}

function formatTime(value) {
  if (value === 'TBD') return value;
  const parsed = new Date(value);
  if (Number.isNaN(parsed.getTime())) return value.replace('T', ' ');
  return parsed.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
}

function escapeHtml(value) {
  return String(value)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#039;');
}

function renderTelemetry() {
  const telemetry = state.results?.telemetry;
  
  const depWeatherStr = telemetry?.departure_weather 
    ? `${telemetry.departure_weather.temp.toFixed(1)}°C // ${telemetry.departure_weather.condition.toUpperCase()}`
    : `SCANNING RADAR...`;
    
  const arrWeatherStr = telemetry?.arrival_weather
    ? `${telemetry.arrival_weather.temp.toFixed(1)}°C // ${telemetry.arrival_weather.condition.toUpperCase()}`
    : `SCANNING RADAR...`;
    
  const windStr = telemetry?.route_wind ?? `CALCULATING...`;
  const delayStr = telemetry?.delay_probability ?? `CALCULATING...`;

  return `
    <div class="terminal-telemetry-widget">
      <div class="widget-header">
        <span class="widget-dot"></span>
        <h3>RADAR ENVIRONMENT TELEMETRY // 实时航线与环境监视</h3>
      </div>
      <div class="telemetry-grid">
        <div class="telemetry-card">
          <span class="label">DEP WEATHER (${state.source})</span>
          <span class="val cyan-text">${escapeHtml(depWeatherStr)}</span>
        </div>
        <div class="telemetry-card">
          <span class="label">ARR WEATHER (${state.destination})</span>
          <span class="val amber-text">${escapeHtml(arrWeatherStr)}</span>
        </div>
        <div class="telemetry-card">
          <span class="label">EST. ROUTE WIND</span>
          <span class="val cyan-text">${escapeHtml(windStr)}</span>
        </div>
        <div class="telemetry-card">
          <span class="label">AIRSPACE STATUS</span>
          <span class="val green-text">${escapeHtml(delayStr)}</span>
        </div>
      </div>
    </div>
  `;
}
