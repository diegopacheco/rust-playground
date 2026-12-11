use serde::{Deserialize, Serialize};
use std::fmt;

pub const MAX_GRAMS: u32 = 30_000;
pub const MAX_SIDE_CM: u32 = 150;
const CUBIC_CM_PER_GRAM: u64 = 5;
const STEP_GRAMS: u32 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Local,
    National,
    International,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speed {
    Standard,
    Express,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Parcel {
    pub weight_grams: u32,
    pub length_cm: u32,
    pub width_cm: u32,
    pub height_cm: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Cents(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub billable_grams: u32,
    pub base: Cents,
    pub weight_charge: Cents,
    pub express_surcharge: Cents,
    pub total: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuoteError {
    EmptyParcel,
    MissingDimension,
    TooHeavy { max_grams: u32 },
    Oversize { max_cm: u32 },
}

impl fmt::Display for QuoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuoteError::EmptyParcel => write!(f, "parcel weight must be above 0 grams"),
            QuoteError::MissingDimension => {
                write!(f, "every side of the parcel must be above 0 cm")
            }
            QuoteError::TooHeavy { max_grams } => {
                write!(f, "parcel is over the {max_grams} grams limit")
            }
            QuoteError::Oversize { max_cm } => {
                write!(f, "a parcel side is over the {max_cm} cm limit")
            }
        }
    }
}

impl std::error::Error for QuoteError {}

struct Rate {
    base: u64,
    per_step: u64,
}

fn rate(zone: Zone) -> Rate {
    match zone {
        Zone::Local => Rate {
            base: 500,
            per_step: 100,
        },
        Zone::National => Rate {
            base: 900,
            per_step: 200,
        },
        Zone::International => Rate {
            base: 2500,
            per_step: 600,
        },
    }
}

fn validate(parcel: &Parcel) -> Result<(), QuoteError> {
    let sides = [parcel.length_cm, parcel.width_cm, parcel.height_cm];
    if parcel.weight_grams == 0 {
        return Err(QuoteError::EmptyParcel);
    }
    if parcel.weight_grams > MAX_GRAMS {
        return Err(QuoteError::TooHeavy {
            max_grams: MAX_GRAMS,
        });
    }
    if sides.contains(&0) {
        return Err(QuoteError::MissingDimension);
    }
    if sides.iter().any(|side| *side > MAX_SIDE_CM) {
        return Err(QuoteError::Oversize {
            max_cm: MAX_SIDE_CM,
        });
    }
    Ok(())
}

pub fn billable_grams(parcel: &Parcel) -> u32 {
    let volume =
        u64::from(parcel.length_cm) * u64::from(parcel.width_cm) * u64::from(parcel.height_cm);
    let volumetric = u32::try_from(volume.div_ceil(CUBIC_CM_PER_GRAM)).unwrap_or(u32::MAX);
    parcel.weight_grams.max(volumetric)
}

fn surcharge(speed: Speed, subtotal: u64) -> u64 {
    match speed {
        Speed::Standard => 0,
        Speed::Express => subtotal.div_ceil(2),
    }
}

pub fn quote(parcel: &Parcel, zone: Zone, speed: Speed) -> Result<Quote, QuoteError> {
    validate(parcel)?;
    let billable = billable_grams(parcel);
    let rate = rate(zone);
    let extra_steps = u64::from(billable.div_ceil(STEP_GRAMS).saturating_sub(1));
    let weight_charge = extra_steps * rate.per_step;
    let subtotal = rate.base + weight_charge;
    let express_surcharge = surcharge(speed, subtotal);
    Ok(Quote {
        billable_grams: billable,
        base: Cents(rate.base),
        weight_charge: Cents(weight_charge),
        express_surcharge: Cents(express_surcharge),
        total: Cents(subtotal + express_surcharge),
    })
}

