//! Audited v0.12.14 reference cohorts, independent of the custom simulation.
//!
//! Inflate once into host-owned storage. No large bank, allocation or hidden
//! live-game state enters App. A reference graph always keeps its original
//! cohort; chart zoom selects its stored checkpoints without changing samples.
//! Five quantiles and the mean are rounded to cents, ties to even. Stop counts
//! and rounds are exact. SE/ahead are available at the endpoint only; None is
//! intentional at intermediate points. Full raw statistics accompany the tool.
use crate::{
    rules::{Profile, Rules},
    simulation::{Config, Plan, Point, Report, SamplingWindow},
};
pub use miniz_oxide::inflate::core::DecompressorOxide;
use miniz_oxide::inflate::{
    core::{decompress, inflate_flags},
    TINFLStatus,
};

use crate::long_run_ev_codec as codec;
#[path = "reference_studies_generated.rs"]
mod generated;
pub use generated::{COMPRESSED_BYTES, UNPACKED_BYTES};

pub const HORIZONS: [u32; 5] = [100, 1_000, 10_000, 100_000, 1_000_000];
pub const DECKS: [u8; 3] = [1, 6, 8];
pub const BASE_CENTS: [i64; 3] = [500, 1_000, 2_500];
pub const PROFILE_IDS: [u8; 5] = [0, 1, 3, 4, 5];
pub const SCENARIO_COUNT: u8 = 45;
pub const DEFAULT_SCENARIO: u8 = 3;
pub const CHECKPOINTS: usize = 51;
pub const MASTER_SEED: u64 = 20261202;
const CURVES: usize = 135;
const RECORDS: usize = 120;
const HEADER: usize = 16;
const MAP: usize = HEADER;
const OFFSETS: usize = MAP + CURVES;
const ENDPOINTS: usize = OFFSETS + (RECORDS + 1) * 4;
const PAYLOAD: usize = ENDPOINTS + CURVES * HORIZONS.len() * 16;
const PAIRED_ENDPOINTS: usize = generated::LEGACY_BYTES + 8;
const PAIRED_OFFSETS: usize = PAIRED_ENDPOINTS + 4 * 14;
const PAIRED_PAYLOAD: usize = PAIRED_OFFSETS + 5 * 4;
const COMPRESSED: &[u8] = include_bytes!("reference_studies_data.bin");
const DENOMINATORS: [i64; 5] = [10, 4, 2, 4, 10];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selection {
    /// Profile-major, then decks, then base unit, matching the original selector.
    pub scenario: u8,
    pub plan: Plan,
    /// Index in HORIZONS, ascending, independent of the UI's cycling order.
    pub horizon: usize,
}
impl Selection {
    pub const DEFAULT: Self = Self {
        scenario: DEFAULT_SCENARIO,
        plan: Plan::HiLoRamp,
        horizon: 2,
    };
}

/// The separate, matched 1,000-session bankroll study. Horizon is an index in
/// HORIZONS (2 = 10,000 rounds, 3 = 100,000 rounds), as for the legacy catalog.
pub fn comparison_selection(large: bool, horizon: usize) -> Result<Selection, Error> {
    let selection = Selection {
        scenario: SCENARIO_COUNT + u8::from(large),
        plan: Plan::HiLoRamp,
        horizon,
    };
    if is_comparison(selection) {
        Ok(selection)
    } else {
        Err(Error::InvalidSelection)
    }
}

pub fn is_comparison(selection: Selection) -> bool {
    matches!(selection.scenario, 45 | 46)
        && selection.plan == Plan::HiLoRamp
        && matches!(selection.horizon, 2 | 3)
}

/// Exact extent of both stored outcome bands, means and starting balances.
/// A caller can pad/lock this common range when switching the paired graphs.
pub fn comparison_bounds(horizon: usize) -> Result<(i64, i64), Error> {
    generated::COMPARISON_BOUNDS
        .get(horizon.wrapping_sub(2))
        .copied()
        .ok_or(Error::InvalidSelection)
}

/// Shared gain/loss extent after subtracting each report's own initial balance.
/// Subtracting only the selected bankroll from comparison_bounds is incorrect.
pub fn comparison_change_bounds(horizon: usize) -> Result<(i64, i64), Error> {
    generated::COMPARISON_CHANGE_BOUNDS
        .get(horizon.wrapping_sub(2))
        .copied()
        .ok_or(Error::InvalidSelection)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    StorageTooSmall,
    InvalidSelection,
    InvalidBank,
    Decompression,
    InvalidCurve,
}

/// Returns (profile ID, pack size, wager base/table minimum in cents).
pub fn scenario_choices(scenario: u8) -> Option<(u8, u8, i64)> {
    if scenario >= SCENARIO_COUNT {
        return None;
    }
    let n = usize::from(scenario);
    Some((PROFILE_IDS[n / 9], DECKS[n / 3 % 3], BASE_CENTS[n % 3]))
}

