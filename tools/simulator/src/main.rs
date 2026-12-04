//! Native adapter for exactly the same cooperative runner as device/WASM.
use stardust_blackjack::{
    rules::{Profile, Rules},
    simulation::{Config, Plan, Report, Runner, SamplingWindow, Workspace},
};
use std::{
    env,
    error::Error,
    fs::File,
    io::{BufWriter, Write},
    time::Instant,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut c = Config::DEFAULT;
    let mut window = None;
    let mut chunk = 4096;
    let mut samples_file = None;
    let mut explicit_publish = false;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            println!(
                "blackjack-simulator [--plan basic|hilo-flat|hilo-ramp] [--rounds N] [--sessions N] [--bankroll CENTS] [--base CENTS] [--wager-increment CENTS] [--minimum CENTS] [--maximum CENTS] [--decks 1|6|8] [--profile 0..5] [--penetration PCT] [--ramp 1,2,4,8,12] [--seed N] [--publish N] [--chunk N] [--window FIRST,LAST] [--samples FILE]\nCSV points on stdout; exact config and timing on stderr. Monetary inputs are cents."
            );
            return Ok(());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("Missing value for {flag}"))?;
        match flag.as_str() {
            "--plan" => {
                c.plan = match value.as_str() {
                    "basic" => Plan::Basic,
                    "hilo-flat" => Plan::HiLoFlat,
                    "hilo-ramp" => Plan::HiLoRamp,
                    _ => return Err("Invalid plan".into()),
                }
            }
            "--rounds" => c.rounds = value.parse()?,
            "--sessions" => c.sessions = value.parse()?,
            "--bankroll" => c.starting_bankroll = value.parse()?,
            "--base" => c.base_unit = value.parse()?,
            "--wager-increment" => c.wager_increment = value.parse()?,
            "--minimum" => c.rules.minimum = value.parse()?,
            "--maximum" => c.rules.maximum = value.parse()?,
            "--decks" => c.rules.decks = value.parse()?,
            "--profile" => {
                let p = Profile::from_id(value.parse()?).ok_or("Invalid profile")?;
                let r = Rules::for_profile(p);
                c.rules.profile = p;
                c.rules.hit_soft_17 = r.hit_soft_17;
                c.rules.double_after_split = r.double_after_split;
                c.rules.late_surrender = r.late_surrender;
                c.rules.blackjack_numerator = r.blackjack_numerator;
                c.rules.blackjack_denominator = r.blackjack_denominator;
            }
            "--penetration" => c.rules.penetration = value.parse()?,
            "--ramp" => {
                let parsed: Vec<u32> =
                    value.split(',').map(str::parse).collect::<Result<_, _>>()?;
                c.ramp = parsed
                    .try_into()
                    .map_err(|_| "Ramp requires five positive entries")?;
            }
            "--seed" => c.seed = value.parse()?,
            "--publish" => {
                c.publish_every = value.parse()?;
                explicit_publish = true;
            }
            "--chunk" => chunk = value.parse()?,
            "--window" => {
                let (first, last) = value.split_once(',').ok_or("Window requires FIRST,LAST")?;
                window = Some(SamplingWindow {
                    first: first.parse()?,
                    last: last.parse()?,
                });
            }
            "--samples" => samples_file = Some(value),
            _ => return Err(format!("Unknown option {flag}").into()),
        }
    }
    // Session count is independent of scheduling; make the default batch legal
    // when a smaller explicit cohort was requested.
    if !explicit_publish {
        c.publish_every = c.publish_every.min(c.sessions);
    }
    if chunk == 0 {
        return Err("Chunk must be positive".into());
    }
    let mut runner = Runner::new(c, window).map_err(|e| format!("Configuration: {e:?}"))?;
    let mut samples = vec![0; runner.required_samples()];
    let mut scratch = vec![0; usize::from(c.sessions)];
    let mut staging = Box::new(Report::EMPTY);
    let mut report = Box::new(Report::EMPTY);
    let mut work = Workspace {
        samples: &mut samples,
        scratch: &mut scratch,
        staging: &mut staging,
    };
    eprintln!(
        "engine_version={} config={c:?} window={:?} chunk={chunk}",
        stardust_blackjack::VERSION,
        runner.window()
    );
    let begin = Instant::now();
    let progress = loop {
        let p = runner
            .step(&mut work, &mut report, chunk)
            .map_err(|e| format!("Simulation: {e:?}"))?;
        if p.done() {
            break p;
        }
    };
    eprintln!(
        "completed={} stopped={} actual_rounds={} elapsed_seconds={:.6} rounds_per_second={:.0} work_units={}",
        report.completed_sessions,
        report.stopped_sessions,
        report.actual_rounds,
        begin.elapsed().as_secs_f64(),
        report.actual_rounds as f64 / begin.elapsed().as_secs_f64(),
        progress.work_units
    );
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(
        out,
        "round,sessions,mean_balance_cents,p10_cents,p25_cents,median_cents,p75_cents,p90_cents,mean_se_cents,mean_low95_cents,mean_high95_cents,below_minimum,ahead"
    )?;
    for p in report.points() {
        let (low, high) = p
            .mean_interval95()
            .map(|(a, b)| (format!("{a:.8}"), format!("{b:.8}")))
            .unwrap_or_default();
        let se = p
            .standard_error
            .map(|v| format!("{v:.8}"))
            .unwrap_or_default();
        let ahead = p.ahead.map(|v| v.to_string()).unwrap_or_default();
        writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            p.round,
            report.completed_sessions,
            p.mean,
            p.p10,
            p.p25,
            p.median,
            p.p75,
            p.p90,
            se,
            low,
            high,
            p.below_minimum,
            ahead
        )?;
    }
    out.flush()?;
    if let Some(path) = samples_file {
        let mut file = BufWriter::new(File::create(path)?);
        writeln!(file, "session,session_seed,round,balance_cents")?;
        for session in 0..c.sessions {
            for (point, &round) in runner.checkpoints().iter().enumerate() {
                writeln!(
                    file,
                    "{},{},{},{}",
                    session,
                    stardust_blackjack::simulation::session_seed(c.seed, session),
                    round,
                    samples[usize::from(session) * report.point_count + point]
                )?;
            }
        }
        file.flush()?;
    }
    Ok(())
}
