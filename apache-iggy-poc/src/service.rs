use crate::broker::BrokerError;
use crate::order::{Ledger, Order};
use std::future::Future;

pub struct Placement {
    pub partition: u32,
    pub offset: u64,
}

pub struct Delivery {
    pub payload: Vec<u8>,
    pub placement: Placement,
}

pub trait OrderPublisher {
    fn publish(&self, order: &Order)
    -> impl Future<Output = Result<Placement, BrokerError>> + Send;
}

pub trait OrderSource {
    fn next(&mut self) -> impl Future<Output = Result<Option<Delivery>, BrokerError>> + Send;
    fn commit(&mut self) -> impl Future<Output = Result<(), BrokerError>> + Send;
}

pub async fn produce<P: OrderPublisher>(
    publisher: &P,
    orders: impl Iterator<Item = Order>,
) -> Result<u64, BrokerError> {
    let mut sent = 0;
    for order in orders {
        let Placement { partition, offset } = publisher.publish(&order).await?;
        tracing::info!(
            order.id,
            order.customer,
            order.cents,
            partition,
            offset,
            "order sent"
        );
        sent += 1;
    }
    Ok(sent)
}

pub async fn consume<S: OrderSource>(source: &mut S) -> Result<Ledger, BrokerError> {
    let mut ledger = Ledger::default();
    while let Some(Delivery { payload, placement }) = source.next().await? {
        let Placement { partition, offset } = placement;
        match serde_json::from_slice::<Order>(&payload) {
            Ok(order) => {
                tracing::info!(
                    order.id,
                    order.customer,
                    order.cents,
                    partition,
                    offset,
                    "order received"
                );
                ledger.accept(order);
            }
            Err(error) => {
                tracing::warn!(%error, partition, offset, "order rejected");
                ledger.reject();
            }
        }
        source.commit().await?;
    }
    Ok(ledger)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, VecDeque};

    struct FakeSource {
        pending: VecDeque<&'static str>,
        commits: usize,
        commit_fails: bool,
    }

    impl FakeSource {
        fn with(payloads: &[&'static str]) -> Self {
            Self {
                pending: payloads.iter().copied().collect(),
                commits: 0,
                commit_fails: false,
            }
        }
    }

    impl OrderSource for FakeSource {
        async fn next(&mut self) -> Result<Option<Delivery>, BrokerError> {
            Ok(self.pending.pop_front().map(|payload| Delivery {
                payload: payload.as_bytes().to_vec(),
                placement: Placement {
                    partition: 0,
                    offset: 0,
                },
            }))
        }

        async fn commit(&mut self) -> Result<(), BrokerError> {
            if self.commit_fails {
                return Err(BrokerError::Unconfirmed);
            }
            self.commits += 1;
            Ok(())
        }
    }

    #[tokio::test]
    async fn totals_are_kept_per_customer() {
        let mut source = FakeSource::with(&[
            r#"{"id":1,"customer":"ana","cents":100}"#,
            r#"{"id":2,"customer":"bob","cents":250}"#,
            r#"{"id":3,"customer":"ana","cents":300}"#,
        ]);

        let ledger = consume(&mut source).await.unwrap();

        assert_eq!(
            ledger.cents_by_customer,
            BTreeMap::from([("ana".to_owned(), 400), ("bob".to_owned(), 250)])
        );
    }

    #[tokio::test]
    async fn a_broken_order_is_committed_so_it_never_blocks_the_partition() {
        let mut source =
            FakeSource::with(&["not json", r#"{"id":2,"customer":"bob","cents":250}"#]);

        let ledger = consume(&mut source).await.unwrap();

        assert_eq!((ledger.orders, ledger.rejected), (1, 1));
        assert_eq!(source.commits, 2);
    }

    #[tokio::test]
    async fn a_failed_commit_stops_the_worker_so_later_offsets_cannot_hide_it() {
        let mut source = FakeSource::with(&[
            r#"{"id":1,"customer":"ana","cents":100}"#,
            r#"{"id":2,"customer":"bob","cents":250}"#,
        ]);
        source.commit_fails = true;

        let result = consume(&mut source).await;

        assert!(matches!(result, Err(BrokerError::Unconfirmed)));
        assert_eq!(source.pending.len(), 1);
    }
}
