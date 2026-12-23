# Software Development Life Cycle (SDLC) — WASM Spider Solitaire

## 1. Process Model
Iterative & Incremental Agile SDLC backed by Rust TDD (`>= 18` automated tests), Clippy (`-D warnings`), `wasm32-unknown-unknown --release` builds, and automated deployment to `gh-pages`.

## 2. System Architecture

```mermaid
flowchart LR
  UI["Mobile-Friendly 10-Column Felt UI (web/)"] -->|"C-ABI FFI"| WASM["spider-wasm (no_std cdylib)"]
  WASM --> CORE["spider-core (104-Card Rules & Xorshift64)"]
  UI -->|"URL ?seed=N&suits=1|2|4"| SHARE["Shareable Deterministic Deal"]
```
