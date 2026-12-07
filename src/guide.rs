use crate::{
    cards::{Card, Hand},
    engine::Action,
    rules::Rules,
    strategy::{self, Recommendation},
    text::Text,
};
use core::fmt::Write;

/// Dealer columns are values, with 11 representing an ace.
pub const DEALER_VALUES: [u8; 10] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

/// Compact dealer-column ranges, preserving every gap. Bits above the ten
/// supported columns are ignored; an empty mask produces empty text.
pub fn dealer_ranges(mask: u16) -> Text<32> {
    const LABELS: [&str; 10] = ["2", "3", "4", "5", "6", "7", "8", "9", "10", "A"];
    let mut text = Text::new();
    let mut column = 0;
    while column < DEALER_VALUES.len() {
        if mask & (1 << column) == 0 {
            column += 1;
            continue;
        }
        let first = column;
        while column + 1 < DEALER_VALUES.len() && mask & (1 << (column + 1)) != 0 {
            column += 1;
        }
        // Even ten separate labels with commas fit in 32 ASCII bytes.
        if !text.as_str().is_empty() {
            let _ = text.write_str(",");
        }
        let _ = text.write_str(LABELS[first]);
        if column != first {
            let _ = text.write_str("-");
            let _ = text.write_str(LABELS[column]);
        }
        column += 1;
    }
    text
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowKind {
    Hard(u16),
    Soft(u16),
    Pair(u8),
}

/// The basic-strategy row for this exact hand, rules and available actions.
///
/// This is deliberately separate from the live Hi-Lo recommendation: a count
/// exception may override the current basic cell. It does not evaluate unseen
/// cards, shoe composition or hypothetical counts for other dealer upcards.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChartRow {
    pub kind: RowKind,
    pub actions: [Action; 10],
    /// Index into `DEALER_VALUES`, rather than a card rank or ID.
    pub current: u8,
    /// Normalized live availability, including funding and split restrictions.
    pub legal_mask: u8,
}

/// Stable teaching order: optional actions first, then stand/hit fallbacks.
pub const TEACHING_ACTIONS: [Action; 5] = [
    Action::Split, Action::Surrender, Action::Double, Action::Stand, Action::Hit,
];

pub fn compact_action_name(action: Action) -> &'static str {
    if matches!(action, Action::Surrender) { "SURR" } else { crate::table::action_name(action) }
}

impl ChartRow {
    #[inline(never)]
    pub fn context(&self) -> Text<32> {
        let mut text = Text::new();
        match self.kind {
            RowKind::Hard(total) => { let _ = write!(text, "HARD {total}"); }
            RowKind::Soft(total) => { let _ = write!(text, "SOFT {total}"); }
            RowKind::Pair(11) => { let _ = text.write_str("PAIR As"); }
            RowKind::Pair(value) => { let _ = write!(text, "PAIR {value}s"); }
        }
        let _ = write!(text, " vs {}", dealer_ranges(1 << self.current).as_str());
        text
    }

    pub fn group_line(&self, action: Action) -> Text<48> {
        let mut text = Text::new();
        let _ = text.write_str(crate::table::action_name(action));
        let _ = text.write_str(" ");
        let _ = text.write_str(dealer_ranges(self.action_mask(action)).as_str());
        text
    }

    #[inline(never)]
    pub fn compact_group_line(&self, action: Action) -> Text<48> {
        let mut text = Text::new();
        let _ = text.write_str(compact_action_name(action));
        let _ = text.write_str(" ");
        let _ = text.write_str(dealer_ranges(self.action_mask(action)).as_str());
        text
    }