#[cfg(test)]
pub fn a_parcel(weight_grams: u32) -> Parcel {
    Parcel {
        weight_grams,
        length_cm: 10,
        width_cm: 10,
        height_cm: 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(parcel: Parcel, zone: Zone, speed: Speed) -> Result<u64, QuoteError> {
        quote(&parcel, zone, speed).map(|q| q.total.0)
    }

    #[test]
    fn the_first_half_kilo_costs_only_the_zone_base_so_small_letters_stay_cheap() {
        assert_eq!(total(a_parcel(500), Zone::Local, Speed::Standard), Ok(500));
    }

    #[test]
    fn one_gram_over_a_step_pays_the_whole_next_step_so_carriers_are_never_underpaid() {
        assert_eq!(total(a_parcel(501), Zone::Local, Speed::Standard), Ok(600));
    }

    #[test]
    fn express_adds_half_the_price_rounded_up_so_the_fast_lane_covers_its_cost() {
        assert_eq!(
            quote(&a_parcel(1000), Zone::National, Speed::Express),
            Ok(Quote {
                billable_grams: 1000,
                base: Cents(900),
                weight_charge: Cents(200),
                express_surcharge: Cents(550),
                total: Cents(1650),
            })
        );
    }

    #[test]
    fn odd_subtotals_round_the_express_surcharge_up_so_no_half_cent_is_lost() {
        assert_eq!(surcharge(Speed::Express, 1101), 551);
    }

    #[test]
    fn big_light_boxes_pay_by_volume_so_pillows_do_not_ship_at_feather_price() {
        let pillow = Parcel {
            weight_grams: 1000,
            length_cm: 50,
            width_cm: 40,
            height_cm: 30,
        };
        assert_eq!(
            total(pillow, Zone::International, Speed::Standard),
            Ok(16_300)
        );
    }

    #[test]
    fn an_empty_parcel_is_refused_so_nobody_ships_air_for_free() {
        assert_eq!(
            total(a_parcel(0), Zone::Local, Speed::Standard),
            Err(QuoteError::EmptyParcel)
        );
    }

    #[test]
    fn the_weight_limit_is_inclusive_so_a_30_kilo_box_is_still_accepted() {
        assert_eq!(
            total(a_parcel(30_000), Zone::Local, Speed::Standard),
            Ok(6_400)
        );
        assert_eq!(
            total(a_parcel(30_001), Zone::Local, Speed::Standard),
            Err(QuoteError::TooHeavy { max_grams: 30_000 })
        );
    }

    #[test]
    fn a_flat_side_of_zero_cm_is_refused_so_volume_pricing_cannot_be_dodged() {
        let flat = Parcel {
            height_cm: 0,
            ..a_parcel(100)
        };
        assert_eq!(
            total(flat, Zone::Local, Speed::Standard),
            Err(QuoteError::MissingDimension)
        );
    }

    #[test]
    fn a_side_over_150_cm_is_refused_so_vans_are_not_given_furniture() {
        let long = Parcel {
            length_cm: 151,
            ..a_parcel(100)
        };
        assert_eq!(
            total(long, Zone::Local, Speed::Standard),
            Err(QuoteError::Oversize { max_cm: 150 })
        );
    }

    #[test]
    fn errors_explain_the_limit_so_the_api_caller_can_fix_the_request() {
        assert_eq!(
            QuoteError::TooHeavy { max_grams: 30_000 }.to_string(),
            "parcel is over the 30000 grams limit"
        );
        assert_eq!(
            QuoteError::Oversize { max_cm: 150 }.to_string(),
            "a parcel side is over the 150 cm limit"
        );
        assert_eq!(
            QuoteError::EmptyParcel.to_string(),
            "parcel weight must be above 0 grams"
        );
        assert_eq!(
            QuoteError::MissingDimension.to_string(),
            "every side of the parcel must be above 0 cm"
        );
    }

    mod props {
        use super::super::*;
        use proptest::prelude::*;

        fn zone() -> impl Strategy<Value = Zone> {
            prop_oneof![
                Just(Zone::Local),
                Just(Zone::National),
                Just(Zone::International)
            ]
        }

        fn parcel() -> impl Strategy<Value = Parcel> {
            (
                1u32..=MAX_GRAMS,
                1u32..=MAX_SIDE_CM,
                1u32..=MAX_SIDE_CM,
                1u32..=MAX_SIDE_CM,
            )
                .prop_map(|(w, l, d, h)| Parcel {
                    weight_grams: w,
                    length_cm: l,
                    width_cm: d,
                    height_cm: h,
                })
        }

        proptest! {
            #[test]
            fn the_total_is_always_the_sum_of_its_parts_so_the_invoice_lines_add_up(p in parcel(), z in zone(), express in any::<bool>()) {
                let speed = if express { Speed::Express } else { Speed::Standard };
                let q = quote(&p, z, speed).unwrap();
                prop_assert_eq!(q.total.0, q.base.0 + q.weight_charge.0 + q.express_surcharge.0);
            }

            #[test]
            fn adding_weight_never_lowers_the_price_so_customers_cannot_game_the_scale(p in parcel(), z in zone(), extra in 0u32..1000) {
                let heavier = Parcel { weight_grams: (p.weight_grams + extra).min(MAX_GRAMS), ..p };
                prop_assert!(quote(&heavier, z, Speed::Standard).unwrap().total >= quote(&p, z, Speed::Standard).unwrap().total);
            }

            #[test]
            fn express_never_costs_less_than_standard_so_the_upsell_is_honest(p in parcel(), z in zone()) {
                prop_assert!(quote(&p, z, Speed::Express).unwrap().total > quote(&p, z, Speed::Standard).unwrap().total);
            }

            #[test]
            fn billable_weight_is_never_below_the_scale_weight_so_volume_only_adds(p in parcel()) {
                prop_assert!(billable_grams(&p) >= p.weight_grams);
            }
        }
    }
}
