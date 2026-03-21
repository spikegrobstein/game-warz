//! Application state, matchup generation, Elo updates, and undo handling.

use rand::prelude::{Rng, SeedableRng, StdRng};
use rand::seq::SliceRandom;

use crate::elo::update_ratings;
use crate::items::Item;

/// A rankable item together with its current Elo-related session state.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Stable identifier matching the original loaded item.
    pub id: usize,
    /// User-facing item name.
    pub name: String,
    /// Current Elo rating.
    pub rating: f64,
    /// Number of times the item has appeared in matchups.
    pub appearances: u64,
}

/// A currently displayed left-versus-right pairing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Matchup {
    /// Identifier of the item shown in the left pane.
    pub left_id: usize,
    /// Identifier of the item shown in the right pane.
    pub right_id: usize,
}

/// The side the user selected in the current matchup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    /// Select the item displayed on the left.
    Left,
    /// Select the item displayed on the right.
    Right,
}

/// Snapshot of a prior decision used to restore state during undo.
#[derive(Clone, Debug)]
struct DecisionRecord {
    /// Matchup that was shown when the decision was made.
    matchup: Matchup,
    /// Left-item rating before the decision was applied.
    previous_left_rating: f64,
    /// Right-item rating before the decision was applied.
    previous_right_rating: f64,
    /// Left-item appearance count before the decision was applied.
    previous_left_appearances: u64,
    /// Right-item appearance count before the decision was applied.
    previous_right_appearances: u64,
    /// Total completed comparisons before the decision was applied.
    previous_comparisons: u64,
}

/// In-memory ranking session state for the current run of the application.
pub struct AppState {
    /// All rankable entries in stable identifier order.
    entries: Vec<Entry>,
    /// Matchup currently shown to the user.
    current_matchup: Matchup,
    /// Decision history used to support undo.
    history: Vec<DecisionRecord>,
    /// Number of completed comparisons in the current session.
    comparisons: u64,
    /// Pseudorandom generator used for matchup selection.
    rng: StdRng,
}

impl AppState {
    /// Creates a new ranking session with imported Elo values and a first matchup.
    pub fn new(items: Vec<Item>) -> Self {
        Self::with_rng_seed(items, rand::random())
    }

    /// Creates a new ranking session with a deterministic RNG seed for testing.
    fn with_rng_seed(items: Vec<Item>, seed: u64) -> Self {
        let entries = items
            .into_iter()
            .map(|item| Entry {
                id: item.id,
                name: item.name,
                rating: item.initial_rating,
                appearances: 0,
            })
            .collect::<Vec<_>>();

        let mut app = Self {
            entries,
            current_matchup: Matchup {
                left_id: 0,
                right_id: 1,
            },
            history: Vec::new(),
            comparisons: 0,
            rng: StdRng::seed_from_u64(seed),
        };
        app.current_matchup = app.next_matchup();
        app
    }

    /// Returns the entry currently displayed in the left pane.
    pub fn left_entry(&self) -> &Entry {
        &self.entries[self.current_matchup.left_id]
    }

    /// Returns the entry currently displayed in the right pane.
    pub fn right_entry(&self) -> &Entry {
        &self.entries[self.current_matchup.right_id]
    }

    /// Returns the total number of completed comparisons.
    pub fn comparisons(&self) -> u64 {
        self.comparisons
    }

    /// Applies the user's choice, updates Elo values, stores undo history, and advances.
    pub fn choose(&mut self, side: Side) {
        let matchup = self.current_matchup;
        let (winner_id, loser_id) = match side {
            Side::Left => (matchup.left_id, matchup.right_id),
            Side::Right => (matchup.right_id, matchup.left_id),
        };

        let record = DecisionRecord {
            matchup,
            previous_left_rating: self.entries[matchup.left_id].rating,
            previous_right_rating: self.entries[matchup.right_id].rating,
            previous_left_appearances: self.entries[matchup.left_id].appearances,
            previous_right_appearances: self.entries[matchup.right_id].appearances,
            previous_comparisons: self.comparisons,
        };

        let (winner_rating, loser_rating) = update_ratings(
            self.entries[winner_id].rating,
            self.entries[loser_id].rating,
        );
        self.entries[winner_id].rating = winner_rating;
        self.entries[loser_id].rating = loser_rating;
        self.entries[matchup.left_id].appearances += 1;
        self.entries[matchup.right_id].appearances += 1;
        self.comparisons += 1;
        self.history.push(record);
        self.current_matchup = self.next_matchup();
    }

    /// Skips the current matchup without changing Elo, history, or comparison count.
    pub fn skip(&mut self) {
        self.current_matchup = self.next_matchup();
    }

    /// Restores the most recent decision if one exists.
    pub fn undo(&mut self) -> bool {
        let Some(record) = self.history.pop() else {
            return false;
        };

        self.entries[record.matchup.left_id].rating = record.previous_left_rating;
        self.entries[record.matchup.right_id].rating = record.previous_right_rating;
        self.entries[record.matchup.left_id].appearances = record.previous_left_appearances;
        self.entries[record.matchup.right_id].appearances = record.previous_right_appearances;
        self.comparisons = record.previous_comparisons;
        self.current_matchup = record.matchup;
        true
    }