    /// Plain dealer ranks: face cards are explicit; Ace is never a mysterious range endpoint.
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    pub fn dealer_words(mask: u16) -> Text<64> {
        const LABELS: [&str;10] = ["2","3","4","5","6","7","8","9","10","Ace"];
        let mut parts = [const { Text::<24>::new() };10];
        let mut n=0;let mut i=0;
        while i<10 {
            if mask & (1<<i)==0 { i+=1;continue; }
            let first=i;
            while i+1<8 && mask & (1<<(i+1))!=0 { i+=1; }
            let _=parts[n].write_str(LABELS[first]);
            if i!=first { let _=parts[n].write_str("-").and_then(|_|parts[n].write_str(LABELS[i])); }
            n+=1;i+=1;
        }
        let mut text=Text::new();
        for (i,p) in parts.iter().take(n).enumerate() {
            if i>0 { let _=text.write_str(","); }
            let _=text.write_str(p.as_str());
        }
        text
    }

    /// Stable teaching order: specific conditions first, a single catch-all
    /// last. The bit mask marks the current dealer case, wherever it falls.
    #[inline(never)]
    #[cfg_attr(target_arch = "xtensa", optimize(size))]
    pub fn learning_lines(&self,best:Action,width:i32)->([Text<64>;5],u8) {
        let mut lines=[const{Text::new()};5];let mut at=0;let mut active=0u8;
        let groups=TEACHING_ACTIONS.iter().filter(|&&a|self.action_mask(a)!=0).count();
        let mut remaining=groups;
        for action in TEACHING_ACTIONS {
            let mask=self.action_mask(action);if mask==0{continue;}
            let first=at;
            if groups==1 {let _=lines[at].write_str("Always");}
            else if remaining==1 {let _=lines[at].write_str(crate::table::action_name(action)).and_then(|_|lines[at].write_str(" all others"));}
            else {
                if action==best {let _=lines[at].write_str("vs ").and_then(|_|lines[at].write_str(Self::dealer_words(mask).as_str()));}
                else {let _=lines[at].write_str(crate::table::action_name(action)).and_then(|_|lines[at].write_str(" vs ")).and_then(|_|lines[at].write_str(Self::dealer_words(mask).as_str()));}
                if crate::render::guide_text_width(lines[at].as_str(),9)>width {
                    lines[at].clear();
                    if action==best {let _=lines[at].write_str("Against");}
                    else {let _=lines[at].write_str(crate::table::action_name(action)).and_then(|_|lines[at].write_str(" vs"));}
                    at+=1;
                    let _=lines[at].write_str(Self::dealer_words(mask).as_str());
                }
            }
            if action==best {for i in first..=at {active|=1<<i;}}
            at+=1;remaining-=1;
        }
        (lines,active)
    }

    pub fn summary(&self) -> Text<128> {
        let mut text = Text::new();
        for action in TEACHING_ACTIONS {
            if self.action_mask(action) == 0 { continue; }
            if !text.as_str().is_empty() { let _ = text.write_str(" / "); }
            let _ = text.write_str(self.group_line(action).as_str());
        }
        text
    }

    /// Keep useful pair restrictions. Double availability already shapes the
    /// teaching row; a separate negative label adds no decision to learn.
    pub fn availability_note(&self, hand: &Hand, rules: Rules) -> Option<&'static str> {
        if hand.split_aces { return Some("SPLIT ACES"); }
        let blocked = |action: Action| self.legal_mask & action.bit() == 0
            && chart_row(hand, Card::TWO, self.legal_mask | action.bit(), rules)
                .is_some_and(|permitted| permitted.action_mask(action) != 0);
        if blocked(Action::Split) { Some("NO SPLIT") }
        else { None }
    }

    /// Dealer-column bits for one action; disjoint ranges remain disjoint.
    #[inline(never)]
    pub fn action_mask(&self, action: Action) -> u16 {
        self.actions.iter().enumerate().fold(0, |mask, (i, &a)| {
            mask | if a == action { 1 << i } else { 0 }
        })
    }

    pub fn current_action(&self) -> Action {
        self.actions[self.current as usize]
    }
}

