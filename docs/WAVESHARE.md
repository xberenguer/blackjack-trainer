# Waveshare 1.75-inch round Blackjack Trainer

The **ESP32-S3-Touch-AMOLED-1.75C** runs the same Rust Blackjack game and trainers as StickS3, with a native **466 × 466** circular interface. Hold it with both buttons at the top, matching Seeder and Stopwatch. The enclosure orientation is **270°**; pixels rotate in software to keep the lettering upright.

**The touchscreen is disabled.** Its reset pin stays low. No game, menu, calibration or startup step uses touch.

Both devices share the same [GitHub releases](https://github.com/xberenguer/blackjack-trainer/releases). The round layout has its own firmware download, `blackjack-waveshare175c-app.bin`. See the [illustrated menu guide](MENUS.md) for navigation.

## Two buttons

| Physical button, with buttons at the top | During a hand | In menus |
|---|---|---|
| Large button on the left | Tap to Stand; hold to cycle Off → Test → Coach → Guide | Tap to select |
| Small button on the right | Tap to Hit; hold for the combined menu and extra actions | Tap for next; hold to go back |
| Both together | Submit an active count quiz | No touchscreen shortcut |

During insurance, select the displayed Yes/Decline choice with the left button and change it with the right. The question and choices remain visible in Guide mode. Double, split, surrender and insurance follow the selected table's rules and legal actions.

On a normal fresh session, **left twice** accepts the randomized player cut and skips the burn notice into the hand. Starting bankroll is $1,000, training is Off, and the table minimum is selected. New preferences remain Hi-Lo, Fast and 20% sound; saved settings take precedence.

On the opening cut screen, hold the **small right button** to set **100%** volume. Further holds alternate between **10% and 100%**. The percentage appears briefly and a click previews the level when sound is enabled. After the opening cut, holding Right opens the menu.

## OLED backgrounds

The round device starts with a **pitch-black** background. Open **Settings → Display → Colors**. Tap the small Right button to highlight **Background**, then tap the large Left button to cycle **Black → Blue → Green → Red**. The choice is saved. StickS3 and the browser default to Blue and can switch to Black.

| Choice | Color |
|---|---|
| Black, the OLED default | `#000000` |
| Blue, the original Video Poker shade | `#0B006B` |
| Green, with the same saturation and value | `#006B0B` |
| Red, with the same saturation and value | `#6B0B00` |

## Card backs

Fresh installs use red Stardust card backs. In **Settings → Display → Colors**, tap Right to highlight **Card back** and Left to cycle **Gold → Red → Blue → Charcoal**. The sample card updates immediately and the choice is saved. Hold Right to return to Display.

| Gold | Red | Blue | Charcoal (grey/black) |
|---|---|---|---|
| [![Gold Stardust back in the Waveshare Colors menu](media/colors/waveshare-card-back-gold.png)](media/colors/waveshare-card-back-gold.png) | [![Red Stardust back in the Waveshare Colors menu](media/colors/waveshare-card-back-red.png)](media/colors/waveshare-card-back-red.png) | [![Blue Stardust back in the Waveshare Colors menu](media/colors/waveshare-card-back-blue.png)](media/colors/waveshare-card-back-blue.png) | [![Charcoal Stardust back in the Waveshare Colors menu](media/colors/waveshare-card-back-charcoal.png)](media/colors/waveshare-card-back-charcoal.png) |

## A layout for the circle

Your cards sit in the center of the display, with the smaller dealer cards above. Results, count aids, bankroll and bet sit below your hand. Guide puts advice below your cards; its own RC/TC default remains separate from other modes. Your hand re-centers horizontally as cards arrive. The cards keep their size and height, and larger hands overlap to fit the circular display. Only horizontal spacing changes as cards arrive; card height and size remain fixed through dealer play and results. Split-hand selection, insurance and results stay inside the circular boundary.

Menus use larger native text, six full rows and a faded preview of the next option. Reaching the last full row scrolls the list up by one row; there is no side scrollbar. Specialist trainer and report screens retain the same choices and page navigation, with their content reflowed into the round display. These are the same rules, strategies, EV calculations, count accounting, drills and session reports as the Stick build.

The default table has a black background and red Stardust card backs. This example uses the same deal as the [StickS3 comparison](../README.md).

[![Default Waveshare table with a black background and red Stardust card back](media/compare/waveshare-table.png)](media/compare/waveshare-table.png)

These examples show synthetic sessions rendered at the Waveshare’s native 466 × 466 resolution. The charcoal outside the circle makes the screen edge visible and matches the [Stopwatch previews](https://github.com/xberenguer/stopwatch#readme).

| Cut the shoe | Skip the burn notice |
|---|---|
| [![Cut the shoe](media/round/cut.png)](media/round/cut.png) | [![Skip the burn notice](media/round/burn.png)](media/round/burn.png) |

| Ready, with a separate wager hint | Three cards, centered after a draw |
|---|---|
| [![Ready after cut](media/round/ready-after-cut.png)](media/round/ready-after-cut.png) | [![Three cards centered](media/round/player-3-cards.png)](media/round/player-3-cards.png) |

| Your turn | Dealer plays: same card geometry |
|---|---|
| [![Your turn](media/round/transition-player.png)](media/round/transition-player.png) | [![Dealer plays: same card geometry](media/round/transition-after-stand.png)](media/round/transition-after-stand.png) |

| Result: same player cards | Guide with its own count default |
|---|---|
| [![Result: same player cards](media/round/transition-result.png)](media/round/transition-result.png) | [![Guide with its own count default](media/round/hand-0-GUIDE.png)](media/round/hand-0-GUIDE.png) |

| Insurance question and choices in Guide | Split-hand selection |
|---|---|
| [![Insurance question and choices in Guide](media/round/guide-insurance.png)](media/round/guide-insurance.png) | [![Split-hand selection](media/round/split-hand.png)](media/round/split-hand.png) |

| Five cards: fixed-size overlapping fan | Main menu |
|---|---|
| [![Five cards: fixed-size overlapping fan](media/round/player-5-cards.png)](media/round/player-5-cards.png) | [![Main menu](media/menus/round/menu-main.png)](media/menus/round/menu-main.png) |

| Training and next-row preview | Settings |
|---|---|
| [![Training and next-row preview](media/menus/round/training.png)](media/menus/round/training.png) | [![Settings](media/menus/round/settings.png)](media/menus/round/settings.png) |

| Sound categories | Volume |
|---|---|
| [![Sound categories](media/menus/round/categories.png)](media/menus/round/categories.png) | [![Volume](media/round/volume.png)](media/round/volume.png) |



| Black | Blue |
|---|---|
| [![Black background](media/colors/waveshare-background-black.png)](media/colors/waveshare-background-black.png) | [![Blue background](media/colors/waveshare-background-blue.png)](media/colors/waveshare-background-blue.png) |

| Green | Red |
|---|---|
| [![Green background](media/colors/waveshare-background-green.png)](media/colors/waveshare-background-green.png) | [![Red background](media/colors/waveshare-background-red.png)](media/colors/waveshare-background-red.png) |

[Browse all round previews](media/round) · [Renderer and image provenance](round-screens.json)

## Install or update

Open the [firmware flasher](https://xn--sg8hhb.ws/flasher/), choose **Waveshare 1.75C**, then choose **Blackjack Trainer**. Its signed release catalog verifies the matching device, firmware and flash map.

The Waveshare installation is **application only at `0x200000`**. It retains the complete factory partition table, bootloader, calibration/NVS and existing model/storage filesystems. Do not install the Stick image, erase the chip or flash the supplied factory-map reference as a new partition table.

A direct installer is also included:

```sh
python3 tools/flash_waveshare175c.py \
  --port YOUR_SERIAL_PORT --expect-mac YOUR_DEVICE_MAC \
  --application firmware/build-waveshare175c/stardust-waveshare175c.bin \
  --backup-dir recovery/waveshare
```

It identifies the exact 32 MB device, verifies the factory map, backs up overwritten application sectors and verifies the installed bytes. A failed write attempts verified rollback. Actual device backups belong in `recovery/`, not a release or public repository.

## Build from source

Use the existing [Rust toolchain instructions](BUILD.md), then:

```sh
python3 firmware/tools/build.py --board waveshare175c
```

The output is `firmware/build-waveshare175c/`. `--board sticks3` remains the default target. Builders never open serial or flash hardware.

The Waveshare image must fit below `0x770000`: maximum **`0x570000` bytes** from its application start. Blackjack reserves the otherwise unused tail of its factory application allocation for its private resume journal (`0x770000–0x7f0000`) and public settings/scores journal (`0x7f0000–0x7f2000`). These are firmware-owned ranges inside the existing application allocation; no new partition entries are written. The runtime checks the exact factory map and application extent before granting storage write authority. Resume remains optional and off by default.

Touch remains reset, radio is not started, and unused microphones/IMU are put to sleep. Audio uses the board's ES8311 and speaker with the same PCM and volume policy as the Stick. The original factory PMIC rails and charging settings are preserved.