    /// Returns a cloned ranking list sorted by rating descending, then by stable tiebreakers.
    pub fn final_rankings(&self) -> Vec<Entry> {
        let mut rankings = self.entries.clone();
        rankings.sort_by(|left, right| {
            right
                .rating
                .total_cmp(&left.rating)
                .then_with(|| left.name.cmp(&right.name))
                .then_with(|| left.id.cmp(&right.id))
        });
        rankings
    }

    /// Chooses the next matchup using a coverage-biased random strategy.
    fn next_matchup(&mut self) -> Matchup {
        let mut indices = (0..self.entries.len()).collect::<Vec<_>>();
        indices.shuffle(&mut self.rng);

        let min_appearances = indices
            .iter()
            .map(|&index| self.entries[index].appearances)
            .min()
            .unwrap_or(0);

        let mut primary_pool = indices
            .iter()
            .copied()
            .filter(|&index| self.entries[index].appearances <= min_appearances + 1)
            .collect::<Vec<_>>();

        if primary_pool.len() < 2 {
            primary_pool = indices.clone();
        }

        let left_id = choose_index(&primary_pool, &mut self.rng);
        let mut right_pool = primary_pool
            .into_iter()
            .filter(|&index| index != left_id)
            .collect::<Vec<_>>();

        if right_pool.is_empty() {
            right_pool = indices
                .into_iter()
                .filter(|&index| index != left_id)
                .collect();
        }

        let right_id = choose_index(&right_pool, &mut self.rng);
        Matchup { left_id, right_id }
    }
}

/// Selects one index uniformly at random from the provided pool.
fn choose_index(pool: &[usize], rng: &mut StdRng) -> usize {
    let position = rng.gen_range(0..pool.len());
    pool[position]
}

#[cfg(test)]
mod tests {
    use super::{AppState, Side};
    use crate::items::Item;

    /// Builds a small deterministic item list for app-state tests.
    fn sample_items() -> Vec<Item> {
        vec![
            Item {
                id: 0,
                name: "alpha".to_owned(),
                initial_rating: 1500.0,
            },
            Item {
                id: 1,
                name: "beta".to_owned(),
                initial_rating: 1500.0,
            },
            Item {
                id: 2,
                name: "gamma".to_owned(),
                initial_rating: 1500.0,
            },
        ]
    }

    /// Confirms that imported starting ratings are preserved for a resumed session.
    #[test]
    fn preserves_imported_initial_ratings() {
        let items = vec![
            Item {
                id: 0,
                name: "alpha".to_owned(),
                initial_rating: 1610.0,
            },
            Item {
                id: 1,
                name: "beta".to_owned(),
                initial_rating: 1420.0,
            },
        ];

        let app = AppState::with_rng_seed(items, 3);
        let rankings = app.final_rankings();

        assert_eq!(rankings[0].name, "alpha");
        assert_eq!(rankings[0].rating, 1610.0);
        assert_eq!(rankings[1].name, "beta");
        assert_eq!(rankings[1].rating, 1420.0);
        assert_eq!(app.comparisons(), 0);
    }

    /// Confirms that making and undoing a choice updates the comparison counter correctly.
    #[test]
    fn choice_updates_comparisons_and_history() {
        let mut app = AppState::with_rng_seed(sample_items(), 7);
        let before = app.comparisons();

        app.choose(Side::Left);

        assert_eq!(app.comparisons(), before + 1);
        assert!(app.undo());
        assert_eq!(app.comparisons(), before);
    }

    /// Confirms that undo restores the previously displayed matchup and per-entry state.
    #[test]
    fn undo_restores_previous_state() {
        let mut app = AppState::with_rng_seed(sample_items(), 2);
        let original_left = app.left_entry().clone();
        let original_right = app.right_entry().clone();

        app.choose(Side::Right);
        assert!(app.undo());

        assert_eq!(app.left_entry().id, original_left.id);
        assert_eq!(app.right_entry().id, original_right.id);
        assert_eq!(app.left_entry().rating, original_left.rating);
        assert_eq!(app.right_entry().rating, original_right.rating);
        assert_eq!(app.left_entry().appearances, original_left.appearances);
        assert_eq!(app.right_entry().appearances, original_right.appearances);
    }

    /// Confirms that matchup generation never pairs an item against itself.
    #[test]
    fn matchup_never_uses_same_item_twice() {
        let app = AppState::with_rng_seed(sample_items(), 13);
        assert_ne!(app.left_entry().id, app.right_entry().id);
    }

    /// Confirms that final rankings are returned in descending Elo order.
    #[test]
    fn final_rankings_sort_descending() {
        let mut app = AppState::with_rng_seed(sample_items(), 11);

        for _ in 0..4 {
            app.choose(Side::Left);
        }

        let rankings = app.final_rankings();
        for window in rankings.windows(2) {
            assert!(window[0].rating >= window[1].rating);
        }
    }

    /// Confirms that skipping advances without affecting comparisons or ratings.
    #[test]
    fn skip_advances_without_changing_rankings() {
        let mut app = AppState::with_rng_seed(sample_items(), 17);
        let before_rankings = app.final_rankings();
        let before_comparisons = app.comparisons();

        app.skip();

        assert_eq!(app.comparisons(), before_comparisons);
        let after_rankings = app.final_rankings();
        assert_eq!(after_rankings.len(), before_rankings.len());
        for (before, after) in before_rankings.iter().zip(after_rankings.iter()) {
            assert_eq!(before.id, after.id);
            assert_eq!(before.rating, after.rating);
            assert_eq!(before.appearances, after.appearances);
        }
    }
}