pub fn configuration(selection: Selection) -> Result<Config, Error> {
    let paired = is_comparison(selection);
    let (profile, decks, base) = if paired {
        (0, 6, 500)
    } else {
        scenario_choices(selection.scenario).ok_or(Error::InvalidSelection)?
    };
    let rounds = *HORIZONS
        .get(selection.horizon)
        .ok_or(Error::InvalidSelection)?;
    let mut rules = Rules::for_profile(Profile::from_id(profile).ok_or(Error::InvalidSelection)?)
        .with_decks(decks)
        .ok_or(Error::InvalidSelection)?;
    rules.minimum = base;
    let samples = if !paired && profile == 0 && selection.horizon <= 2 {
        10_000
    } else {
        1_000
    };
    Ok(Config {
        rules,
        plan: selection.plan,
        rounds,
        sessions: samples,
        starting_bankroll: if paired && selection.scenario == 46 {
            1_000_000
        } else {
            100_000
        },
        base_unit: base,
        wager_increment: base,
        ramp: [1, 2, 4, 8, 12],
        seed: MASTER_SEED,
        publish_every: samples,
    })
}

/// Convenience for hosts with sufficient startup stack. Firmware can supply a
/// reusable DecompressorOxide to load_with_decoder instead.
pub fn load_into(storage: &mut [u8]) -> Result<Bank<'_>, Error> {
    load_with_decoder(storage, &mut DecompressorOxide::new())
}

/// No allocation; decoder and decompressed bank storage both belong to the host.
pub fn load_with_decoder<'a>(
    storage: &'a mut [u8],
    decoder: &mut DecompressorOxide,
) -> Result<Bank<'a>, Error> {
    let output = storage
        .get_mut(..UNPACKED_BYTES)
        .ok_or(Error::StorageTooSmall)?;
    decoder.init();
    let (status, consumed, written) = decompress(
        decoder,
        COMPRESSED,
        output,
        0,
        inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
            | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
    );
    if status != TINFLStatus::Done || consumed != COMPRESSED.len() || written != UNPACKED_BYTES {
        return Err(Error::Decompression);
    }
    Bank::from_uncompressed(output)
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        data.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}
fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        data.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn u64_at(data: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        data.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

#[derive(Clone, Copy)]
pub struct Bank<'a> {
    data: &'a [u8],
}
impl<'a> Bank<'a> {
    /// Also permits hosts to reuse a previously inflated and retained buffer.
    pub fn from_uncompressed(data: &'a [u8]) -> Result<Self, Error> {
        if data.len() != UNPACKED_BYTES
            || data.get(..4) != Some(b"BJSR")
            || u16_at(data, 4) != Some(1)
            || u16_at(data, 6) != Some(CURVES as u16)
            || u16_at(data, 8) != Some(RECORDS as u16)
            || u16_at(data, 10) != Some(7)
            || u32_at(data, 12).map(|n| n as usize) != Some(generated::LEGACY_BYTES - PAYLOAD)
            || u32_at(data, OFFSETS) != Some(0)
            || u32_at(data, OFFSETS + RECORDS * 4).map(|n| n as usize)
                != Some(generated::LEGACY_BYTES - PAYLOAD)
            || data[MAP..OFFSETS]
                .iter()
                .any(|&record| usize::from(record) >= RECORDS)
        {
            return Err(Error::InvalidBank);
        }
        for i in 0..RECORDS {
            if u32_at(data, OFFSETS + i * 4) >= u32_at(data, OFFSETS + (i + 1) * 4) {
                return Err(Error::InvalidBank);
            }
        }
        if data.get(generated::LEGACY_BYTES..PAIRED_ENDPOINTS) != Some(b"BJBR\x01\x33\x07\x04")
            || u32_at(data, PAIRED_OFFSETS) != Some(0)
            || u32_at(data, PAIRED_OFFSETS + 16).map(|n| n as usize)
                != Some(data.len() - PAIRED_PAYLOAD)
        {
            return Err(Error::InvalidBank);
        }
        for i in 0..4 {
            if u32_at(data, PAIRED_OFFSETS + i * 4) >= u32_at(data, PAIRED_OFFSETS + (i + 1) * 4) {
                return Err(Error::InvalidBank);
            }
        }
        Ok(Self { data })
    }

