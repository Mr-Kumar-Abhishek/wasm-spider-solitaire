//! Zero-dependency `#![no_std]` Spider Solitaire engine (1-Suit, 2-Suit, and 4-Suit modes).

#![cfg_attr(not(test), no_std)]

/// Card suit (`Spades=0`, `Hearts=1`, `Clubs=2`, `Diamonds=3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Suit {
    Spades = 0,
    Hearts = 1,
    Clubs = 2,
    Diamonds = 3,
}

impl Suit {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Spades),
            1 => Some(Self::Hearts),
            2 => Some(Self::Clubs),
            3 => Some(Self::Diamonds),
            _ => None,
        }
    }
}

/// Playing card (`rank: 1..=13`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    pub rank: u8,
    pub face_up: bool,
}

impl Default for Card {
    fn default() -> Self {
        Self {
            suit: Suit::Spades,
            rank: 1,
            face_up: false,
        }
    }
}

impl Card {
    #[must_use]
    pub const fn new(suit: Suit, rank: u8, face_up: bool) -> Self {
        Self {
            suit,
            rank,
            face_up,
        }
    }

    /// Packs into `(face_up << 7) | (suit << 4) | rank`.
    #[must_use]
    pub const fn pack(self) -> u8 {
        let f = if self.face_up { 0x80 } else { 0 };
        f | ((self.suit as u8) << 4) | (self.rank & 0x0F)
    }
}

/// Fixed-capacity card pile (zero heap allocation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pile<const N: usize> {
    cards: [Card; N],
    len: usize,
}

impl<const N: usize> Default for Pile<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Pile<N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cards: [Card {
                suit: Suit::Spades,
                rank: 1,
                face_up: false,
            }; N],
            len: 0,
        }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn push(&mut self, card: Card) -> bool {
        if self.len >= N {
            return false;
        }
        self.cards[self.len] = card;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<Card> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(self.cards[self.len])
    }

    #[must_use]
    pub fn top(&self) -> Option<Card> {
        if self.len == 0 {
            None
        } else {
            Some(self.cards[self.len - 1])
        }
    }

    #[must_use]
    pub fn get(&self, idx: usize) -> Option<Card> {
        if idx < self.len {
            Some(self.cards[idx])
        } else {
            None
        }
    }

    pub fn flip_top_up(&mut self) {
        if self.len > 0 {
            self.cards[self.len - 1].face_up = true;
        }
    }
}

/// Complete Spider Solitaire game state (104 cards across 10 columns + 50 stock).
#[derive(Debug, Clone)]
pub struct SpiderGame {
    pub stock: Pile<50>,
    pub tableau: [Pile<64>; 10],
    pub completed: u8,
    pub suits_mode: u8,
    pub score: u32,
    pub moves: u32,
    pub seed: u64,
}

impl Default for SpiderGame {
    fn default() -> Self {
        Self::new(1, 1)
    }
}

impl SpiderGame {
    /// Creates a new deterministic 104-card Spider Solitaire deal (`suits_mode` = `1`, `2`, or `4`).
    #[must_use]
    pub fn new(seed: u64, suits_mode: u8) -> Self {
        let mode = match suits_mode {
            2 => 2,
            4 => 4,
            _ => 1,
        };
        let mut deck = [Card::default(); 104];
        let mut idx = 0usize;
        for deck_copy in 0..8usize {
            let suit = match mode {
                1 => Suit::Spades,
                2 => {
                    if deck_copy < 4 {
                        Suit::Spades
                    } else {
                        Suit::Hearts
                    }
                }
                _ => Suit::from_u8((deck_copy % 4) as u8).unwrap(),
            };
            for rank in 1..=13u8 {
                deck[idx] = Card::new(suit, rank, false);
                idx += 1;
            }
        }

        // Xorshift64 Fisher-Yates shuffle
        let mut rng = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        for i in (1..104).rev() {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let j = (rng as usize) % (i + 1);
            deck.swap(i, j);
        }

        let mut g = Self {
            stock: Pile::new(),
            tableau: [
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
                Pile::new(),
            ],
            completed: 0,
            suits_mode: mode,
            score: 500,
            moves: 0,
            seed,
        };

        let mut pos = 0usize;
        for (col, pile) in g.tableau.iter_mut().enumerate() {
            let count = if col < 4 { 6 } else { 5 };
            for row in 0..count {
                let mut c = deck[pos];
                c.face_up = row + 1 == count;
                let _ = pile.push(c);
                pos += 1;
            }
        }
        while pos < 104 {
            let mut c = deck[pos];
            c.face_up = false;
            let _ = g.stock.push(c);
            pos += 1;
        }
        g
    }

