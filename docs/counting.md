# Hi-Lo in the trainer

[Blackjack Trainer mini wiki](wiki.md) · [Basic strategy](basic-strategy.md) · [Compare betting strategies](long-run-ev-guide.md)

Basic strategy starts with your hand, the dealer’s upcard, and the table rules. Hi-Lo keeps that starting point and uses the count to change certain plays and choose a wager before the deal.

## Add the exposed cards

Open **Charts & guide → Counting guide** for card tags, true count and a worked conversion.

| Exposed rank | Add to the running count |
| --- | ---: |
| 2, 3, 4, 5, 6 | +1 |
| 7, 8, 9 | 0 |
| 10, J, Q, K, A | −1 |

Start at zero when a new shoe begins. Add each exposed card once, including the dealer’s hole card when it turns over. The unseen burn and any face-down cards contribute no visible tag. The running count carries across hands until the next shuffle.

For example, revealing **5, K, 2, 9, 6** changes the count by **+1 − 1 + 1 + 0 + 1 = +2**.

## Convert to true count

Divide the running count by the decks remaining. The trainer can use the actual number of undealt cards divided by 52. In a decks-remaining drill, you practice estimating that quantity yourself. The whole-number index for playing and betting drops the fractional part toward zero.

| Running count | Decks remaining | Division | Whole count used |
| ---: | ---: | ---: | ---: |
| +8 | 4 | +2.0 | +2 |
| +8 | 2 | +4.0 | +4 |
| −5 | 2 | −2.5 | −2 |

Seeing the same +8 with two decks left gives a higher true count than with four left. The advantage of the remaining cards is concentrated in fewer cards.

In **Guide**, RC means running count and TC means true count. To practice without seeing them at the table, change **Training → Live counts**. Under **Training → Practice → Counting**, choose running count, decks remaining, or true count. Grey or Right lowers the answer, Blue or Left raises it, and both together submit.

One-deck Guide uses one-deck basic strategy. The running and true counts are still available, and the published Hi-Lo deviations apply to six- and eight-deck shoes.

## Choose the wager before the deal

Open **Charts & guide → Betting guide** for the steps, example ramp and insurance. The ramp uses these multiples of the table minimum. With a $5 minimum, +2 calls for four units, or $20. The trainer’s bet-sizing reference also checks table limits and available chips.

| Screen | M5Stack StickS3 | Waveshare 1.75C |
| --- | :---: | :---: |
| Bet sizing steps | <a href="media/reference/betting-steps-sticks3.png"><img src="media/reference/betting-steps-sticks3.png" alt="StickS3 Bet sizing steps" width="280"></a> | <a href="media/reference/betting-steps-waveshare.png"><img src="media/reference/betting-steps-waveshare.png" alt="Waveshare Bet sizing steps" width="280"></a> |

| Whole true count | 0 or below | +1 | +2 | +3 | +4 or higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Units | 1 | 2 | 4 | 8 | 12 |
| Bet with a $5 minimum | $5 | $10 | $20 | $40 | $60 |

Use **Training → Practice → Bet sizing** to try this before a real round in the game. The ramp is the trainer’s example policy. See how its average, median, and downside differ in the [bankroll simulation](long-run-ev-guide.md).

## Know when the move changes

With **Training → Strategy → Hi-Lo**, Guide starts with basic strategy and applies the in-game count indices. Use the current exposed count when making the play. **RC > 0** and **RC < 0** refer to the running count itself. All other thresholds below use the whole true count.

When the dealer offers insurance, the Basic policy declines. Hi-Lo takes it at **TC +3 or higher** when you can afford it. A ten upcard never offers insurance in the trainer.

An available basic split takes priority for eligible pairs other than tens. Use the surrender rule first when it applies. The action must also be legal and funded. **H17** means the dealer hits soft 17, and **S17** means the dealer stands. The default table is H17.

### Hit, stand, double, or split

| Your hand | Dealer | Dealer rule | At this count | Play | Otherwise |
| --- | ---: | --- | --- | --- | --- |
| Pair of tens | 4 | Either | TC ≥ +6 | Split | Basic |
| Pair of tens | 5 | Either | TC ≥ +5 | Split | Basic |
| Pair of tens | 6 | Either | TC ≥ +4 | Split | Basic |
| Soft 19 | 4 | Either | TC ≥ +3 | Double | Basic |
| Soft 19 | 5 | Either | TC ≥ +1 | Double | Basic |
| Soft 19 | 6 | H17 | RC < 0 | Stand | Basic |
| Soft 19 | 6 | S17 | TC ≥ +1 | Double | Basic |
| Soft 17 | 2 | Either | TC ≥ +1 | Double | Basic |
| Hard 16 | 9 | Either | TC ≥ +4 | Stand | Basic |
| Hard 16 | 10 | Either | RC > 0 | Stand | Basic |
| Hard 16 | A | H17 | TC ≥ +3 | Stand | Basic |
| Hard 15 | 10 | Either | TC ≥ +4 | Stand | Basic |
| Hard 15 | A | H17 | TC ≥ +5 | Stand | Basic |
| Hard 13 | 2 | Either | TC ≤ -1 | Hit | Basic |
| Hard 12 | 2 | Either | TC ≥ +3 | Stand | Basic |
| Hard 12 | 3 | Either | TC ≥ +2 | Stand | Basic |
| Hard 12 | 4 | Either | RC < 0 | Hit | Basic |
| Hard 11 | A | S17 | TC ≥ +1 | Double | Basic |
| Hard 10 | 10 | Either | TC ≥ +4 | Double | Basic |
| Hard 10 | A | H17 | TC ≥ +3 | Double | Basic |
| Hard 10 | A | S17 | TC ≥ +4 | Double | Basic |
| Hard 9 | 2 | Either | TC ≥ +1 | Double | Basic |
| Hard 9 | 7 | Either | TC ≥ +3 | Double | Basic |
| Hard 8 | 6 | Either | TC ≥ +2 | Double | Basic |

### When surrender is legal

| Your hand | Dealer | Dealer rule | At this count | Play | Otherwise |
| --- | ---: | --- | --- | --- | --- |
| Hard 16 | 8 | Either | TC ≥ +4 | Surrender | Hit |
| Hard 16 | 9 | Either | TC ≤ -1 | Hit | Surrender |
| Hard 15 | 9 | Either | TC ≥ +2 | Surrender | Hit |
| Hard 15 | 10 | Either | RC < 0 | Hit | Surrender |
| Hard 15 | A | H17 | TC ≥ -1 | Surrender | Hit |
| Hard 15 | A | S17 | TC ≥ +2 | Surrender | Hit |

Use **Charts & guide → Count deviations** to look up these rows. Under **Training → Practice → Deviations**, the trainer deals questions built around the same thresholds.

| StickS3 deviation chart | Waveshare deviation chart |
| --- | --- |
| <img src="media/reference/hilo-deviations-sticks3.png" alt="StickS3 Hi-Lo deviations for pairs of tens and soft 19" width="300"> | <img src="media/reference/hilo-deviations-waveshare.png" alt="Waveshare Hi-Lo deviations in a longer native table" width="300"> |