    /// Fills an existing small report; never returns a bank-sized stack value.
    pub fn fill_report(&self, selection: Selection, out: &mut Report) -> Result<(), Error> {
        let config = configuration(selection)?;
        let paired = is_comparison(selection);
        let curve = if paired {
            (selection.horizon - 2) * 2 + usize::from(selection.scenario - SCENARIO_COUNT)
        } else {
            usize::from(selection.scenario) * 3
                + match selection.plan {
                    Plan::Basic => 0,
                    Plan::HiLoFlat => 1,
                    Plan::HiLoRamp => 2,
                }
        };
        let record = if paired {
            curve
        } else {
            usize::from(self.data[MAP + curve])
        };
        let offsets = if paired { PAIRED_OFFSETS } else { OFFSETS };
        let payload = if paired { PAIRED_PAYLOAD } else { PAYLOAD };
        let begin = u32_at(self.data, offsets + record * 4).ok_or(Error::InvalidBank)? as usize;
        let end = u32_at(self.data, offsets + (record + 1) * 4).ok_or(Error::InvalidBank)? as usize;
        let bytes = self
            .data
            .get(payload + begin..payload + end)
            .ok_or(Error::InvalidBank)?;
        let profile = if paired {
            0
        } else {
            scenario_choices(selection.scenario)
                .ok_or(Error::InvalidSelection)?
                .0
        };
        let selected = core::array::from_fn::<_, CHECKPOINTS, _>(|i| {
            if paired {
                return i as u16;
            }
            let round = config.rounds * i as u32 / 50;
            (if profile == 0 && selection.horizon >= 3 {
                141 + if round <= 100_000 {
                    round / 2_000
                } else {
                    45 + round / 20_000
                }
            } else {
                checkpoint_index(round)
            }) as u16
        });
        let mut values = [[0i32; 8]; CHECKPOINTS];
        codec::decode_selected(
            bytes,
            if paired {
                CHECKPOINTS
            } else if profile == 0 {
                237
            } else {
                231
            },
            7,
            &selected,
            &mut values,
        )
        .map_err(|_| Error::InvalidCurve)?;
        let endpoint = if paired {
            PAIRED_ENDPOINTS + curve * 14
        } else {
            ENDPOINTS + (curve * 5 + selection.horizon) * 16
        };
        let actual_rounds = u64_at(self.data, endpoint).ok_or(Error::InvalidBank)?;
        let stopped = if paired {
            u16::try_from(values[50][6]).map_err(|_| Error::InvalidCurve)?
        } else {
            u16_at(self.data, endpoint + 8).ok_or(Error::InvalidBank)?
        };
        let ahead =
            u16_at(self.data, endpoint + if paired { 8 } else { 10 }).ok_or(Error::InvalidBank)?;
        let standard_error =
            u32_at(self.data, endpoint + if paired { 10 } else { 12 }).ok_or(Error::InvalidBank)?;
        if stopped > config.sessions || ahead > config.sessions {
            return Err(Error::InvalidCurve);
        }
        let gcd = config.base_unit / if profile == 5 { 10 } else { 2 };
        out.config = config;
        out.window = SamplingWindow::full(config.rounds);
        out.completed_sessions = config.sessions;
        out.actual_rounds = actual_rounds;
        out.stopped_sessions = stopped;
        out.point_count = 0;
        for (i, row) in values.iter().enumerate() {
            let quantiles: [i64; 5] = core::array::from_fn(|f| {
                config.starting_bankroll + round_even(i64::from(row[f]) * gcd, DENOMINATORS[f])
            });
            let below = u16::try_from(row[6]).map_err(|_| Error::InvalidCurve)?;
            let mean = i64::from(row[5]) + if paired { config.starting_bankroll } else { 0 };
            if !quantiles.is_sorted() || quantiles[0] < 0 || below > config.sessions || mean < 0 {
                return Err(Error::InvalidCurve);
            }
            out.points[i] = Point {
                round: if paired {
                    config.rounds * (128 * i as u32 / 50) / 128
                } else {
                    config.rounds * i as u32 / 50
                },
                mean,
                median: quantiles[2],
                p10: quantiles[0],
                p25: quantiles[1],
                p75: quantiles[3],
                p90: quantiles[4],
                below_minimum: below,
                standard_error: if i == 50 {
                    Some(f64::from(standard_error))
                } else {
                    None
                },
                ahead: if i == 50 { Some(ahead) } else { None },
            };
        }
        if out.points[50].below_minimum != stopped {
            return Err(Error::InvalidCurve);
        }
        out.point_count = CHECKPOINTS;
        Ok(())
    }
}

fn checkpoint_index(round: u32) -> u32 {
    match round {
        0..=100 => round / 2,
        101..=1_000 => 45 + round / 20,
        1_001..=10_000 => 90 + round / 200,
        10_001..=100_000 => 135 + round / 2_000,
        _ => 180 + round / 20_000,
    }
}

fn round_even(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator.div_euclid(denominator);
    let remainder = numerator.rem_euclid(denominator);
    quotient
        + i64::from(
            remainder * 2 > denominator || (remainder * 2 == denominator && quotient % 2 != 0),
        )
}
