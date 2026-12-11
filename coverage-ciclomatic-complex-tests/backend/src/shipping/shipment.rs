use super::quote::{Parcel, Quote, Speed, Zone};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Created,
    PickedUp,
    InTransit,
    Delivered,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    PickUp,
    Depart,
    Deliver,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct ShipmentId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    pub from: Status,
    pub event: Event,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot {:?} a shipment that is {:?}",
            self.event, self.from
        )
    }
}

impl std::error::Error for TransitionError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shipment {
    pub id: ShipmentId,
    pub parcel: Parcel,
    pub zone: Zone,
    pub speed: Speed,
    pub quote: Quote,
    pub status: Status,
    pub history: Vec<Status>,
}

pub fn next_status(from: Status, event: Event) -> Result<Status, TransitionError> {
    match (from, event) {
        (Status::Created, Event::PickUp) => Ok(Status::PickedUp),
        (Status::PickedUp, Event::Depart) => Ok(Status::InTransit),
        (Status::InTransit, Event::Deliver) => Ok(Status::Delivered),
        (Status::Created | Status::PickedUp, Event::Cancel) => Ok(Status::Cancelled),
        _ => Err(TransitionError { from, event }),
    }
}

impl Shipment {
    pub fn new(id: ShipmentId, parcel: Parcel, zone: Zone, speed: Speed, quote: Quote) -> Self {
        Self {
            id,
            parcel,
            zone,
            speed,
            quote,
            status: Status::Created,
            history: vec![Status::Created],
        }
    }

    pub fn apply(&self, event: Event) -> Result<Shipment, TransitionError> {
        let status = next_status(self.status, event)?;
        let history = self.history.iter().copied().chain([status]).collect();
        Ok(Shipment {
            status,
            history,
            ..self.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_happy_path_walks_every_step_so_tracking_shows_the_full_trip() {
        let path = [Event::PickUp, Event::Depart, Event::Deliver]
            .iter()
            .try_fold(Status::Created, |status, event| next_status(status, *event));
        assert_eq!(path, Ok(Status::Delivered));
    }

    #[test]
    fn a_parcel_already_on_the_road_cannot_be_cancelled_so_drivers_are_not_recalled() {
        assert_eq!(
            next_status(Status::InTransit, Event::Cancel),
            Err(TransitionError {
                from: Status::InTransit,
                event: Event::Cancel
            })
        );
    }

    #[test]
    fn a_picked_up_parcel_can_still_be_cancelled_so_the_depot_can_return_it() {
        assert_eq!(
            next_status(Status::PickedUp, Event::Cancel),
            Ok(Status::Cancelled)
        );
    }

    #[test]
    fn delivery_needs_the_parcel_in_transit_so_no_one_marks_a_box_delivered_from_the_shelf() {
        assert_eq!(
            next_status(Status::Created, Event::Deliver),
            Err(TransitionError {
                from: Status::Created,
                event: Event::Deliver
            })
        );
    }

    #[test]
    fn the_transition_error_names_event_and_state_so_support_knows_what_was_tried() {
        assert_eq!(
            TransitionError {
                from: Status::Delivered,
                event: Event::Cancel
            }
            .to_string(),
            "cannot Cancel a shipment that is Delivered"
        );
    }

    mod props {
        use super::super::*;
        use proptest::prelude::*;

        fn event() -> impl Strategy<Value = Event> {
            prop_oneof![
                Just(Event::PickUp),
                Just(Event::Depart),
                Just(Event::Deliver),
                Just(Event::Cancel)
            ]
        }

        fn status() -> impl Strategy<Value = Status> {
            prop_oneof![
                Just(Status::Created),
                Just(Status::PickedUp),
                Just(Status::InTransit),
                Just(Status::Delivered),
                Just(Status::Cancelled)
            ]
        }

        proptest! {
            #[test]
            fn finished_shipments_accept_no_event_so_closed_records_stay_closed(e in event(), delivered in any::<bool>()) {
                let from = if delivered { Status::Delivered } else { Status::Cancelled };
                prop_assert_eq!(next_status(from, e), Err(TransitionError { from, event: e }));
            }

            #[test]
            fn delivered_is_only_reached_from_in_transit_so_proof_of_trip_exists(from in status(), e in event()) {
                if next_status(from, e) == Ok(Status::Delivered) {
                    prop_assert_eq!(from, Status::InTransit);
                }
            }
        }
    }
}