/// Derive a teaching row from the same public policy used for a live decision.
/// The caller supplies the live legal mask; hypothetical dealer columns keep
/// that same hand/funding context. In particular, a multi-card hand does not
/// acquire a double or surrender, and an unfunded pair does not acquire a split.
pub fn chart_row(hand: &Hand, up: Card, legal: u8, rules: Rules) -> Option<ChartRow> {
    let first = strategy::recommend(hand, Card::TWO, legal, rules)?;
    let mut actions = [first.best; 10];
    for (column, &value) in DEALER_VALUES.iter().enumerate().skip(1) {
        let id = if value == 11 { 12 } else { value - 2 };
        let dealer = Card::from_id(id)?;
        actions[column] = strategy::recommend(hand, dealer, legal, rules)?.best;
    }
    let kind = if hand.count() == 2 && hand.cards()[0].value() == hand.cards()[1].value() {
        RowKind::Pair(hand.cards()[0].value())
    } else if hand.soft() {
        RowKind::Soft(hand.total())
    } else {
        RowKind::Hard(hand.total())
    };
    Some(ChartRow {
        kind,
        actions,
        current: up.value() - 2,
        legal_mask: strategy::normalized_mask(hand, legal, rules),
    })
}

/// A teaching row at one fixed, publicly known count. Each dealer column calls
/// the actual Hi-Lo policy; no hidden cards or future outcomes are consulted.
/// The returned bits record which count aids the changed teaching cells reveal.
#[inline(never)]
pub fn counted_chart_row(hand:&Hand,up:Card,legal:u8,rules:Rules,count:crate::deviations::Count)->Option<(ChartRow,u8)> {
    let mut row=chart_row(hand,up,legal,rules)?;let mut aids=0;
    for (i,&value) in DEALER_VALUES.iter().enumerate() {
        let dealer=Card::from_id(if value==11 {12}else{value-2})?;
        let advice=crate::deviations::recommend(hand,dealer,legal,rules,count);
        row.actions[i]=advice.play?.best;
        if let Some(change)=advice.change {
            aids|=match change.threshold {
                crate::deviations::Threshold::PositiveRunning|crate::deviations::Threshold::NegativeRunning=>1,
                _=>4,
            };
        }
    }
    Some((row,aids))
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
    use crate::{
        cards::{Outcome, UNKNOWN_POSITION},
        deviations::{self, Count},
        rules::Profile,
    };
    use Action::{Double, Hit, Split, Stand, Surrender};

    const ALL: u8 = 31;

    fn card(rank: u8) -> Card {
        Card::from_id(rank - 2).unwrap()
    }

    fn hand(ranks: &[u8]) -> Hand {
        let mut h = Hand::EMPTY;
        for &rank in ranks {
            assert!(h.add(card(rank), UNKNOWN_POSITION));
        }
        h
    }

    fn row(h: &Hand, rules: Rules) -> ChartRow {
        chart_row(h, card(6), ALL, rules).unwrap()
    }

    fn assert_groups(row: ChartRow, groups: &[(Action, &[u8])]) {
        let mut covered = 0;
        for action in Action::ALL {
            let expected = groups
                .iter()
                .filter(|&&(a, _)| a == action)
                .flat_map(|&(_, values)| values)
                .fold(0, |mask, &value| mask | 1 << (value - 2));
            assert_eq!(row.action_mask(action), expected, "{action:?}");
            assert_eq!(covered & expected, 0);
            covered |= expected;
        }
        assert_eq!(covered, 0x3ff);
    }

    #[test]
    fn compact_dealer_ranges_preserve_holes_tens_and_aces() {
        for (values, expected) in [
            (&[4, 5, 6][..], "4-6"),
            (&[2, 3, 7, 8, 9, 10, 11], "2-3,7-A"),
            (&[2, 3, 4, 5, 6, 8, 9], "2-6,8-9"),
            (&[7, 10, 11], "7,10-A"),
            (&[2, 4, 6, 8, 10], "2,4,6,8,10"),
            (&[10], "10"),
            (&[11], "A"),
            (&DEALER_VALUES, "2-A"),
            (&[], ""),
        ] {
            let mask = values
                .iter()
                .fold(0, |mask, &value| mask | 1 << (value - 2));
            assert_eq!(dealer_ranges(mask).as_str(), expected);
            assert_eq!(dealer_ranges(mask | 0xfc00).as_str(), expected);
        }
    }

    #[test]
    fn all_1024_range_masks_round_trip_without_adding_dealer_cells() {
        let value = |s: &str| {
            if s == "A" {
                11
            } else {
                s.parse::<u8>().unwrap()
            }
        };
        for mask in 0..=0x3ff {
            let text = dealer_ranges(mask);
            let mut recovered = 0;
            for group in text.as_str().split(',').filter(|s| !s.is_empty()) {
                let (first, last) = group.split_once('-').map_or_else(
                    || (value(group), value(group)),
                    |(a, b)| (value(a), value(b)),
                );
                assert!((2..=11).contains(&first) && (first..=11).contains(&last));
                for dealer in first..=last {
                    assert_eq!(recovered & (1 << (dealer - 2)), 0);
                    recovered |= 1 << (dealer - 2);
                }
            }
            assert_eq!(recovered, mask, "{}", text.as_str());
        }
    }

    #[test]
    fn supported_live_contexts_need_at_most_three_action_groups() {
        use crate::{
            engine::{Engine, Phase},
            rules::MAX_HANDS,
        };
        let mut checked = 0;
        let mut maximum = 0;
        for profile in Profile::ALL {
            for decks in [1, 6, 8] {
                let rules = Rules::for_profile(profile).with_decks(decks).unwrap();
                let mut game = Engine::new(1, rules).unwrap();
                game.phase = Phase::Player;
                game.active = 0;
                let mut check =
                    |mut h: Hand, split: bool, split_aces: bool, funded: bool, full: bool| {
                        h.bet = rules.minimum;
                        h.split = split;
                        h.split_aces = split_aces;
                        game.hands[0] = h;
                        game.hand_count = if full { MAX_HANDS } else { 1 };
                        game.bankroll = if funded { h.bet } else { 0 };
                        let legal = game.legal_mask();
                        if let Some(row) = chart_row(&h, card(6), legal, rules) {
                            checked += 1;
                            let groups = Action::ALL
                                .iter()
                                .filter(|&&a| row.action_mask(a) != 0)
                                .count();
                            maximum = maximum.max(groups);
                            assert!(
                                groups <= 3,
                                "{profile:?}/{decks}D {h:?}, legal {legal}: {:?}",
                                row.actions
                            );
                        }
                    };
                // Every two-card value composition, including the single-deck
                // pair exceptions, funding, the hand cap and split restrictions.
                for first in 2..=11 {
                    for second in 2..=11 {
                        let ranks = [
                            if first == 11 { 14 } else { first },
                            if second == 11 { 14 } else { second },
                        ];
                        for split in [false, true] {
                            for funded in [false, true] {
                                for full in [false, true] {
                                    check(hand(&ranks), split, false, funded, full);
                                    if split && first == 11 {
                                        check(hand(&ranks), true, true, funded, full);
                                    }
                                }
                            }
                        }
                        // For 3+ cards, policy depends only on hard/soft total:
                        // no pair, double or surrender remains. Three-card
                        // values cover every such policy-relevant total/type;
                        // extra cards introduce no further strategy branch.
                        for third in 2..=11 {
                            let h =
                                hand(&[ranks[0], ranks[1], if third == 11 { 14 } else { third }]);
                            for split in [false, true] {
                                check(h, split, false, true, false);
                            }
                        }
                    }
                }
            }
        }
        assert!(checked > 10_000);
        assert_eq!(maximum, 3);
        std::println!(
            "Guide row study: {checked} live legal contexts, maximum {maximum} action groups"
        );
    }

    #[test]
    fn hard_twelve_and_thirteen_teach_different_standing_ranges() {
        for decks in [1, 6, 8] {
            let rules = Rules::default().with_decks(decks).unwrap();
            let twelve = row(&hand(&[10, 2]), rules);
            assert_eq!(twelve.kind, RowKind::Hard(12));
            assert_groups(
                twelve,
                &[(Stand, &[4, 5, 6]), (Hit, &[2, 3, 7, 8, 9, 10, 11])],
            );
            let thirteen = row(&hand(&[10, 3]), rules);
            assert_eq!(thirteen.kind, RowKind::Hard(13));
            assert_groups(
                thirteen,
                &[(Stand, &[2, 3, 4, 5, 6]), (Hit, &[7, 8, 9, 10, 11])],
            );
        }
    }

    #[test]
    fn surrender_cells_follow_the_selected_rule_profile() {
        let h = hand(&[10, 5]);
        assert_groups(
            row(&h, Rules::default()),
            &[
                (Stand, &[2, 3, 4, 5, 6]),
                (Hit, &[7, 8, 9]),
                (Surrender, &[10, 11]),
            ],
        );
        assert_groups(
            row(&h, Rules::for_profile(Profile::SixS17)),
            &[
                (Stand, &[2, 3, 4, 5, 6]),
                (Hit, &[7, 8, 9, 11]),
                (Surrender, &[10]),
            ],
        );
        let no_surrender = row(&h, Rules::for_profile(Profile::SixNoSurrender));
        assert_eq!(no_surrender.legal_mask & Surrender.bit(), 0);
        assert_groups(
            no_surrender,
            &[(Stand, &[2, 3, 4, 5, 6]), (Hit, &[7, 8, 9, 10, 11])],
        );
    }

    #[test]
    fn soft_eighteen_changes_with_h17_and_double_availability() {
        let h = hand(&[14, 7]);
        let h17 = row(&h, Rules::default());
        assert_eq!(h17.kind, RowKind::Soft(18));
        assert_groups(
            h17,
            &[
                (Double, &[2, 3, 4, 5, 6]),
                (Stand, &[7, 8]),
                (Hit, &[9, 10, 11]),
            ],
        );
        assert_groups(
            row(&h, Rules::for_profile(Profile::SixS17)),
            &[
                (Double, &[3, 4, 5, 6]),
                (Stand, &[2, 7, 8]),
                (Hit, &[9, 10, 11]),
            ],
        );
        let unavailable =
            chart_row(&h, card(6), Hit.bit() | Stand.bit(), Rules::default()).unwrap();
        assert_eq!(unavailable.legal_mask & Double.bit(), 0);
        assert_groups(
            unavailable,
            &[(Stand, &[2, 3, 4, 5, 6, 7, 8]), (Hit, &[9, 10, 11])],
        );
    }

    #[test]
    fn unavailable_extra_bets_teach_the_relevant_fallback() {
        let rules = Rules::default();
        let fives = hand(&[5, 5]);
        let unfunded = chart_row(&fives, card(6), Hit.bit() | Stand.bit(), rules).unwrap();
        assert_eq!(unfunded.availability_note(&fives, rules), None);
        let one = rules.with_decks(1).unwrap();
        let eight = hand(&[2, 6]);
        let unfunded = chart_row(&eight, card(6), Hit.bit() | Stand.bit(), one).unwrap();
        assert_eq!(unfunded.availability_note(&eight, one), None);
        let nines = hand(&[9, 9]);
        let unfunded = chart_row(&nines, card(6), Hit.bit() | Stand.bit(), rules).unwrap();
        assert_eq!(unfunded.availability_note(&nines, rules), Some("NO SPLIT"));
        let tens = hand(&[10, 10]);
        let ordinary = chart_row(&tens, card(6), Hit.bit() | Stand.bit(), rules).unwrap();
        assert_eq!(ordinary.availability_note(&tens, rules), None);
    }

    #[test]
    fn three_card_guidance_teaches_the_play_without_a_no_double_label() {
        let rules = Rules::default();
        let nine = hand(&[2, 2, 5]);
        let nine_row = row(&nine, rules);
        assert_eq!(nine_row.kind, RowKind::Hard(9));
        assert_groups(nine_row, &[(Hit, &DEALER_VALUES)]);
        assert_eq!(nine_row.legal_mask & Double.bit(), 0);
        assert_eq!(nine_row.availability_note(&nine, rules), None);
        let (tips, active) = nine_row.learning_lines(Hit, 75);
        assert_eq!(tips[0].as_str(), "Always");
        assert_eq!(active, 1);
        assert!(tips[1..].iter().all(|tip| tip.as_str().is_empty()));

        let thirteen = hand(&[12, 2, 14]);
        let thirteen_row = row(&thirteen, rules);
        assert_eq!(thirteen_row.kind, RowKind::Hard(13));
        assert_groups(thirteen_row, &[(Stand, &[2, 3, 4, 5, 6]), (Hit, &[7, 8, 9, 10, 11])]);
        assert_eq!(thirteen_row.legal_mask & Double.bit(), 0);
        assert_eq!(thirteen_row.availability_note(&thirteen, rules), None);

        // Do not replace every low-total row with an unconditional hit.
        let two_card_nine = row(&hand(&[4, 5]), rules);
        assert_ne!(two_card_nine.action_mask(Double), 0);
        assert_ne!(two_card_nine.action_mask(Hit), 0);
    }

    #[test]
    fn multi_card_rows_do_not_teach_two_card_doubles_or_surrender() {
        let eleven = row(&hand(&[2, 3, 6]), Rules::default());
        assert_eq!(eleven.kind, RowKind::Hard(11));
        assert_eq!(eleven.legal_mask, Hit.bit() | Stand.bit());
        assert_groups(eleven, &[(Hit, &DEALER_VALUES)]);
        let soft = row(&hand(&[14, 2, 5]), Rules::default());
        assert_eq!(soft.kind, RowKind::Soft(18));
        assert_groups(
            soft,
            &[(Stand, &[2, 3, 4, 5, 6, 7, 8]), (Hit, &[9, 10, 11])],
        );
        assert_groups(
            row(&hand(&[10, 2, 4]), Rules::default()),
            &[(Stand, &[2, 3, 4, 5, 6]), (Hit, &[7, 8, 9, 10, 11])],
        );
    }

    #[test]
    fn pair_nines_keep_disjoint_split_ranges_and_actual_pair_identity() {
        let h = hand(&[9, 9]);
        let nine = row(&h, Rules::default());
        assert_eq!(nine.kind, RowKind::Pair(9));
        assert_groups(
            nine,
            &[(Split, &[2, 3, 4, 5, 6, 8, 9]), (Stand, &[7, 10, 11])],
        );
        let unfunded = chart_row(&h, card(8), Hit.bit() | Stand.bit(), Rules::default()).unwrap();
        assert_eq!(unfunded.kind, RowKind::Pair(9));
        assert_eq!(unfunded.legal_mask & Split.bit(), 0);
        assert_groups(unfunded, &[(Stand, &DEALER_VALUES)]);
    }

    #[test]
    fn single_deck_composition_and_das_are_not_replaced_by_shoe_slogans() {
        let single = Rules::for_profile(Profile::SixNoSurrender)
            .with_decks(1)
            .unwrap();
        let sevens = chart_row(&hand(&[7, 7]), card(10), ALL, single).unwrap();
        assert_eq!(sevens.kind, RowKind::Pair(7));
        assert_eq!(sevens.current_action(), Stand);
        assert_eq!(
            chart_row(&hand(&[10, 4]), card(10), ALL, single)
                .unwrap()
                .current_action(),
            Hit
        );
        assert_eq!(
            chart_row(&hand(&[7, 7]), card(10), ALL, Rules::default())
                .unwrap()
                .current_action(),
            Hit
        );
        let fours = hand(&[4, 4]);
        assert_eq!(
            chart_row(
                &fours,
                card(4),
                ALL,
                Rules::default().with_decks(1).unwrap()
            )
            .unwrap()
            .current_action(),
            Split
        );
        assert_eq!(
            chart_row(&fours, card(4), ALL, Rules::default())
                .unwrap()
                .current_action(),
            Hit
        );
        let no_das = row(&fours, Rules::for_profile(Profile::SixNoDas));
        assert_groups(no_das, &[(Hit, &DEALER_VALUES)]);
    }

    #[test]
    fn split_context_removes_das_surrender_and_split_ace_draws() {
        let mut h = hand(&[14, 7]);
        h.split = true;
        let no_das = row(&h, Rules::for_profile(Profile::SixNoDas));
        assert_eq!(no_das.legal_mask & (Double.bit() | Surrender.bit()), 0);
        assert_groups(
            no_das,
            &[(Stand, &[2, 3, 4, 5, 6, 7, 8]), (Hit, &[9, 10, 11])],
        );
        let mut aces = hand(&[14, 14]);
        aces.split = true;
        aces.split_aces = true;
        let locked = row(&aces, Rules::default());
        assert_eq!(locked.kind, RowKind::Pair(11));
        assert_eq!(locked.legal_mask, Stand.bit());
        assert_groups(locked, &[(Stand, &DEALER_VALUES)]);
    }

    #[test]
    fn dealer_ten_faces_and_ace_use_the_correct_columns() {
        let h = hand(&[10, 6]);
        for rank in [10, 11, 12, 13] {
            let chart = chart_row(&h, card(rank), ALL, Rules::default()).unwrap();
            assert_eq!(chart.current, 8);
            assert_eq!(chart.current_action(), Surrender);
        }
        let ace = chart_row(&h, card(14), ALL, Rules::default()).unwrap();
        assert_eq!(ace.current, 9);
        assert_eq!(ace.current_action(), Surrender);
        assert_eq!(core::mem::size_of::<ChartRow>(), 16);
    }

    #[test]
    fn live_hilo_exception_stays_separate_from_the_basic_row() {
        let rules = Rules::default();
        let h = hand(&[10, 2]);
        let before = h;
        let up = card(3);
        let count = Count {
            running: 6,
            undealt: 156,
            decks: 6,
            observed: 156,
            shoe: 1,
        };
        let base = chart_row(&h, up, ALL, rules).unwrap();
        let counted = deviations::recommend(&h, up, ALL, rules, count);
        assert_eq!(base.current_action(), Hit);
        assert_eq!(counted.play.unwrap().best, Stand);
        assert!(counted.change.is_some());
        assert_eq!(chart_row(&h, up, ALL, rules).unwrap(), base);
        assert_eq!(h, before);
    }

    #[test]
    fn unavailable_decisions_do_not_produce_a_teaching_row() {
        let mut h = hand(&[10, 2]);
        assert!(chart_row(&h, card(6), 0, Rules::default()).is_none());
        h.done = true;
        assert!(chart_row(&h, card(6), ALL, Rules::default()).is_none());
        h.done = false;
        h.outcome = Outcome::Win;
        assert!(chart_row(&h, card(6), ALL, Rules::default()).is_none());
        assert!(chart_row(&hand(&[10]), card(6), ALL, Rules::default()).is_none());
        assert!(chart_row(&hand(&[14, 10]), card(6), ALL, Rules::default()).is_none());
        let invalid = Rules { decks: 2, ..Rules::default() };
        assert!(chart_row(&hand(&[10, 2]), card(6), ALL, invalid).is_none());
    }
}
