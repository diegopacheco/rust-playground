use super::shipment::{Shipment, ShipmentId};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{PoisonError, RwLock};

pub trait ShipmentRepository: Send + Sync {
    fn save(&self, shipment: Shipment);
    fn find(&self, id: &ShipmentId) -> Option<Shipment>;
    fn all(&self) -> Vec<Shipment>;
}

pub trait IdGenerator: Send + Sync {
    fn next_id(&self) -> ShipmentId;
}

#[derive(Default)]
pub struct InMemoryShipments {
    items: RwLock<BTreeMap<ShipmentId, Shipment>>,
}

impl ShipmentRepository for InMemoryShipments {
    fn save(&self, shipment: Shipment) {
        self.items
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(shipment.id.clone(), shipment);
    }

    fn find(&self, id: &ShipmentId) -> Option<Shipment> {
        self.items
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned()
    }

    fn all(&self) -> Vec<Shipment> {
        self.items
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }
}

#[derive(Default)]
pub struct SequentialIds {
    last: AtomicU64,
}

impl IdGenerator for SequentialIds {
    fn next_id(&self) -> ShipmentId {
        let n = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        ShipmentId(format!("SHP-{n:06}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_zero_padded_and_sequential_so_listing_by_id_keeps_creation_order() {
        let ids = SequentialIds::default();
        let issued: Vec<ShipmentId> = (0..3).map(|_| ids.next_id()).collect();
        assert_eq!(
            issued,
            vec![
                ShipmentId("SHP-000001".into()),
                ShipmentId("SHP-000002".into()),
                ShipmentId("SHP-000003".into())
            ]
        );
    }
}
