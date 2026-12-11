use super::quote::{Parcel, QuoteError, Speed, Zone, quote};
use super::repo::{IdGenerator, ShipmentRepository};
use super::shipment::{Event, Shipment, ShipmentId, TransitionError};
use serde::Deserialize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewShipment {
    pub parcel: Parcel,
    pub zone: Zone,
    pub speed: Speed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipmentError {
    Quote(QuoteError),
    NotFound(ShipmentId),
    Transition(TransitionError),
}

impl fmt::Display for ShipmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShipmentError::Quote(e) => e.fmt(f),
            ShipmentError::NotFound(id) => write!(f, "shipment {} not found", id.0),
            ShipmentError::Transition(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ShipmentError {}

impl From<QuoteError> for ShipmentError {
    fn from(e: QuoteError) -> Self {
        ShipmentError::Quote(e)
    }
}

impl From<TransitionError> for ShipmentError {
    fn from(e: TransitionError) -> Self {
        ShipmentError::Transition(e)
    }
}

pub struct ShipmentService<R: ShipmentRepository, I: IdGenerator> {
    repo: R,
    ids: I,
}

impl<R: ShipmentRepository, I: IdGenerator> ShipmentService<R, I> {
    pub fn new(repo: R, ids: I) -> Self {
        Self { repo, ids }
    }

    pub fn create(&self, request: NewShipment) -> Result<Shipment, ShipmentError> {
        let priced = quote(&request.parcel, request.zone, request.speed)?;
        let shipment = Shipment::new(
            self.ids.next_id(),
            request.parcel,
            request.zone,
            request.speed,
            priced,
        );
        self.repo.save(shipment.clone());
        Ok(shipment)
    }

    pub fn list(&self) -> Vec<Shipment> {
        self.repo.all()
    }

    pub fn advance(&self, id: &ShipmentId, event: Event) -> Result<Shipment, ShipmentError> {
        let current = self
            .repo
            .find(id)
            .ok_or_else(|| ShipmentError::NotFound(id.clone()))?;
        let next = current.apply(event)?;
        self.repo.save(next.clone());
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::super::quote::a_parcel;
    use super::super::repo::{InMemoryShipments, SequentialIds};
    use super::super::shipment::Status;
    use super::*;

    fn service() -> ShipmentService<InMemoryShipments, SequentialIds> {
        ShipmentService::new(InMemoryShipments::default(), SequentialIds::default())
    }

    fn local(weight_grams: u32) -> NewShipment {
        NewShipment {
            parcel: a_parcel(weight_grams),
            zone: Zone::Local,
            speed: Speed::Standard,
        }
    }

    #[test]
    fn a_created_shipment_is_stored_with_its_price_so_billing_matches_the_quote() {
        let svc = service();
        let created = svc.create(local(500)).unwrap();
        assert_eq!(
            (created.quote.total.0, created.status),
            (500, Status::Created)
        );
        assert_eq!(svc.list(), vec![created]);
    }

    #[test]
    fn an_invalid_parcel_is_not_stored_so_the_list_only_holds_shippable_boxes() {
        let svc = service();
        assert_eq!(
            svc.create(local(0)),
            Err(ShipmentError::Quote(QuoteError::EmptyParcel))
        );
        assert_eq!(svc.list(), vec![]);
    }

    #[test]
    fn advancing_keeps_the_full_history_so_tracking_can_show_every_scan() {
        let svc = service();
        let id = svc.create(local(500)).unwrap().id;
        svc.advance(&id, Event::PickUp).unwrap();
        let moved = svc.advance(&id, Event::Depart).unwrap();
        assert_eq!(
            moved.history,
            vec![Status::Created, Status::PickedUp, Status::InTransit]
        );
        assert_eq!(svc.list()[0].status, Status::InTransit);
    }

    #[test]
    fn an_unknown_id_is_reported_as_not_found_so_the_api_answers_404() {
        let missing = ShipmentId("SHP-999999".into());
        assert_eq!(
            service().advance(&missing, Event::PickUp),
            Err(ShipmentError::NotFound(missing.clone()))
        );
        assert_eq!(
            ShipmentError::NotFound(missing).to_string(),
            "shipment SHP-999999 not found"
        );
    }

    #[test]
    fn a_refused_transition_leaves_the_stored_shipment_untouched_so_state_never_half_changes() {
        let svc = service();
        let created = svc.create(local(500)).unwrap();
        assert_eq!(
            svc.advance(&created.id, Event::Deliver),
            Err(ShipmentError::Transition(TransitionError {
                from: Status::Created,
                event: Event::Deliver
            }))
        );
        assert_eq!(svc.list(), vec![created]);
    }
}
