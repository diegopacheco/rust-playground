use crate::config::Config;
use crate::order::Order;
use crate::service::{Delivery, OrderPublisher, OrderSource, Placement};
use futures_util::StreamExt;
use iggy::prelude::*;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

const PARTITIONS: u32 = 3;

#[derive(Debug)]
pub enum BrokerError {
    Client(IggyError),
    Read(Box<ReadError>),
    Encode(serde_json::Error),
    Unconfirmed,
}

impl fmt::Display for BrokerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Client(error) => write!(f, "iggy client: {error}"),
            Self::Read(error) => write!(f, "iggy read: {error}"),
            Self::Encode(error) => write!(f, "order encoding: {error}"),
            Self::Unconfirmed => write!(f, "iggy did not confirm the operation"),
        }
    }
}

impl std::error::Error for BrokerError {}

impl From<IggyError> for BrokerError {
    fn from(error: IggyError) -> Self {
        Self::Client(error)
    }
}

impl From<ReadError> for BrokerError {
    fn from(error: ReadError) -> Self {
        Self::Read(Box::new(error))
    }
}

impl From<serde_json::Error> for BrokerError {
    fn from(error: serde_json::Error) -> Self {
        Self::Encode(error)
    }
}

pub async fn connect(config: &Config) -> Result<IggyClient, BrokerError> {
    let client = IggyClient::from_connection_string(&config.url)?;
    client.connect().await?;
    Ok(client)
}

pub struct IggyPublisher {
    producer: IggyProducer,
}

impl IggyPublisher {
    pub async fn open(client: &IggyClient, config: &Config) -> Result<Self, BrokerError> {
        let producer = client
            .producer(&config.stream, &config.topic)?
            .create_stream_if_not_exists()
            .create_topic_if_not_exists(
                PARTITIONS,
                IggyExpiry::NeverExpire,
                MaxTopicSize::ServerDefault,
            )
            .direct(
                DirectConfig::builder()
                    .linger_time(Duration::ZERO.into())
                    .build(),
            )
            .build();
        producer.init().await?;
        Ok(Self { producer })
    }
}

impl OrderPublisher for IggyPublisher {
    async fn publish(&self, order: &Order) -> Result<Placement, BrokerError> {
        let message = IggyMessage::from(serde_json::to_vec(order)?);
        let key = Partitioning::messages_key_str(&order.customer)?;
        let response = self
            .producer
            .send_with_partitioning(vec![message], Some(Arc::new(key)))
            .await?;
        response
            .confirmations
            .first()
            .map(|confirmation| Placement {
                partition: confirmation.partition_id,
                offset: confirmation.base_offset,
            })
            .ok_or(BrokerError::Unconfirmed)
    }
}

pub struct IggySource {
    consumer: IggyConsumer,
    idle: Duration,
    delivered: Option<Checkpoint>,
}

impl IggySource {
    pub async fn join(client: &IggyClient, config: &Config) -> Result<Self, BrokerError> {
        let mut consumer = client
            .consumer_group(&config.group, &config.stream, &config.topic)?
            .build();
        consumer.init().await?;
        Ok(Self {
            consumer,
            idle: config.idle,
            delivered: None,
        })
    }

    pub async fn leave(mut self) -> Result<(), BrokerError> {
        Ok(self.consumer.shutdown().await?)
    }
}

impl OrderSource for IggySource {
    async fn next(&mut self) -> Result<Option<Delivery>, BrokerError> {
        let Ok(Some(received)) = tokio::time::timeout(self.idle, self.consumer.next()).await else {
            return Ok(None);
        };
        let received = received?;
        self.delivered = Some(received.checkpoint());
        Ok(Some(Delivery {
            placement: Placement {
                partition: received.partition_id,
                offset: received.message.header.offset,
            },
            payload: received.message.payload.to_vec(),
        }))
    }

    async fn commit(&mut self) -> Result<(), BrokerError> {
        if let Some(checkpoint) = self.delivered.take() {
            self.consumer.commit(checkpoint).await?;
        }
        Ok(())
    }
}
