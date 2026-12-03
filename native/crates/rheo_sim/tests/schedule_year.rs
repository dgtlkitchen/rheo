//! `schedule_year`: a simulated year of days shows the wanted share of each weather type and no
//! forbidden jump (WT-010 Done-when 1, WX-06, WX-34).
//!
//! The test prints the share table; run it with
//! `cargo nextest run -p rheo_sim --test schedule_year --no-capture`.

use rheo_sim::core::calendar::Season;
use rheo_sim::core::presets::{PresetSet, Tags};
use rheo_sim::core::schedule::rules::may_follow;
use rheo_sim::core::schedule::{Config, Spell, chain};
use rheo_sim::units::WorldMs;

/// The year starts on day 0, 1 June 2027, and has 366 days (2028 is a leap year).
const YEAR: i64 = 366;
const SEEDS: [u64; 5] = [1, 42, 2027, 0xDEAD_BEEF, u64::MAX];

/// Game time per season (rows) and preset (columns).
struct Shares {
    time: Vec<[i64; 4]>,
    spells: Vec<u32>,
    /// Midnights that a spell ran across (WX-36).
    continued: u32,
}

impl Shares {
    fn new(presets: usize) -> Self {
        Self {
            time: vec![[0; 4]; presets],
            spells: vec![0; presets],
            continued: 0,
        }
    }

    fn total(&self, season: Option<Season>) -> i64 {
        self.time.iter().map(|t| Self::of(t, season)).sum()
    }

    fn of(time: &[i64; 4], season: Option<Season>) -> i64 {
        season.map_or_else(|| time.iter().sum(), |s| time[s.index()])
    }

    /// The share of the presets that `pick` selects, in hundredths of a percent.
    fn share(
        &self,
        set: &PresetSet,
        season: Option<Season>,
        pick: impl Fn(&str, Tags) -> bool,
    ) -> i64 {
        let picked: i64 = set
            .presets()
            .iter()
            .zip(&self.time)
            .filter(|(p, _)| pick(&p.id, p.schedule.tags))
            .map(|(_, t)| Self::of(t, season))
            .sum();
        picked * 10_000 / self.total(season).max(1)
    }
}

fn percent(hundredths: i64) -> String {
    format!("{:>3}.{:02}", hundredths / 100, hundredths % 100)
}

/// Walks one year for `seed`, checks every spell and every step between spells, and returns the
/// time shares.
fn walk_year(config: &Config, seed: u64) -> Shares {
    let set = &config.presets;
    let mut shares = Shares::new(set.presets().len());
    let mut previous: Option<Spell> = None;
    // Whether the spell before `previous` was bad: the pause after bad weather is checked
    // across midnight as well as within a day.
    let mut recent_bad = false;
    for day in 0..YEAR {
        let season = config.season_of(day).expect("a season");
        let spells = chain(config, seed, day).expect("a day of spells");
        let mut now = WorldMs(0);
        for (i, spell) in spells.iter().enumerate() {
            let preset = set.get(spell.preset).expect("a preset of the set");
            let len = spell.end.0 - spell.start.0;
            assert_eq!(spell.start, now, "seed {seed} day {day}: a gap");
            assert!(
                (preset.schedule.min_len.0..=preset.schedule.max_len.0).contains(&len),
                "seed {seed} day {day}: {} lasts {len} ms",
                preset.id
            );
            assert!(preset.schedule.chance_in(season) > 0 || i == 0);
            if let Some(before) = previous {
                // A day's first spell may continue yesterday's last (WX-36): the same mild
                // preset and values, when the spell before was not bad.
                let continued = i == 0
                    && before.preset == spell.preset
                    && before.state == spell.state
                    && !preset.has(Tags::BAD)
                    && !recent_bad;
                shares.continued += u32::from(continued);
                assert!(
                    continued || may_follow(set, before.preset, spell.preset, recent_bad),
                    "seed {seed} day {day}: a forbidden jump from {} to {}",
                    set.get(before.preset).map_or("?", |p| p.id.as_ref()),
                    preset.id
                );
                let jump = (before.state.cloud.0 - spell.state.cloud.0).abs();
                // The presets differ by at most 62 %; each spell strays by at most 8 %.
                assert!(
                    jump <= 40_632 + 2 * 5_243,
                    "seed {seed} day {day}: cloud jump {jump}"
                );
                recent_bad = set.get(before.preset).is_ok_and(|p| p.has(Tags::BAD));
            }
            shares.time[spell.preset][season.index()] += len;
            shares.spells[spell.preset] += 1;
            previous = Some(*spell);
            now = spell.end;
        }
        let last = spells.last().expect("a last spell");
        assert!(
            !set.get(last.preset).expect("a preset").has(Tags::BAD),
            "seed {seed} day {day}: the day ends on bad weather"
        );
        assert_eq!(
            now,
            WorldMs::DAY,
            "seed {seed} day {day}: the day is not full"
        );
    }
    shares
}

