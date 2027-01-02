//! Authoring only. Compare two authorized cash amounts using CAL-01 device
//! receipts, before forming anyone. An [Approved] candidate still has to
//! complete the fit and independent validation months with the same rules.
//! These budget checks never create stock, hire a worker or advance a clock.
use super::*;

#[cfg(test)]
mod tests;

const STATION: u32 = 80;
const DAYS: u32 = 30;
const FOOD: u32 = 3 * 16 * DAYS;
const SERVICE: u32 = 2 + DAYS - 1;

fn settings(cash: u32) -> Values {
    Values {
        portions: 100,
        materials: 4096,
        cash,
        seconds_per_portion: 60,
        inputs_per_portion: 1,
        wage_per_second: 1,
        vacancies: 3,
        tools: 75,
    }
}

/// Independent author requests, each with a fixed, finite search budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Goal {
    /// Supply the authorized food blocks, tuition and paid workshop.
    Production,
    /// Also provide five meals per person per day, including initial stock.
    FullMeals,
}

impl Goal {
    /// Both lists may change only initial workshop cash, in this order.
    #[must_use]
    pub const fn budgets(self) -> [u32; 2] {
        match self {
            Self::Production | Self::FullMeals => [43_200, 1_000_000],
        }
    }

    fn check(self, f: Forecast) -> Option<Limit> {
        let required = match self {
            Self::Production => FOOD,
            Self::FullMeals => 5 * 100 * DAYS - f.values.portions,
        };
        if f.by_material < required + SERVICE {
            return Some(Limit::Stock);
        }
        if f.by_cash < required {
            return Some(Limit::Payroll);
        }
        None
    }
}

/// First binding resource shortfall in the prescribed screening order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Limit {
    /// Material for food and service is insufficient, even before losses.
    Stock,
    /// The employer cannot cover the required number of paid cycles.
    Payroll,
}

/// A complete, immutable entry in the two-attempt report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attempt {
    /// Original parameter assessment. Its time ceiling covers a single day.
    pub forecast: Forecast,
    /// A resource refusal precludes forming the trial village.
    pub refusal: Option<Limit>,
}

/// The two receipts and their target. Neither attempt is lost on exhaustion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Screening {
    goal: Goal,
    attempts: [Attempt; 2],
}

/// Fixed trial contract. The game never receives this type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Approved(Values);

impl Screening {
    /// Request both forecasts at the reference site before formation.
    ///
    /// # Errors
    /// Propagates map, scenario, submission and invalid receipt errors.
    pub fn run(
        gpu: &LocalGpu,
        village: &AuthoredVillage<'_>,
        goal: Goal,
        block: u32,
    ) -> Result<Self> {
        let assess = |cash| {
            Design {
                // Assessments contain no draws. Formation gets its own reserved seed.
                seed: 98_631,
                workshop: STATION,
                settings: Settings::Explicit(settings(cash)),
            }
            .assess(gpu, village, block)
        };
        let [low, high] = goal.budgets();
        Self::read(goal, [assess(low)?, assess(high)?])
    }

    fn read(goal: Goal, forecasts: [Forecast; 2]) -> Result<Self> {
        for (f, cash) in forecasts.into_iter().zip(goal.budgets()) {
            let covered = u64::from(f.by_cash) * 60;
            if f.values != settings(cash)
                || f.by_material != f.values.materials
                || f.by_time != 180
                || !(covered..covered + 60).contains(&u64::from(cash))
            {
                return Err(BAD);
            }
        }
        let attempts = forecasts.map(|forecast| Attempt {
            forecast,
            refusal: goal.check(forecast),
        });
        Ok(Self { goal, attempts })
    }

    /// Original target of this search.
    #[must_use]
    pub fn goal(&self) -> Goal {
        self.goal
    }

    /// Both receipts, in the order authorized by the creator.
    #[must_use]
    pub fn attempts(&self) -> [Attempt; 2] {
        self.attempts
    }

    /// First trial with sufficient resources, or none after exhaustion.
    #[must_use]
    pub fn approved(&self) -> Option<Approved> {
        self.attempts
            .iter()
            .find(|a| a.refusal.is_none())
            .map(|a| Approved(a.forecast.values))
    }
}

impl Approved {
    /// Read the reference terms without granting the ability to replace them.
    #[must_use]
    pub fn values(self) -> Values {
        self.0
    }

    fn design(self, seed: u64, crisis: bool) -> Design {
        let values = if crisis {
            Values {
                portions: 60,
                ..self.0
            }
        } else {
            self.0
        };
        Design {
            seed,
            workshop: STATION,
            settings: Settings::Explicit(values),
        }
    }

    /// Form a fresh trial using the frozen candidate. The scenario alone
    /// selects the predeclared 40-portion shortage.
    ///
    /// # Errors
    /// Propagates parameter, formation and station errors from [Design::form].
    pub fn form<'a>(
        self,
        gpu: &LocalGpu,
        village: &AuthoredVillage<'a>,
        seed: u64,
        block: u32,
    ) -> Result<Foundation<'a>> {
        self.design(seed, village.map().scenario().crisis)
            .form(gpu, village, block)
    }
}
