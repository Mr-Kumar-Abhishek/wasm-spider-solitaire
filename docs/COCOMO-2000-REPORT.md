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
