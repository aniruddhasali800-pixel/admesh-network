use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Money {
    pub minor_units: i64,
    pub currency: Currency,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Currency {
    USD,
    EUR,
    GBP,
    INR,
}
impl Money {
    pub fn checked_add(self, other: Self) -> Option<Self> {
        (self.currency == other.currency)
            .then(|| self.minor_units.checked_add(other.minor_units))
            .flatten()
            .map(|minor_units| Self {
                minor_units,
                currency: self.currency,
            })
    }
}
#[cfg(test)]
mod tests {
    use super::{Currency, Money};
    #[test]
    fn checked_add_rejects_mixed_currency_and_overflow() {
        let one = Money {
            minor_units: 100,
            currency: Currency::USD,
        };
        assert_eq!(one.checked_add(one).map(|m| m.minor_units), Some(200));
        assert_eq!(
            one.checked_add(Money {
                minor_units: 1,
                currency: Currency::EUR
            }),
            None
        );
        assert_eq!(
            Money {
                minor_units: i64::MAX,
                currency: Currency::USD
            }
            .checked_add(one),
            None
        );
    }
}
