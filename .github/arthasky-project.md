# ArthaSky · product and engineering plan

ArthaSky is an open-source educational website for understanding Indian market conditions after each trading day. A visitor should be able to follow a plain answer down to the exact numbers and equations. The repository is arthasky. The Rust binary is arthasky-cli.

Target a public demo by 9 January 2027. Prioritise a mobile-friendly dated market card, signed returns, an inspectable calculation, a tested volatility measure and a labelled chart on a live URL. Use synthetic fixtures unless data rights are verified. Prefer an honest insufficient-history state or simple documented baseline to an unvalidated regime inference. Keep the full feature map available for exploration.

## Experience and architecture

The first screen is one question, a dated answer, a quiet annotated chart and an invitation to explore. Start with “What changed today?”, “Why can a rising market still be volatile?” or “How unusual was this move?” Reveal one layer at a time. Plain sentence → observed numbers → chart with highlighted period → Why drawer with actual inputs, units, substitutions and equation → source, model version, assumptions and tests. A novice should be able to explain it. A researcher should be able to reproduce it. Selected date synchronises all views. Use generous space, readable numbers, restrained colour, text labels, keyboard and touch navigation, reduced motion and clear loading, empty, stale and error states.

Rust Cargo workspace with crates/quant-core for pure functions, crates/arthasky-cli for ingestion, calculation and snapshot publication, crates/web-server for Axum/Tokio endpoints. Use Serde, reqwest, typed errors and deterministic fixtures. Keep local historical data in SQLite with migrations when persistence is needed. Svelte 5 + TypeScript + static SvelteKit in frontend/, custom CSS, SVG and D3 scales. One validated versioned JSON contract shared by CLI, browser and API. Static website remains usable when dynamic services fail. GitHub Actions schedules post-close processing. GitHub Pages serves public assets. Target zero recurring cost. Verify current terms before deploying optional Docker API. Never bundle this tutor in production.

Scope includes Nifty 50, India VIX, stocks, fund NAVs and dated holdings. Public data use requires confirmed automation, storage, display and redistribution rights. MIT covers own code only. Synthetic fixtures and private CSV analysis must work independently. Mark demo data everywhere. No recommendations, suitability scoring, trade signals, guaranteed outcomes or fabricated news. Explain model evidence separately from possible real-world causes. Cite dated, permitted external evidence and explicitly preserve uncertainty. Model probability is not a crash forecast.

## Work map

Each feature is selectable. Prerequisites apply to integration. A standalone example can use fictional observations. Paths are proposed unless the repository confirms them.

### move — Calculate the signed Nifty move in Rust

Prerequisites · none  
Paths · `crates/arthasky-cli/src/main.rs`, `src/main.rs`

Start in an existing binary or create arthasky-cli without overwriting files. Synthetic 24000 to 24240 gives +1.00% via 100*(new/old-1). Equal gives zero, reverse differs. Reject nonpositive, nonfinite or missing closes and nonfinite output. Unit tests use tolerances.

### card — Design the question-to-equation Svelte card

Prerequisites · none  
Paths · `frontend/src/routes/+page.svelte`

Start with a tiny typed fixture. Reveal the rounded daily change, both closes, substitution and exact formula on click or keyboard. Explain sign, previous close denominator and rounding. Verify mobile layout and visible demo badge.

### risk — Explore why a rising market can be volatile

Prerequisites · none  
Paths · `crates/quant-core/src/volatility.rs`

Work one toy series by hand then implement r=ln(Pt/Pprev), sample s²=sum((r-mean)²)/(n-1), annualised 100*s*sqrt(252). Explain convention and trading sessions. Compare flat and alternating paths. Insufficient history is unknown. No future observations.

### schema — Define the snapshot and evidence contract

Prerequisites · none  
Paths · `docs/snapshot.md`, `data/latest_regime.json`

Version, source, demo flag, IST trading date, observation and retrieval times, units, missing reasons, lookback, model version, evidence and probabilities. Test invalid dates, null vs zero, nonfinite numbers, unknown schema and deterministic round trip.

### sources — Check data rights and trading dates

Prerequisites · none  
Paths · `docs/DATA.md`

Document rights per provider and output, timestamps, calendars, corporate actions and retention. Do not assume Yahoo or NSE public redistribution. Demonstrate private CSV and safe synthetic alternatives.

### hmm — Infer hidden conditions from a tiny sequence

Prerequisites · none  
Paths · `crates/quant-core/src/hmm.rs`

Start on paper with two states, prior, transition rows and observation likelihoods. Predict q_j=sum_i p_i A_ij, update p_j=q_j L_j/sum_k q_k L_k. Then code Gaussian emissions and log-sum-exp filtering. Test normalized finite probabilities, impossible observations, degenerate variance and hand results. Never smooth with future data in replay.

### pipeline — Validate daily observations and align series

Prerequisites · schema,sources  
Paths · `crates/arthasky-cli/src/ingest.rs`

Private CSV or authorised HTTP, timeouts, bounded backoff with jitter, rate limits, chronological unique observations, adjusted close policy, no fabricated holiday data. Align trading dates and flag missing series. Test duplicates, stale source, malformed values and idempotent SQLite import.

### snapshot — Publish a Rust snapshot from tested calculations

