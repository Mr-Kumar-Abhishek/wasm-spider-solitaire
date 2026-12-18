# Game Design Document (GDD) — WASM Spider Solitaire

## 1. High Concept
**WASM Spider Solitaire** is a deterministic **104-card Spider Solitaire** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, supporting **1-Suit**, **2-Suit**, and **4-Suit** modes, shareable seeded deals (`?seed=...&suits=1|2|4`), and a mobile-friendly 10-column felt UI.

## 2. Core Rules & Mechanics
- **104-Card Deal:** 54 cards dealt across 10 Tableau columns (columns `0..3` have 6 cards, `4..9` have 5 cards; top card face-up), 50 cards in Stock (5 deals of 10).
- **Run Movement:** Any face-up same-suit descending run can move onto an empty column or a card 1 rank higher (any suit).
- **Completed Run Removal:** A same-suit `K..A` sequence automatically clears (`+100` pts, `completed += 1`). Clearing all 8 runs wins!
- **Stock Deal Rule:** Dealing 10 cards requires no empty columns when `>= 10` cards are on the Tableau.
