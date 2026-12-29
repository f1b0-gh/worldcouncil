//! EcoDyco stock sheet (manual, appendix B). The private transition only
//! receives bounded quantities from the basin. One unit = 1,000 ticks.
use super::{Q, depreciate};
use crate::{Error, Result};
use serde::Serialize;

const P: u64 = 1_000_000; // potentials and resistance in millionths

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Stock {
    pub high: u64,
    pub ready: u64,
    pub low: u64,
    pub intensity: u64,
    pub capital: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sheet {
    pub gap_ppm: u64,
    pub resistance_ppm: u64,
    pub capacity: u64,
    pub gross: u64,
    pub loss: u64,
    pub extracted: u64,
    pub used: u64,
    pub recovered: u64,
    pub regenerated: u64,
    pub end: Stock,
}

#[derive(Clone, Copy)]
pub(super) struct Resource {
    pub opening: Stock,
    pub friction: u64,
    pub renewal_pct: u64,
}

impl Stock {
    pub fn total(self) -> u64 {
        self.high + self.ready + self.low
    }
}

// r L (1 − exp(−2L/T)). Invert the positive exponential series on [0,2].
// The first term omitted after 20 terms is < 5e-14.
fn regenerate(low: u64, total: u64, rate: u64) -> u64 {
    if low == 0 || rate == 0 {
        return 0;
    }
    const SCALE: u64 = 1_000_000_000;
    let (mut sum, mut term) = (SCALE, SCALE);
    for n in 1..=20 {
        term = term * 2 * low / (total * n);
        sum += term;
    }
    low * rate * (SCALE - SCALE * SCALE / sum) / (100 * SCALE)
}

#[derive(Clone, Copy)]
struct Curve {
    high: u64,
    gap: u64,
    resistance: u64,
}

impl Curve {
    fn new(open: Stock, resource: Resource) -> Result<Self> {
        let total = resource.opening.total();
        if open.total() != total || open.capital == 0 {
            return Err(Error::Balance("opening stock or capital"));
        }
        let high = P / 2 + P * open.high * open.high / total / total / 2;
        let clean = total - open.low;
        let low = P / 2 - P * clean * clean / total / total / 2;
        Ok(Self {
            high,
            gap: high - low,
            resistance: 4 + resource.friction * resource.opening.capital / open.capital,
        })
    }

    // Only the ascending branch is usable. At its peak, R I <= gap/2.
    // gap * Q <= 10^9, I <= 125,000,000 even at the resistance floor.
    fn net(self, intensity: u64) -> u64 {
        (self.gap * Q - self.resistance * intensity) * intensity / (P * Q)
    }

    fn peak(self, reserve: u64) -> u64 {
        (self.gap * Q / (2 * self.resistance)).min(reserve * P / self.high)
    }

    // Find the lowest representable intensity attaining the requested net
    // output. Searching on integer ticks avoids cancellation at small demand.
    fn solve(self, target: u64, peak: u64) -> u64 {
        if target > self.net(peak) {
            return peak;
        }
        let (mut lo, mut hi) = (0, peak);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.net(mid) < target {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

impl Resource {
    pub fn extract(self, open: Stock, request: u64) -> Result<Sheet> {
        let curve = Curve::new(open, self)?;
        let peak = curve.peak(open.high);
        let target = (request + request / 4).saturating_sub(open.ready);
        let desired = curve.solve(target, peak);
        let intensity = ((open.intensity + desired) / 2).min(peak);
        let gross = curve.high * intensity / P;
        let extracted = curve.net(intensity);
        let loss = gross - extracted;
        let regenerated = regenerate(open.low, open.total(), self.renewal_pct);
        Ok(Sheet {
            gap_ppm: curve.gap,
            resistance_ppm: curve.resistance,
            capacity: curve.net(peak),
            gross,
            loss,
            extracted,
            regenerated,
            used: 0,
            recovered: 0,
            end: Stock {
                high: open.high - gross + regenerated,
                ready: open.ready + extracted,
                low: open.low - regenerated + loss,
                intensity,
                capital: open.capital,
            },
        })
    }
}

impl Sheet {
    pub(super) fn settle(
        &mut self,
        open: Stock,
        used: u64,
        recovered: u64,
        investment: u64,
    ) -> Result<()> {
        if recovered + self.regenerated > open.low || used > self.end.ready {
            return Err(Error::Balance("overdrawn recovery or production"));
        }
        self.used = used;
        self.recovered = recovered;
        self.end.ready -= used;
        self.end.high += recovered;
        self.end.low = self.end.low - recovered + used;
        self.end.capital = depreciate(open.capital) + investment;
        if self.end.total() != open.total() || self.extracted > self.capacity {
            return Err(Error::Balance("stock conservation or extraction capacity"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lower_root_and_infeasible_target() {
        // G = I − 0.01 I². G=16 at I=20 and I=80. Gmax=25 at I=50.
        let curve = Curve {
            high: P,
            gap: P,
            resistance: 10_000,
        };
        let peak = curve.peak(100 * Q);
        assert_eq!(peak, 50 * Q);
        assert_eq!(curve.net(peak), 25 * Q);
        assert_eq!(curve.solve(16 * Q, peak), 20 * Q);
        assert_eq!(curve.solve(26 * Q, peak), peak);
        assert_eq!(curve.peak(7 * Q), 7 * Q);
        assert_eq!(curve.solve(0, peak), 0);
    }
    #[test]
    fn natural_recovery_matches_exponential() {
        for low in (0..=1_200_000).step_by(1200) {
            let reference = low as f64 * 0.18 * (1.0 - (-(low as f64) / 600_000.0).exp());
            assert!(regenerate(low, 1_200_000, 18).abs_diff(reference as u64) <= 1);
        }
    }
}
