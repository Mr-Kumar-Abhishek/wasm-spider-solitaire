# WASM Spider Solitaire — 1/2/4-Suit Spider (Rust + WASM)

A deterministic **104-card Spider Solitaire** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, supporting **1-Suit**, **2-Suit**, and **4-Suit** modes, shareable seeded deals (`?seed=...&suits=1|2|4`), mobile-friendly 10-column felt UI, and automated **GitHub Pages** deployment.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/wasm-spider-solitaire/](https://mr-kumar-abhishek.github.io/wasm-spider-solitaire/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Build & Test

```bash
cargo test --workspace
cargo build -p spider-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).
