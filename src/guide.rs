use crate::{
    cards::{Card, Hand},
    counting::Tracker,
    deviations::Count,
    engine::{Action, Engine, Phase},
    strategy::Recommendation,
    text::{Cash, Text},
    training::{Mode, Policy},
    wager_practice::{self, Choice},
};
use core::fmt::Write;

pub(crate) struct BetHint {
    pub action: Text<40>,
    pub approach: Option<&'static str>,
}

impl BetHint {
    pub(crate) fn line(&self) -> Text<60> {
        let mut line = Text::new();
        if let Some(approach) = self.approach {
            let _ = write!(line, "{approach} / ");
        }
        let _ = line.write_str(self.action.as_str());
        line
    }
}

pub(crate) fn predeal_wager(
    game: &Engine,
    tracker: &Tracker,
    mode: Mode,
    policy: Policy,
) -> Option<BetHint> {
    if mode != Mode::Guide || !matches!(game.phase, Phase::Ready | Phase::Result) {
        return None;
    }
    let mut label = Text::new();
    if game.bankroll < game.rules.minimum {
        let _ = label.write_str("Refill first");
        return Some(BetHint {
            action: label,
            approach: None,
        });
    }
    if game.needs_shuffle() {
        let _ = label.write_str("Shuffle first");
        return Some(BetHint {
            action: label,
            approach: None,
        });
    }
    let index = if policy == Policy::HiLo {
        if tracker.shoe_number() != game.shoe_number {
            return None;
        }
        let count = Count {
            running: tracker.running_count(),
            undealt: game.total_cards().saturating_sub(game.position) as u16,
            decks: tracker.decks(),
            observed: tracker.observed_count(),
            shoe: tracker.shoe_number(),
        };
        count.integer_true_count(game.rules)?
    } else {
        0
    };
    if let Choice::Wager(amount) = wager_practice::guide_choice(game.rules, game.bankroll, index)? {
        let direction = match amount.cmp(&game.selected_bet) {
            core::cmp::Ordering::Less => "Lower to",
            core::cmp::Ordering::Equal => "Keep",
            core::cmp::Ordering::Greater => "Raise to",
        };
        let _ = write!(label, "{direction} {}", Cash(amount, false));
        return Some(BetHint {
            action: label,
            approach: Some(if policy == Policy::HiLo {
                "Example bet"
            } else {
                "Flat bet"
            }),
        });
    }
    None
}

pub fn short_reason(hand: &Hand, up: Card, advice: Recommendation) -> &'static str {
    if advice.explanation.contains("Only this permitted") {
        return "Only legal\nfallback";
    }
    if advice.explanation.contains("Doubling is unavailable") {
        return if advice.best == Action::Stand {
            "No double;\nkeep this\nsoft total"
        } else {
            "No double;\ntake a card"
        };
    }
    match advice.best {
        Action::Surrender => "Lose only\nhalf the bet",
        Action::Split => match hand.cards()[0].value() {
            8 => "Avoid a\nhard 16",
            11 => "Two strong\nace starts",
            4 => "Can double\nafter split",
            9 => "Better as\ntwo hands\nthan one 18",
            _ => "Better as\ntwo hands vs\nthis upcard",
        },
        Action::Double => {
            if hand.soft() {
                "Ace keeps\none draw\nflexible"
            } else if hand.total() == 11 {
                "Strong 11:\none card to\nwin more"
            } else {
                "Good total;\nbet more vs\nthis upcard"
            }
        }
        Action::Stand => {
            if hand.soft() {
                "Keep this\nstrong soft\ntotal"
            } else if hand.total() >= 17 {
                "Hard 17+;\nextra cards\nrisk a bust"
            } else {
                "Let dealer\nrisk a bust"
            }
        }
        Action::Hit => {
            if hand.soft() {
                "Ace can\ncount as 1;\nno bust yet"
            } else if hand.total() == 12 {
                "12 is weak\noutside\n4-6 upcards"
            } else if hand.total() >= 13 && up.value() >= 7 {
                "Dealer is\nstrong; try\nto improve"
            } else {
                "Low total;\ntake a card"
            }
        }
    }
}
pub const fn insurance_reason() -> &'static str {
    "Basic chart:\ndecline the\nside bet"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Rules;

    fn decision(game: &Engine, count: &Tracker, policy: Policy) -> Text<60> {
        predeal_wager(game, count, Mode::Guide, policy)
            .unwrap()
            .line()
    }

    #[test]
    fn predeal_advice_is_example_or_flat_and_respects_limits_and_funds() {
        let mut game = Engine::new(2, Rules::default()).unwrap();
        assert!(game.buy_in(100_000));
        assert!(game.cut(104));
        assert!(game.set_bet(500));
        let mut tracker = Tracker::default();
        tracker.ensure_shoe(6, game.shoe_number);
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Example bet / Keep $5"
        );

        // An exact exposed RC +6 at this checkpoint has integer TC +1.
        game.position = 7;
        for i in 1..=6 {
            tracker.observe(i, Card::from_id(1).unwrap());
        }
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Example bet / Raise to $10"
        );
        assert!(game.set_bet(2_500));
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Example bet / Lower to $10"
        );
        assert_eq!(
            decision(&game, &tracker, Policy::Basic).as_str(),
            "Flat bet / Lower to $5"
        );

        game.rules.maximum = 500;
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Example bet / Lower to $5"
        );
        game.rules.maximum = 50_000;
        game.bankroll = 799;
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Example bet / Lower to $5"
        );
        game.bankroll = 499;
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Refill first"
        );
        assert_eq!(game.selected_bet, 2_500);
    }

    #[test]
    fn predeal_advice_requires_guide_ready_state_and_matching_shoe() {
        let mut game = Engine::new(5, Rules::default().with_decks(1).unwrap()).unwrap();
        game.buy_in(100_000);
        let mut tracker = Tracker::default();
        tracker.ensure_shoe(1, game.shoe_number);
        assert!(predeal_wager(&game, &tracker, Mode::Guide, Policy::HiLo).is_none());
        assert!(game.cut(10));
        assert!(game.set_bet(500));
        assert!(predeal_wager(&game, &tracker, Mode::Test, Policy::HiLo).is_none());
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Example bet / Keep $5"
        );
        tracker.ensure_shoe(1, game.shoe_number + 1);
        assert!(predeal_wager(&game, &tracker, Mode::Guide, Policy::HiLo).is_none());
        game.position = game.rules.cut_marker();
        assert_eq!(
            decision(&game, &tracker, Policy::HiLo).as_str(),
            "Shuffle first"
        );
        game.phase = Phase::Player;
        assert!(predeal_wager(&game, &tracker, Mode::Guide, Policy::HiLo).is_none());
    }
}
