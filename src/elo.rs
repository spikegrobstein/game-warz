//! Elo rating constants and update helpers.

/// Default starting Elo rating for every item.
pub const INITIAL_RATING: f64 = 1500.0;

/// Fixed K-factor used for all Elo updates.
pub const K_FACTOR: f64 = 32.0;

/// Applies a single Elo result where the first rating wins and the second rating loses.
pub fn update_ratings(winner_rating: f64, loser_rating: f64) -> (f64, f64) {
    let winner_expected = expected_score(winner_rating, loser_rating);
    let loser_expected = expected_score(loser_rating, winner_rating);

    (
        winner_rating + K_FACTOR * (1.0 - winner_expected),
        loser_rating + K_FACTOR * (0.0 - loser_expected),
    )
}

/// Computes the expected score for one rating against another.
fn expected_score(rating: f64, opponent_rating: f64) -> f64 {
    1.0 / (1.0 + 10_f64.powf((opponent_rating - rating) / 400.0))
}

#[cfg(test)]
mod tests {
    use super::update_ratings;

    /// Confirms that a winner gains Elo while the loser drops.
    #[test]
    fn winner_gains_and_loser_loses_rating() {
        let (winner, loser) = update_ratings(1500.0, 1500.0);
        assert!(winner > 1500.0);
        assert!(loser < 1500.0);
    }

    /// Confirms that equal-rating updates are symmetric around the starting value.
    #[test]
    fn updates_are_symmetric() {
        let (winner, loser) = update_ratings(1500.0, 1500.0);
        assert!((winner - 1500.0) - (1500.0 - loser) < 1e-9);
    }
}
