use std::borrow::Cow;

use super::{ZigbeeDevices, topics};
use crate::MqttClient;

// Subscribe to the bridge/devices snapshot topic
pub async fn subscribe_bridge_devices<F>(
    client: &MqttClient,
    prefix: &str,
    handler: F,
) -> tokio::task::JoinHandle<()>
where
    F: Fn(ZigbeeDevices) + Send + 'static,
{
    let topic = Cow::Owned(topics::bridge_devices_topic(prefix));
    client.sub::<ZigbeeDevices, _>(topic, handler).await
}
