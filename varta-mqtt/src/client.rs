use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use rumqttc::{AsyncClient, EventLoop, MqttOptions, QoS};
use serde::de::DeserializeOwned;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

use crate::config::MqttConfig;

pub struct MqttMessage {
    pub topic: Cow<'static, str>,
    pub body: String,
}

struct Subscription {
    topic: Cow<'static, str>,
    tx: mpsc::Sender<MqttMessage>,
}

pub struct MqttClient {
    client: AsyncClient,
    subscribers: Arc<std::sync::Mutex<Vec<Subscription>>>,
    event_loop_handle: tokio::task::JoinHandle<()>,
}

/// Connect to the MQTT broker and spawn the event loop in the background.
/// The returned client is immediately usable for publish and subscribe.
pub fn connect(config: &MqttConfig) -> MqttClient {
    let mut opts = MqttOptions::new(&config.client_id, &config.host, config.port);
    opts.set_keep_alive(Duration::from_secs(config.keep_alive_secs));
    opts.set_max_packet_size(2 * 1024 * 1024, 65536);
    let (client, event_loop) = AsyncClient::new(opts, 10);

    let subscribers: Arc<std::sync::Mutex<Vec<Subscription>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let handle = spawn_event_loop(event_loop, client.clone(), subscribers.clone());

    MqttClient {
        client,
        subscribers,
        event_loop_handle: handle,
    }
}

fn spawn_event_loop(
    mut event_loop: EventLoop,
    client: AsyncClient,
    subscribers: Arc<std::sync::Mutex<Vec<Subscription>>>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            match event_loop.poll().await {
                Ok(rumqttc::Event::Incoming(rumqttc::Packet::ConnAck(_))) => {
                    info!("Connected to broker");
                    let topics: Vec<Cow<'static, str>> = subscribers
                        .lock()
                        .unwrap()
                        .iter()
                        .map(|s| s.topic.clone())
                        .collect();
                    for topic in topics {
                        if let Err(e) = client.subscribe(topic.as_ref(), QoS::AtMostOnce).await {
                            error!("Failed to resubscribe to {topic}: {e}");
                        }
                    }
                }
                Ok(rumqttc::Event::Incoming(rumqttc::Packet::Publish(p))) => {
                    let payload = match std::str::from_utf8(&p.payload) {
                        Ok(s) => s.to_string(),
                        Err(_) => {
                            warn!("[{}] -> <invalid UTF-8>", p.topic);
                            continue;
                        }
                    };

                    // Collect matching senders, prune closed channels
                    let senders: Vec<(Cow<'static, str>, mpsc::Sender<MqttMessage>)> = {
                        let mut subs = subscribers.lock().unwrap();
                        subs.retain(|s| !s.tx.is_closed());
                        subs.iter()
                            .filter(|s| s.topic.as_ref() == p.topic.as_str())
                            .map(|s| (s.topic.clone(), s.tx.clone()))
                            .collect()
                    };

                    for (topic, tx) in senders {
                        let msg = MqttMessage {
                            topic,
                            body: payload.clone(),
                        };
                        if tx.send(msg).await.is_err() {
                            // Receiver dropped — will be pruned on next message
                        }
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    error!("Connection error: {e}");
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            }
        }
    })
}

impl MqttClient {
    pub async fn publish(&self, topic: Cow<'static, str>, payload: &str) {
        if let Err(e) = self
            .client
            .publish(topic.clone(), QoS::AtLeastOnce, false, payload.as_bytes())
            .await
        {
            warn!("MQTT publish error on {topic}: {e}");
        }
    }

    /// Register a channel receiver for the given topic and send SUBSCRIBE to the broker.
    pub async fn subscribe(
        &self,
        topic: Cow<'static, str>,
        tx: mpsc::Sender<MqttMessage>,
    ) {
        {
            let mut subs = self.subscribers.lock().unwrap();
            subs.push(Subscription {
                topic: topic.clone(),
                tx,
            });
        }
        if let Err(e) = self.client.subscribe(topic.as_ref(), QoS::AtMostOnce).await {
            error!("Failed to subscribe to {topic}: {e}");
        }
    }

    /// Remove all subscriptions for `topic` and send UNSUBSCRIBE to the broker.
    pub async fn unsubscribe(&self, topic: Cow<'static, str>) {
        {
            let mut subs = self.subscribers.lock().unwrap();
            subs.retain(|s| s.topic != topic);
        }
        if let Err(e) = self.client.unsubscribe(topic.as_ref()).await {
            warn!("Failed to unsubscribe from {topic}: {e}");
        }
    }

    /// Graceful shutdown — unsubscribes all topics, drops all channels, aborts event loop.
    pub async fn shutdown(self) {
        let topics: Vec<Cow<'static, str>> = {
            let mut subs = self.subscribers.lock().unwrap();
            let unique: std::collections::HashSet<String> =
                subs.iter().map(|s| s.topic.to_string()).collect();
            subs.clear();
            unique.into_iter().map(Cow::Owned).collect()
        };
        for topic in topics {
            if let Err(e) = self.client.unsubscribe(topic.as_ref()).await {
                warn!("Failed to unsubscribe from {topic}: {e}");
            }
        }
        self.event_loop_handle.abort();
    }

    /// Subscribe to `topic`, deserialize each message as `T`, and call `handler`.
    /// Returns the spawned task handle; dropping it cancels processing.
    pub async fn sub<T, F>(
        &self,
        topic: Cow<'static, str>,
        handler: F,
    ) -> tokio::task::JoinHandle<()>
    where
        T: DeserializeOwned + Send + 'static,
        F: Fn(T) + Send + 'static,
    {
        let (tx, mut rx) = mpsc::channel(16);
        self.subscribe(topic, tx).await;
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                match serde_json::from_str::<T>(&msg.body) {
                    Ok(value) => handler(value),
                    Err(e) => warn!("Deserialization failed on {}: {e}", msg.topic),
                }
            }
        })
    }
}

impl Drop for MqttClient {
    fn drop(&mut self) {
        // Best-effort cleanup: drop all sender channels so listener tasks exit,
        // then abort the event loop.
        self.subscribers.lock().unwrap().clear();
        self.event_loop_handle.abort();
    }
}
