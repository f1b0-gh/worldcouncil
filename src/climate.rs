//! Illustrative carbon and two-layer heat model. The only rounding is integer
//! division towards zero. Truncation of carbon transfers stays in the source pool.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Pathway {
    #[default]
    Legacy,
    Decline,
    Steady,
    Rise,
}
impl Pathway {
    pub fn outside(self, year: u32) -> Result<u64> {
        self.residual(year, 8300)
    }

    pub(crate) fn residual(self, year: u32, base: u64) -> Result<u64> {
        if !(2025..2100).contains(&year) {
            return Err(Error::Invalid("Climate year outside 2025–2099"));
        }
        let offset = u64::from((year - 2025).min(30));
        match self {
            Self::Decline => Ok(base * (30 - offset) / 30),
            Self::Steady => Ok(base),
            Self::Rise => Ok(base + 130 * offset),
            Self::Legacy => Err(Error::Invalid("Legacy uses a different heat rule")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scenario {
    pub pathway: Pathway,
    pub horizon: u32,
    pub weather_seed: Option<u32>,
}
impl Default for Scenario {
    fn default() -> Self {
        Self {
            pathway: Pathway::Legacy,
            horizon: 2055,
            weather_seed: None,
        }
    }
}
impl Scenario {
    pub fn validate(self) -> Result<()> {
        if !matches!(self.horizon, 2055 | 2100)
            || (self.pathway == Pathway::Legacy && self != Self::default())
        {
            return Err(Error::Invalid("Unsupported campaign or weather"));
        }
        Ok(())
    }
    pub fn drought(self, year: u32) -> u32 {
        match self.weather_seed {
            None => [0, 1, 0, 4, 2][(year % 5) as usize],
            Some(seed) => crate::draw(seed, 0x44454c54, year) % 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MtC(u64);
impl MtC {
    pub fn value(self) -> u64 {
        self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MicroKelvin(i64);
impl MicroKelvin {
    /// 2025 human-induced warming estimate, used as an opening proxy in World v2.
    pub(crate) fn world_2025() -> Self {
        Self(1_370_000)
    }
    pub fn value(self) -> i64 {
        self.0
    }
}

/// Annual inputs for independent runs, or from a sector's production ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Emissions {
    pub year: u32,
    pub sector_mtc: u64,
    pub outside_mtc: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub year: u32,
    pub climate: Climate,
    pub co2_forcing_uw: i64,
    pub exchange_uw: i64,
    pub opening_pressure: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Climate {
    #[serde(skip)]
    year: u32,
    #[serde(skip)]
    initial: u64,
    persistent: MtC,
    slow: MtC,
    fast: MtC,
    sink: MtC,
    emissions: MtC,
    pub sector: MtC,
    pub outside: MtC,
    pub milli_ppm: u64,
    pub surface: MicroKelvin,
    pub deep: MicroKelvin,
}
impl Default for Climate {
    fn default() -> Self {
        Self {
            year: 2025,
            initial: 296800,
            persistent: MtC(100000),
            slow: MtC(154800),
            fast: MtC(42000),
            sink: MtC(0),
            emissions: MtC(0),
            sector: MtC(0),
            outside: MtC(0),
            milli_ppm: 420000,
            surface: MicroKelvin(1_200_000),
            deep: MicroKelvin(300_000),
        }
    }
}

// ln(C/280) = 2 atanh((C-280)/(C+280)). In this bounded campaign
// C < 1000 ppm. Products of two scaled values fit in i64 (scale 10^9).
fn forcing(milli_ppm: i64) -> i64 {
    let scale = 1_000_000_000;
    let x = (milli_ppm - 280_000) * scale / (milli_ppm + 280_000);
    let mut power = x;
    let mut sum = 0;
    for n in 0..24 {
        sum += power / (2 * n + 1);
        power = (power * x / scale) * x / scale;
    }
    2 * sum * 535 / 100_000 // microwatts per square metre
}
impl Climate {
    /// World v1 uses a 423.54 ppm opening proxy and 7,100 MtC first-year
    /// uptake. The pool partition is illustrative. See spec/world.md.
    pub(crate) fn world() -> Self {
        Self {
            initial: 304305,
            persistent: MtC(64805),
            slow: MtC(112500),
            fast: MtC(127000),
            milli_ppm: 423540,
            ..Self::default()
        }
    }

    pub fn accounted_mtc(self) -> u64 {
        self.persistent.0 + self.slow.0 + self.fast.0 + self.sink.0
    }
    pub fn cumulative_mtc(self) -> u64 {
        self.emissions.0
    }
    pub fn pressure(self) -> u32 {
        ((self.surface.0 - 1_200_000).max(0) / 300_000) as u32
    }
    pub fn advance(&mut self, year: u32, fuel: u32, path: Pathway) -> Result<()> {
        if !(2025..2100).contains(&year) || fuel > 8 {
            return Err(Error::Invalid("Invalid climate step"));
        }
        *self = self
            .step(Emissions {
                year,
                sector_mtc: u64::from(fuel) * 200,
                outside_mtc: path.outside(year)?,
            })?
            .climate;
        Ok(())
    }

    /// Simultaneous heat update from the opening temperatures. Invalid steps
    /// return no successor and leave the caller's opening state intact.
    pub fn step(mut self, input: Emissions) -> Result<Observation> {
        if input.year != self.year || self.year >= 2100 {
            return Err(Error::Invalid(
                "Expected consecutive years from 2025 through 2099",
            ));
        }
        let emitted = input
            .outside_mtc
            .checked_add(input.sector_mtc)
            .filter(|&v| v <= 1_526_400)
            .ok_or(Error::Invalid("Emissions exceed atmospheric model range"))?;
        let opening_pressure = self.pressure();
        self.outside = MtC(input.outside_mtc);
        self.sector = MtC(input.sector_mtc);
        self.year += 1;
        let (slow_loss, fast_loss) = (self.slow.0 / 150, self.fast.0 / 20);
        self.sink.0 += slow_loss + fast_loss;
        self.emissions.0 += emitted;
        let (persistent, slow) = (emitted / 5, emitted * 3 / 10);
        self.persistent.0 += persistent;
        self.slow.0 = self.slow.0 - slow_loss + slow;
        self.fast.0 = self.fast.0 - fast_loss + emitted - persistent - slow;
        let air = self.persistent.0 + self.slow.0 + self.fast.0;
        if air + self.sink.0 != self.initial + self.emissions.0 {
            return Err(Error::Balance("atmospheric carbon"));
        }
        self.milli_ppm = 280_000 + air * 1000 / 2120;
        if air > 1_526_400 {
            return Err(Error::Invalid("CO2 outside the model range"));
        }
        let exchange = 7 * (self.surface.0 - self.deep.0) / 10;
        let co2_forcing_uw = forcing(self.milli_ppm as i64);
        self.surface.0 += (co2_forcing_uw + 500_000 - 12 * self.surface.0 / 10 - exchange) / 8;
        self.deep.0 += exchange / 100;
        Ok(Observation {
            year: input.year,
            climate: self,
            co2_forcing_uw,
            exchange_uw: exchange,
            opening_pressure,
        })
    }
}

pub fn replay(inputs: &[Emissions]) -> Result<Vec<Observation>> {
    if !(1..=75).contains(&inputs.len()) {
        return Err(Error::Invalid("Supply 1–75 annual emissions records"));
    }
    let mut state = Climate::default();
    inputs
        .iter()
        .map(|&input| {
            let row = state.step(input)?;
            state = row.climate;
            Ok(row)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forcing_reference_and_ocean_lag() -> Result<()> {
        for c in (280000..=1000000).step_by(1000) {
            let reference = 5.35 * (c as f64 / 280000.0).ln();
            assert!((forcing(c) as f64 / 1e6 - reference).abs() < 0.000002);
        }
        assert_eq!(forcing(280000), 0);
        for path in [Pathway::Decline, Pathway::Steady, Pathway::Rise] {
            let (mut pulse, mut control) = (Climate::default(), Climate::default());
            let mut first = None;
            for year in 2025..2100 {
                pulse.advance(year, if year == 2025 { 8 } else { 0 }, path)?;
                control.advance(year, 0, path)?;
                assert_eq!(pulse.emissions.0, control.emissions.0 + 1600);
                if year == 2025 {
                    assert_eq!(pulse.deep, control.deep);
                    assert!(pulse.surface.0 > control.surface.0);
                }
                if year == 2026 {
                    assert!(pulse.deep.0 > control.deep.0);
                }
                if pulse.pressure() != control.pressure() {
                    first.get_or_insert(year + 1);
                }
            }
            assert_eq!(first, (path == Pathway::Rise).then_some(2075));
        }
        Ok(())
    }
}