fn print_table(config: &Config, seed: u64, shares: &Shares) {
    let set = &config.presets;
    let row = |label: &str, pick: &dyn Fn(&str, Tags) -> bool| {
        let seasons: Vec<String> = Season::ALL
            .iter()
            .map(|s| percent(shares.share(set, Some(*s), pick)))
            .collect();
        format!(
            "{label:<14} {:>7} {:>7}",
            seasons.join("  "),
            percent(shares.share(set, None, pick))
        )
    };
    println!("\nseed {seed}: share of game time per weather type, in percent");
    println!("preset         spring  summer  autumn  winter    year  spells");
    for (preset, spells) in set.presets().iter().zip(&shares.spells) {
        let line = row(&preset.id, &|id, _| id == preset.id);
        println!("{line} {spells:>7}");
    }
    println!(
        "{}",
        row("mild", &|_, tags| !tags
            .intersects(Tags::BAD.with(Tags::FOGGY)))
    );
    println!("{}", row("bad", &|_, tags| tags.intersects(Tags::BAD)));
}

#[test]
fn a_year_shows_the_wanted_shares_and_no_forbidden_jump() {
    let config = Config::BUILTIN;
    let set = &config.presets;
    for seed in SEEDS {
        let shares = walk_year(&config, seed);
        print_table(&config, seed, &shares);
        println!(
            "midnights a spell ran across: {} of {}",
            shares.continued,
            YEAR - 1
        );
        // WX-36: the weather changes at most midnights, but not at every one.
        assert!(
            (10..=180).contains(&shares.continued),
            "seed {seed}: {} midnights continued",
            shares.continued
        );
        let year = |pick: &dyn Fn(&str, Tags) -> bool| shares.share(set, None, pick);
        // WX-34: mild weather (clear, partly cloudy, overcast) at least 70 % of the time.
        let mild = year(&|_, tags| !tags.intersects(Tags::BAD.with(Tags::FOGGY)));
        assert!(mild >= 7_000, "seed {seed}: mild {mild}");
        // Storm at most 3 %, all bad weather at most 20 %.
        let storm = year(&|id, _| id == "storm");
        assert!(storm <= 300, "seed {seed}: storm {storm}");
        let bad = year(&|_, tags| tags.intersects(Tags::BAD));
        assert!(bad <= 2_000, "seed {seed}: bad {bad}");
        assert!(bad >= 500, "seed {seed}: hardly any bad weather ({bad})");
        // Every bad type is rarer than clear weather, in every season (WX-06).
        for season in Season::ALL {
            let clear = shares.share(set, Some(season), |id, _| id == "clear");
            for preset in set.presets().iter().filter(|p| p.has(Tags::BAD)) {
                let share = shares.share(set, Some(season), |id, _| id == preset.id);
                assert!(
                    share < clear,
                    "seed {seed} {}: {} {share} >= clear {clear}",
                    season.id(),
                    preset.id
                );
            }
        }
        // Seasonal shifts: snow only in the cold months, dust mostly in summer and never in
        // winter.
        let in_season =
            |id: &'static str, season: Season| shares.share(set, Some(season), move |i, _| i == id);
        assert_eq!(in_season("snow", Season::Summer), 0, "seed {seed}");
        assert_eq!(in_season("snow", Season::Spring), 0, "seed {seed}");
        assert_eq!(in_season("dust", Season::Winter), 0, "seed {seed}");
        assert!(
            in_season("snow", Season::Winter) > 0,
            "seed {seed}: a winter without snow"
        );
        for other in [Season::Spring, Season::Autumn, Season::Winter] {
            assert!(
                in_season("dust", Season::Summer) > in_season("dust", other),
                "seed {seed}: more dust in {} than in summer",
                other.id()
            );
        }
    }
}

#[test]
fn a_pinned_season_holds_all_year() {
    let winter = Config {
        season: Some(Season::Winter),
        ..Config::BUILTIN
    };
    let shares = walk_year(&winter, 7);
    assert_eq!(shares.total(Some(Season::Summer)), 0);
    assert_eq!(shares.total(Some(Season::Winter)), YEAR * WorldMs::DAY.0);
    assert!(shares.share(&winter.presets, None, |id, _| id == "snow") > 0);
    assert_eq!(shares.share(&winter.presets, None, |id, _| id == "dust"), 0);
}
