//! The calendar: which date and season a game day falls on (WX-31).
//!
//! Day 0 of world time is 1 June 2027 in the proleptic Gregorian calendar, and one game day is
//! one calendar day. Seasons follow the month. The start date and the hemisphere are
//! configuration; nothing here reads a real clock.

use crate::error::SimError;
use crate::math::int::floor_div;

/// Days in 400 Gregorian years.
const DAYS_PER_ERA: i64 = 146_097;
/// Days from 0000-03-01 to 1970-01-01.
const SHIFT_TO_UNIX: i64 = 719_468;

/// A season. The index order is fixed: per-season tables use it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Season {
    /// March to May in the north.
    #[default]
    Spring,
    /// June to August in the north.
    Summer,
    /// September to November in the north.
    Autumn,
    /// December to February in the north.
    Winter,
}

impl Season {
    /// Every season in index order.
    pub const ALL: [Self; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];

    /// The index into a per-season table, `0..4`.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Spring => 0,
            Self::Summer => 1,
            Self::Autumn => 2,
            Self::Winter => 3,
        }
    }

    /// The stable id.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Spring => "spring",
            Self::Summer => "summer",
            Self::Autumn => "autumn",
            Self::Winter => "winter",
        }
    }

    /// The northern season of `month` (`1..=12`; other values count as winter).
    #[must_use]
    pub const fn of_month(month: u8) -> Self {
        match month {
            3..=5 => Self::Spring,
            6..=8 => Self::Summer,
            9..=11 => Self::Autumn,
            _ => Self::Winter,
        }
    }

    /// The season half a year away.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Spring => Self::Autumn,
            Self::Summer => Self::Winter,
            Self::Autumn => Self::Spring,
            Self::Winter => Self::Summer,
        }
    }

    /// A month in the middle of this northern season: April, July, October, January.
    #[must_use]
    pub const fn middle_month(self) -> u8 {
        match self {
            Self::Spring => 4,
            Self::Summer => 7,
            Self::Autumn => 10,
            Self::Winter => 1,
        }
    }
}

/// A calendar date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// The year (astronomical numbering: year 0 exists).
    pub year: i64,
    /// The month, `1..=12`.
    pub month: u8,
    /// The day of the month, `1..=31`.
    pub day: u8,
}

impl Date {
    /// Days from 1970-01-01 to this date. The month and day are not validated: an overlong day
    /// rolls into the next month.
    ///
    /// Input range: `|year| <= 10^9`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside that range or for a month outside `1..=12`.
    pub fn days_from_unix(self) -> Result<i64, SimError> {
        if !(1..=12).contains(&self.month) || self.year.unsigned_abs() > 1_000_000_000 {
            return Err(SimError::OutOfRange("Date"));
        }
        // Count years from March, so the leap day is the last day of the counted year.
        let month = i64::from(self.month);
        let (year, month_from_march) = if month > 2 {
            (self.year, month - 3)
        } else {
            (self.year - 1, month + 9)
        };
        let era = floor_div(year, 400)?;
        let year_of_era = year - era * 400;
        let day_of_year = (153 * month_from_march + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        Ok(era * DAYS_PER_ERA + day_of_era - SHIFT_TO_UNIX)
    }

    /// The date `days` days after 1970-01-01.
    ///
    /// Input range: `|days| <= Calendar::MAX_DAY`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] outside that range.
    pub fn from_unix_days(days: i64) -> Result<Self, SimError> {
        if days.unsigned_abs() > Calendar::MAX_DAY.unsigned_abs() {
            return Err(SimError::OutOfRange("Date::from_unix_days"));
        }
        let shifted = days + SHIFT_TO_UNIX;
        let era = floor_div(shifted, DAYS_PER_ERA)?;
        // All values below are non-negative, so plain division floors.
        let day_of_era = shifted - era * DAYS_PER_ERA;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
        let month = if month_from_march < 10 {
            month_from_march + 3
        } else {
            month_from_march - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Ok(Self {
            year,
            month: u8::try_from(month).map_err(|_| SimError::Overflow("Date month"))?,
            day: u8::try_from(day).map_err(|_| SimError::Overflow("Date day"))?,
        })
    }

    /// The number of days in this date's month.
    #[must_use]
    pub const fn days_in_month(self) -> u8 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 => {
                if self.year.rem_euclid(4) == 0
                    && (self.year.rem_euclid(100) != 0 || self.year.rem_euclid(400) == 0)
                {
                    29
                } else {
                    28
                }
            }
            _ => 31,
        }
    }
}

/// Maps game days to dates and seasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calendar {
    /// Days from 1970-01-01 to game day 0.
    epoch_days: i64,
    /// Whether seasons are those of the southern hemisphere.
    southern: bool,
}

