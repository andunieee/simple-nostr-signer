pub static POOL: std::sync::LazyLock<ritual::Pool> =
    std::sync::LazyLock::new(|| ritual::Pool::new());

pub async fn get_metadata(pk: ritual::PubKey) -> ritual::Metadata {
    println!("getting");

    let mut events = POOL
        .query(
            vec![
                "relay.damus.io".to_string(),
                "purplepag.es".to_string(),
                "relay.primal.net".to_string(),
                "indexer.coracle.social".to_string(),
            ],
            ritual::Filter {
                kinds: Some(vec![10002.into()]),
                authors: Some(vec![pk]),
                limit: Some(1),
                ..Default::default()
            },
            ritual::SubscriptionOptions::default(),
        )
        .await;

    println!("got {:?}", events);

    if events.len() == 0 {
        return ritual::Metadata {
            pubkey: Some(pk),
            ..Default::default()
        };
    }

    events.sort_by_key(|event| event.created_at);
    let ritual::Event { tags, .. } = events.pop().unwrap();
    let relays = tags
        .into_iter()
        .filter(|t| t.len() >= 2 && &t[0] == "r" && (t.len() == 2 || &t[2] == "write"))
        .filter_map(|t| ritual::normalize_url(&t[1]).ok().map(|url| url.to_string()))
        .collect();

    let mut metadata_events = POOL
        .query(
            relays,
            ritual::Filter {
                kinds: Some(vec![0.into()]),
                authors: Some(vec![pk]),
                limit: Some(1),
                ..Default::default()
            },
            ritual::SubscriptionOptions::default(),
        )
        .await;

    println!("got {:?}", metadata_events);

    if metadata_events.len() == 0 {
        return ritual::Metadata {
            pubkey: Some(pk),
            ..Default::default()
        };
    }

    metadata_events.sort_by_key(|event| event.created_at);
    ritual::Metadata::from_event(&metadata_events.pop().unwrap()).unwrap_or_else(|_| {
        ritual::Metadata {
            pubkey: Some(pk),
            ..Default::default()
        }
    })
}