Prerequisites · move,risk,schema  
Paths · `crates/arthasky-cli/src/main.rs`, `data/latest_regime.json`

Separate reusable quant-core and CLI. Generate a labelled dated demo and a trace with input values and formula IDs. Validate before atomic replacement. Simulate interrupted refresh and retain last good data. Two prices cannot identify a regime.

### signals — Compare drawdown, anomalies and India VIX

Prerequisites · risk  
Paths · `crates/quant-core/src/signals.rs`

Drawdown=P/running_peak-1, velocity=change per session, z=(x-prior_mean)/prior_sd. Handle flat window and insufficient history. Contrast annualised realised volatility with 30-calendar-day implied volatility. Explain horizon differences. Document a simple threshold baseline fitted only on past data.

### fit — Fit and validate regimes without leakage

Prerequisites · signals,hmm  
Paths · `crates/quant-core/src/fit.rs`

Compare 2–4 Gaussian states and baseline with walk-forward log scores, calibration where observable, duration and stability. Fit scaler and EM only inside training windows, use seeds, convergence checks, variance floors and stable label matching. A future shock must never alter an earlier published inference.

### garch — Test conditional variance forecasts

Prerequisites · risk  
Paths · `crates/quant-core/src/garch.rs`

h_t=omega+alpha*epsilon_prev²+beta*h_prev. Positive intercept, nonnegative weights and stationary constraint alpha+beta<1. Document initialisation and likelihood fitting. Compare out-of-sample one-step forecasts to rolling variance on common dates. Label forecasts separately.

### hurst — Check whether apparent trends survive controls

Prerequisites · risk  
Paths · `crates/quant-core/src/hurst.rs`

Rescaled range over multiple block sizes on returns, slope of log(R/S) vs log(size). Skip zero spread, check finite-sample bias on seeded noise and persistent alternatives. Explain uncertainty. Do not equate a slope with a trading rule.

### why — Connect the chart and Why drawer

Prerequisites · card,snapshot  
Paths · `frontend/src/lib/Why.svelte`

Validate JSON at runtime, render responsive SVG, show period, equation, numeric substitution, provenance and uncertainty. Match Rust golden examples including units. Test focus return, screen reader labels, missing data, stale and API-offline modes.

### replay — Replay any historical session

Prerequisites · why,fit  
Paths · `frontend/src/lib/Replay.svelte`

Synchronise timeline, regime bands, probabilities and prior/likelihood/posterior trace using as-of snapshots only. Date navigation works by touch, URL and keyboard. Future records cannot affect replay. Test gaps and model version changes.

### stocks — Compare a stock with its benchmark

Prerequisites · signals,pipeline  
Paths · `frontend/src/lib/Stock.svelte`

Align adjusted series and benchmark, document dividends, missing sessions and survivorship. Compare return, drawdown, recovery, rolling beta=cov(asset,index)/var(index) and regime slices. Zero benchmark variance means unavailable.

### funds — Explain fund performance and holdings overlap

Prerequisites · pipeline,risk  
Paths · `frontend/src/lib/Fund.svelte`

Separate NAV date, holdings date and publication date. Match plan, distributions and benchmark. Compute rolling returns, drawdown, sector weights, concentration=sum(w²) and overlap=sum(min(a_i,b_i)). Test unmatched holdings, partial disclosure and stale dates. No personal ranking.

### api — Serve the same evidence via Axum

Prerequisites · schema  
Paths · `crates/web-server/src/main.rs`

GET /health and /api/v1/regime, history and explain by date. Use validated shared state, bounded queries, typed errors, logging, caching and restrictive origins. Integration tests cover invalid date, missing data, timeouts and agreement with static snapshots.

### context — Explain external events without claiming cause

Prerequisites · why  
Paths · `docs/context.md`

Show permitted cited events with publication times, attribution, uncertainty and corrections. Keep facts separate from model interpretation. Suppress future or unsupported claims. Empty evidence is a valid answer.

### ask — Answer visitor questions with grounded evidence

Prerequisites · why,api  
Paths · `crates/web-server/src/ask.rs`

Starter questions work deterministically. Optional server-only Gemini REST with 5s timeout, rate limits, cache, structured validation, references and numeric consistency. Test 429, malformed output, unavailable model and untrusted prompts. No keys in browser, logs or repository.

### release — Publish a reproducible public website

Prerequisites · why  
Paths · `.github/workflows/pages.yml`, `README.md`

Manual clean build, locked dependencies, fmt, clippy, Rust tests, frontend checks, accessibility and browser smoke tests. Verify Pages base path, mobile and offline API. Document MIT licence, math, data, setup, limitations, contributions, screenshots, release tag and rollback. Test public URL from a clean browser.

### refresh — Automate safe post-close updates

Prerequisites · release,pipeline  
Paths · `.github/workflows/refresh.yml`

Schedule after NSE close with exchange calendar, manual rerun, bounded permissions, concurrency control, freshness alert and failure simulation. Publish only permitted validated outputs. Preserve last good result and flag delays in UI.

### service — Verify optional API deployment

Prerequisites · api  
Paths · `Dockerfile`

Multi-stage nonroot Docker, runtime secrets, health checks, memory and cold-start measurements, restore test and deployment rollback. Check current free limits. Static site still works if API sleeps.