    /// Returns `true` if the sub-stack starting at `idx` in `col` is face-up, same-suit, descending.
    #[must_use]
    pub fn can_move_run(&self, col: usize, idx: usize) -> bool {
        if col >= 10 || idx >= self.tableau[col].len() {
            return false;
        }
        let Some(first) = self.tableau[col].get(idx) else {
            return false;
        };
        if !first.face_up {
            return false;
        }
        let len = self.tableau[col].len();
        for i in (idx + 1)..len {
            let prev = self.tableau[col].get(i - 1).unwrap();
            let cur = self.tableau[col].get(i).unwrap();
            if !cur.face_up || cur.suit != prev.suit || cur.rank + 1 != prev.rank {
                return false;
            }
        }
        true
    }

    /// Moves a valid same-suit descending run from `(src_col, src_idx)` to `dst_col`.
    pub fn move_run(&mut self, src_col: usize, src_idx: usize, dst_col: usize) -> bool {
        if src_col >= 10 || dst_col >= 10 || src_col == dst_col {
            return false;
        }
        if !self.can_move_run(src_col, src_idx) {
            return false;
        }
        let lead = self.tableau[src_col].get(src_idx).unwrap();
        if let Some(dst_top) = self.tableau[dst_col].top()
            && dst_top.rank != lead.rank + 1
        {
            return false;
        }

        let len = self.tableau[src_col].len();
        let count = len - src_idx;
        if self.tableau[dst_col].len() + count > 64 {
            return false;
        }
        for i in src_idx..len {
            if let Some(c) = self.tableau[src_col].get(i) {
                let _ = self.tableau[dst_col].push(c);
            }
        }
        for _ in 0..count {
            let _ = self.tableau[src_col].pop();
        }
        self.tableau[src_col].flip_top_up();
        self.score = self.score.saturating_sub(1);
        self.moves += 1;
        self.check_and_clear_completed(dst_col);
        true
    }

    /// Deals 1 face-up card to each of the 10 tableau columns from Stock.
    /// Fails if Stock < 10 or any column is empty while total tableau cards >= 10.
    pub fn deal_row(&mut self) -> bool {
        if self.stock.len() < 10 {
            return false;
        }
        let total_tab: usize = self.tableau.iter().map(Pile::len).sum();
        if total_tab >= 10 && self.tableau.iter().any(Pile::is_empty) {
            return false;
        }
        for col in 0..10 {
            if let Some(mut c) = self.stock.pop() {
                c.face_up = true;
                let _ = self.tableau[col].push(c);
            }
            self.check_and_clear_completed(col);
        }
        self.moves += 1;
        true
    }

    fn check_and_clear_completed(&mut self, col: usize) {
        let len = self.tableau[col].len();
        if len < 13 {
            return;
        }
        let start = len - 13;
        let Some(king) = self.tableau[col].get(start) else {
            return;
        };
        if !king.face_up || king.rank != 13 {
            return;
        }
        for offset in 0..13usize {
            let c = self.tableau[col].get(start + offset).unwrap();
            if !c.face_up || c.suit != king.suit || c.rank != (13 - offset as u8) {
                return;
            }
        }
        for _ in 0..13 {
            let _ = self.tableau[col].pop();
        }
        self.tableau[col].flip_top_up();
        self.completed += 1;
        self.score += 100;
    }

