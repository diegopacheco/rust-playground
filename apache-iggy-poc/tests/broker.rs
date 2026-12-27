use apache_iggy_poc::broker::{self, BrokerError, IggyPublisher, IggySource};
use apache_iggy_poc::config::Config;
use apache_iggy_poc::order::{self, Order};
use apache_iggy_poc::service::{self, OrderSource};
use iggy::prelude::{Client, Identifier, IggyClient, StreamClient};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

fn config(test: &str) -> Config {
    Config {
        stream: format!("{test}-{}", std::process::id()),
        idle: Duration::from_secs(2),
        ..Config::from_env().unwrap()
    }
}

async fn send_twelve_orders(config: &Config) -> IggyClient {
    let client = broker::connect(config).await.unwrap();
    let publisher = IggyPublisher::open(&client, config).await.unwrap();
    service::produce(&publisher, order::generate(12))
        .await
        .unwrap();
    client
}

async fn remove_stream(client: &IggyClient, config: &Config) {
    let stream = Identifier::named(&config.stream).unwrap();
    client.delete_stream(&stream).await.unwrap();
    client.shutdown().await.unwrap();
}

#[tokio::test]
async fn orders_of_one_customer_stay_in_one_partition_in_the_order_they_were_sent() {
    let config = config("ordering");
    let client = send_twelve_orders(&config).await;
    let mut source = IggySource::join(&client, &config).await.unwrap();

    let mut partitions: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    let mut ids: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    while let Some(delivery) = source.next().await.unwrap() {
        let order: Order = serde_json::from_slice(&delivery.payload).unwrap();
        partitions
            .entry(order.customer.clone())
            .or_default()
            .insert(delivery.placement.partition);
        ids.entry(order.customer).or_default().push(order.id);
    }
    source.leave().await.unwrap();
    remove_stream(&client, &config).await;

    assert!(partitions.values().all(|used| used.len() == 1));
    assert_eq!(
        ids,
        BTreeMap::from([
            ("ana".to_owned(), vec![1, 5, 9]),
            ("bob".to_owned(), vec![2, 6, 10]),
            ("carl".to_owned(), vec![3, 7, 11]),
            ("dora".to_owned(), vec![4, 8, 12]),
        ])
    );
}

#[tokio::test]
async fn two_workers_split_the_orders_so_no_customer_is_billed_twice() {
    let config = config("sharing");
    let client = send_twelve_orders(&config).await;
    let other_client = broker::connect(&config).await.unwrap();
    let mut first = IggySource::join(&client, &config).await.unwrap();
    let mut second = IggySource::join(&other_client, &config).await.unwrap();

    let (left, right) = tokio::join!(service::consume(&mut first), service::consume(&mut second));

    let (left, right) = (left.unwrap(), right.unwrap());
    first.leave().await.unwrap();
    second.leave().await.unwrap();
    other_client.shutdown().await.unwrap();
    remove_stream(&client, &config).await;

    let mut billed = left.cents_by_customer;
    for (customer, cents) in right.cents_by_customer {
        *billed.entry(customer).or_default() += cents;
    }
    assert!(left.orders > 0 && right.orders > 0);
    assert_eq!(left.orders + right.orders, 12);
    assert_eq!(
        billed,
        BTreeMap::from([
            ("ana".to_owned(), 1500),
            ("bob".to_owned(), 1800),
            ("carl".to_owned(), 2100),
            ("dora".to_owned(), 2400),
        ])
    );
}

#[tokio::test]
async fn only_committed_orders_are_skipped_after_a_restart() -> Result<(), BrokerError> {
    let config = config("resuming");
    let client = send_twelve_orders(&config).await;

    let mut crashed = IggySource::join(&client, &config).await?;
    assert!(crashed.next().await?.is_some());
    crashed.leave().await?;

    let mut restarted = IggySource::join(&client, &config).await?;
    let replayed = service::consume(&mut restarted).await?;
    restarted.leave().await?;

    let mut later = IggySource::join(&client, &config).await?;
    let leftover = service::consume(&mut later).await?;
    later.leave().await?;
    remove_stream(&client, &config).await;

    assert_eq!((replayed.orders, leftover.orders), (12, 0));
    Ok(())
}
