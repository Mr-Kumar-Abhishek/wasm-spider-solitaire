# COCOMO II.2000 Post-Architecture Cost & Effort Report — WASM Spider Solitaire

## 1. Executive Summary
- **Project:** WASM Spider Solitaire (`Mr-Kumar-Abhishek/wasm-spider-solitaire`) — 1/2/4-Suit Spider in `#![no_std]` Rust + WebAssembly
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **992 SLOC** (**0.992 KSLOC**; `1,168` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **2.91 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **1.30 Person-Months**
- **Development Schedule ($TDEV$):** **3.99 Months**
- **Average Staffing:** **0.33 FTE**
- **Estimated Cost (at $10,000 / PM):** **$13,001**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/spider-core/src/lib.rs` | 533 | 437 | no_std Spider Solitaire engine & 16 TDD tests |
| `crates/spider-wasm/src/lib.rs` | 130 | 91 | no_std WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 53 | 49 | Mobile-friendly HTML5 shell & 10-col layout |
| `web/style.css` | 146 | 131 | Responsive emerald felt & card styles |
| `web/app.js` | 168 | 152 | WASM loader, interactive 10-col UI, seeded deals |
| `web/docs.html` | 54 | 54 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 54 | 50 | GitHub Pages WASM & docs deployment |
| **Total** | **1,168** | **992** | **0.992 KSLOC** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/wasm-spider-solitaire`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/wasm-spider-solitaire`](https://github.com/Mr-Kumar-Abhishek/wasm-spider-solitaire) (Public, `20 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.13 MB** (`136.2 KB`) |
| **Raw Brain On-Disk Footprint** | 0.38 MB (`386.5 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **9,793** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.13 KB/SLOC` (`9.1 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `6.81x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$7,306** (`6,21,008 INR`, `0.65 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.16% share)** | **$1** (`47 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 100.1 KB | 0.10 MB | 73.5% |
| Steps, Tasks & Messages | 34.2 KB | 0.03 MB | 25.1% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