    /// Returns `true` when all 8 `K..A` runs have been cleared.
    #[must_use]
    pub const fn is_won(&self) -> bool {
        self.completed == 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_spider(mode: u8) -> SpiderGame {
        let mut g = SpiderGame::new(1, mode);
        g.stock.clear();
        for p in &mut g.tableau {
            p.clear();
        }
        g
    }

    #[test]
    fn deal_has_54_tableau_and_50_stock_cards() {
        let g = SpiderGame::new(42, 1);
        assert_eq!(g.stock.len(), 50);
        let tab_total: usize = g.tableau.iter().map(Pile::len).sum();
        assert_eq!(tab_total, 54);
        for (col, pile) in g.tableau.iter().enumerate() {
            let expected = if col < 4 { 6 } else { 5 };
            assert_eq!(pile.len(), expected);
            assert!(pile.top().unwrap().face_up);
        }
    }

    #[test]
    fn same_seed_produces_identical_spider_deal() {
        let a = SpiderGame::new(999, 2);
        let b = SpiderGame::new(999, 2);
        assert_eq!(a.stock, b.stock);
        assert_eq!(a.tableau, b.tableau);
    }

    #[test]
    fn suit_modes_generate_1_2_or_4_suits() {
        for (mode, expected) in [(1u8, 1usize), (2, 2), (4, 4)] {
            let g = SpiderGame::new(7, mode);
            let mut seen = [false; 4];
            for i in 0..g.stock.len() {
                seen[g.stock.get(i).unwrap().suit as usize] = true;
            }
            for p in &g.tableau {
                for i in 0..p.len() {
                    seen[p.get(i).unwrap().suit as usize] = true;
                }
            }
            assert_eq!(seen.iter().filter(|&&b| b).count(), expected);
        }
    }

    #[test]
    fn can_move_same_suit_descending_run_onto_higher_rank_even_off_suit() {
        let mut g = empty_spider(4);
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 8, true));
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 7, true));
        let _ = g.tableau[1].push(Card::new(Suit::Hearts, 9, true));
        assert!(g.move_run(0, 0, 1));
        assert_eq!(g.tableau[1].len(), 3);
    }

    #[test]
    fn cannot_move_mixed_suit_stack() {
        let mut g = empty_spider(4);
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 8, true));
        let _ = g.tableau[0].push(Card::new(Suit::Hearts, 7, true));
        assert!(!g.can_move_run(0, 0));
        assert!(g.can_move_run(0, 1));
    }

    #[test]
    fn moving_to_empty_column_and_flipping_exposed_card() {
        let mut g = empty_spider(1);
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 10, false));
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 5, true));
        assert!(g.move_run(0, 1, 2));
        assert!(g.tableau[0].top().unwrap().face_up);
        assert_eq!(g.tableau[2].len(), 1);
    }

    #[test]
    fn completed_king_to_ace_same_suit_run_clears_and_scores_100() {
        let mut g = empty_spider(1);
        for r in (2..=13u8).rev() {
            let _ = g.tableau[0].push(Card::new(Suit::Spades, r, true));
        }
        let _ = g.tableau[1].push(Card::new(Suit::Spades, 1, true));
        assert!(g.move_run(1, 0, 0));
        assert_eq!(g.completed, 1);
        assert_eq!(g.tableau[0].len(), 0);
        assert_eq!(g.score, 599); // 500 - 1 + 100
    }

    #[test]
    fn mixed_suit_king_to_ace_does_not_clear() {
        let mut g = empty_spider(2);
        for r in (2..=13u8).rev() {
            let _ = g.tableau[0].push(Card::new(Suit::Spades, r, true));
        }
        let _ = g.tableau[1].push(Card::new(Suit::Hearts, 1, true));
        assert!(g.move_run(1, 0, 0));
        assert_eq!(g.completed, 0);
        assert_eq!(g.tableau[0].len(), 13);
    }

    #[test]
    fn deal_row_requires_non_empty_columns_when_tableau_has_ten_plus_cards() {
        let mut g = SpiderGame::new(5, 1);
        assert!(g.deal_row());
        assert_eq!(g.stock.len(), 40);

        g.tableau[9].clear();
        assert!(!g.deal_row());
    }

    #[test]
    fn win_triggers_at_eight_completed_runs() {
        let mut g = empty_spider(1);
        g.completed = 7;
        for r in (2..=13u8).rev() {
            let _ = g.tableau[0].push(Card::new(Suit::Spades, r, true));
        }
        let _ = g.tableau[1].push(Card::new(Suit::Spades, 1, true));
        assert!(g.move_run(1, 0, 0));
        assert!(g.is_won());
    }

    #[test]
    fn deal_row_fails_when_stock_is_empty() {
        let mut g = empty_spider(1);
        assert!(!g.deal_row());
    }

    #[test]
    fn cannot_move_face_down_card() {
        let mut g = empty_spider(1);
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 5, false));
        assert!(!g.move_run(0, 0, 1));
    }

    #[test]
    fn invalid_rank_mismatch_move_is_rejected() {
        let mut g = empty_spider(1);
        let _ = g.tableau[0].push(Card::new(Suit::Spades, 5, true));
        let _ = g.tableau[1].push(Card::new(Suit::Spades, 8, true));
        assert!(!g.move_run(0, 0, 1));
    }

    #[test]
    fn card_pack_encodes_suit_rank_and_face_up() {
        let c = Card::new(Suit::Clubs, 12, true);
        let p = c.pack();
        assert_eq!(p & 0x80, 0x80);
        assert_eq!((p >> 4) & 0x03, 2);
        assert_eq!(p & 0x0F, 12);
    }

    #[test]
    fn out_of_bounds_columns_return_false() {
        let mut g = empty_spider(1);
        assert!(!g.move_run(10, 0, 0));
        assert!(!g.move_run(0, 0, 10));
        assert!(!g.move_run(0, 0, 0));
    }

    #[test]
    fn five_deals_exhaust_all_50_stock_cards() {
        let mut g = SpiderGame::new(11, 1);
        for _ in 0..5 {
            assert!(g.deal_row());
        }
        assert_eq!(g.stock.len(), 0);
        assert!(!g.deal_row());
    }
}
