//! Proportional recipe allocation and the Solow request law (appendices D–E).
use super::{Economy, Q};
use crate::{Error, Result};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Goods {
    pub housing: u64,
    pub transit: u64,
}

pub(super) const INITIAL: Goods = Goods {
    housing: 4 * Q,
    transit: 3 * Q,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Inputs {
    pub metal: u64,
    pub timber: u64,
    pub power: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Constraint {
    Metal,
    Timber,
    Power,
    None,
}

impl Goods {
    pub fn total(self) -> u64 {
        self.housing + self.transit
    }
    pub fn ingredients(self) -> Inputs {
        Inputs {
            metal: self.housing + 2 * self.transit,
            timber: 2 * self.housing + self.transit,
            power: 3 * self.housing + 4 * self.transit,
        }
    }

    // Both final goods need every resource. Recovery uses only power, so
    // it can still expand after a metal or timber bottleneck binds.
    pub(super) fn allocate(self, available: Inputs, recovery: u64) -> (Self, u64, Constraint) {
        let need = self.ingredients();
        let (mut n, mut d, mut binding) = (1, 1, Constraint::None);
        for (supply, demand, resource) in [
            (available.metal, need.metal, Constraint::Metal),
            (available.timber, need.timber, Constraint::Timber),
            (available.power, need.power + recovery, Constraint::Power),
        ] {
            if supply * d < n * demand {
                (n, d, binding) = (supply, demand, resource);
            }
        }
        let goods = Self {
            housing: self.housing * n / d,
            transit: self.transit * n / d,
        };
        let recovered = recovery.min(available.power - goods.ingredients().power);
        (goods, recovered, binding)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EconomyState {
    pub capital: u64,
    pub workers: u64,
    pub productivity: u64,
    pub request: Goods,
}

impl EconomyState {
    pub(super) fn next(
        self,
        law: Economy,
        produced: Goods,
        capital: u64,
        population_workers: Option<u64>,
    ) -> Result<Self> {
        if law == Economy::Constant {
            return Ok(Self { capital, ..self });
        }
        let workers = population_workers.unwrap_or_else(|| {
            self.workers + self.workers * (150 * Q - self.workers) / (50 * 150 * Q)
        });
        let productivity = self.productivity + self.productivity / 100;
        // α=1/2. Square before dividing to avoid prematurely rounding the
        // small annual growth factor. Capital, workers and productivity are
        // strictly positive throughout a run. Investment is from actual use.
        let scale = |y: u64| -> Result<u64> {
            let square = u128::from(y).pow(2)
                * u128::from(capital)
                * u128::from(workers)
                * u128::from(productivity)
                / (u128::from(self.capital)
                    * u128::from(self.workers)
                    * u128::from(self.productivity));
            u64::try_from(square.isqrt()).map_err(|_| Error::Balance("Solow request"))
        };
        let request = Goods {
            housing: scale(produced.housing)?,
            transit: scale(produced.transit)?,
        };
        Ok(Self {
            capital,
            workers,
            productivity,
            request,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocate_shared_power_then_redistribute_surplus() {
        let mut available = Inputs {
            metal: 10 * Q,
            timber: 11 * Q,
            power: 15 * Q,
        };
        let half = Goods {
            housing: 2 * Q,
            transit: 1500,
        };
        assert_eq!(
            INITIAL.allocate(available, 6 * Q),
            (half, 3 * Q, Constraint::Power)
        );
        available.metal = 5 * Q;
        available.power = 30 * Q;
        assert_eq!(
            INITIAL.allocate(available, 6 * Q),
            (half, 6 * Q, Constraint::Metal)
        );
    }
}