impl Calendar {
    /// The furthest day, in either direction, that the calendar handles: 2^40 days, about three
    /// billion years.
    pub const MAX_DAY: i64 = 1 << 40;

    /// The default calendar: day 0 is 2027-06-01, northern seasons (WX-31).
    pub const DEFAULT: Self = Self {
        epoch_days: 20_970,
        southern: false,
    };

    /// A calendar whose day 0 is `start`.
    ///
    /// # Errors
    ///
    /// Propagates [`Date::days_from_unix`].
    pub fn new(start: Date, southern: bool) -> Result<Self, SimError> {
        Ok(Self {
            epoch_days: start.days_from_unix()?,
            southern,
        })
    }

    /// The date of game day `day`. Input range: `|day| <= MAX_DAY - |epoch|`.
    ///
    /// # Errors
    ///
    /// [`SimError::OutOfRange`] or [`SimError::Overflow`] outside that range.
    pub fn date(&self, day: i64) -> Result<Date, SimError> {
        let days = day
            .checked_add(self.epoch_days)
            .ok_or(SimError::Overflow("Calendar::date"))?;
        Date::from_unix_days(days)
    }

    /// The season a month belongs to in this calendar's hemisphere.
    #[must_use]
    pub const fn season_of_month(&self, month: u8) -> Season {
        let north = Season::of_month(month);
        if self.southern {
            north.opposite()
        } else {
            north
        }
    }

    /// The season of game day `day`.
    ///
    /// # Errors
    ///
    /// Propagates [`Calendar::date`].
    pub fn season(&self, day: i64) -> Result<Season, SimError> {
        Ok(self.season_of_month(self.date(day)?.month))
    }

    /// Whether seasons are southern.
    #[must_use]
    pub const fn is_southern(&self) -> bool {
        self.southern
    }
}

impl Default for Calendar {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::{Calendar, Date, Season};

    fn date(year: i64, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    #[test]
    fn day_zero_is_the_first_of_june_2027() {
        assert_eq!(Calendar::DEFAULT.date(0), Ok(date(2027, 6, 1)));
        assert_eq!(
            Calendar::new(date(2027, 6, 1), false),
            Ok(Calendar::DEFAULT)
        );
        assert_eq!(Calendar::DEFAULT.date(-1), Ok(date(2027, 5, 31)));
        assert_eq!(Calendar::DEFAULT.date(214), Ok(date(2028, 1, 1)));
        // 2028 is a leap year.
        assert_eq!(Calendar::DEFAULT.date(214 + 59), Ok(date(2028, 2, 29)));
        assert_eq!(Calendar::DEFAULT.date(366), Ok(date(2028, 6, 1)));
    }

    #[test]
    fn known_dates() {
        assert_eq!(date(1970, 1, 1).days_from_unix(), Ok(0));
        assert_eq!(date(2000, 3, 1).days_from_unix(), Ok(11_017));
        assert_eq!(date(1969, 12, 31).days_from_unix(), Ok(-1));
        assert_eq!(Date::from_unix_days(11_016), Ok(date(2000, 2, 29)));
        assert_eq!(date(1900, 2, 1).days_in_month(), 28);
        assert_eq!(date(2000, 2, 1).days_in_month(), 29);
        assert!(date(2027, 13, 1).days_from_unix().is_err());
        assert!(Calendar::DEFAULT.date(i64::MAX).is_err());
        // The far ends never panic: they are out of range.
        assert!(date(i64::MIN, 3, 1).days_from_unix().is_err());
        assert!(Date::from_unix_days(i64::MIN).is_err());
        let unix = Calendar::new(date(1970, 1, 1), false);
        assert!(unix.is_ok_and(|c| c.date(i64::MIN).is_err() && c.season(i64::MIN).is_err()));
    }

    #[test]
    fn seasons_follow_the_month() {
        let cal = Calendar::DEFAULT;
        assert_eq!(cal.season(0), Ok(Season::Summer));
        assert_eq!(cal.season(92), Ok(Season::Autumn)); // 2027-09-01
        assert_eq!(cal.season(183), Ok(Season::Winter)); // 2027-12-01
        assert_eq!(cal.season(274), Ok(Season::Spring)); // 2028-03-01
        let south = Calendar::new(date(2027, 6, 1), true);
        assert_eq!(south.and_then(|c| c.season(0)), Ok(Season::Winter));
    }

    proptest::proptest! {
        #[test]
        fn dates_round_trip(days in -4_000_000_i64..4_000_000) {
            let d = Date::from_unix_days(days);
            proptest::prop_assert_eq!(d.and_then(Date::days_from_unix), Ok(days));
            let next = Date::from_unix_days(days + 1);
            proptest::prop_assert!(d.is_ok() && d.ok() < next.ok());
        }
    }
}
