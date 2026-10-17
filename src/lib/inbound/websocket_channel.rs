use std::{
    collections::HashMap,
    pin::Pin,
    sync::{Arc, RwLock},
};

use futures_util::Stream;
use serde::Serialize;
use tokio::sync::broadcast;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use crate::domain::channels::{
    models::channel::{Channel, ChannelMessage},
    ports::MemoryBrokerCatching,
};

#[derive(Clone, Default, Debug)]
pub struct InMemoryChannelBroker {
    pub channels: Arc<RwLock<HashMap<String, (bool, broadcast::Sender<String>)>>>,
}

impl InMemoryChannelBroker {
    pub fn new() -> Self {
        Self {
            channels: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn get_or_create(
        &self,
        channel: &str,
        required_auth: bool,
    ) -> (bool, broadcast::Sender<String>) {
        // tracing::debug!("In Get {:?}", self.channels.read().unwrap());
        if let Some(tx) = self.channels.read().unwrap().get(channel) {
            return tx.clone();
        }

        let mut channels = self.channels.write().unwrap();
        channels
            .entry(channel.to_owned())
            .or_insert_with(|| {
                // tracing::debug!("In create Section");
                let (tx, _) = broadcast::channel(100);
                (required_auth, tx)
            })
            .clone()
    }
    pub fn get_channel_info(&self, channel: &str) -> Option<(bool, broadcast::Sender<String>)> {
        tracing::debug!("In Get {:?}", self.channels.read().unwrap());
        self.channels.read().unwrap().get(channel).cloned()
    }

    pub fn publish<T: Serialize>(&self, message: &ChannelMessage<T>) -> Result<(), String> {
        let tx = self.get_or_create(&message.channel, false);
        let data = serde_json::to_string(&message.content).map_err(|e| e.to_string())?;
        tx.1.send(data).map(|_| ()).map_err(|e| e.to_string())
    }

    pub fn subscribe(&self, channel: &str) -> Pin<Box<dyn Stream<Item = String> + Send + 'static>> {
        Box::pin(
            BroadcastStream::new(self.get_or_create(channel, false).1.subscribe())
                .filter_map(|r| r.ok()),
        )
    }
}

impl MemoryBrokerCatching for InMemoryChannelBroker {
    fn init_broker_channels(&self, channels: &Vec<Channel>) {
        let broker = self.clone();
        let channels: Vec<(bool, String)> = channels
            .iter()
            .map(|channel| (channel.required_auth(), channel.title().to_string()))
            .collect();

        tokio::spawn(async move {
            for channel in channels {
                broker.get_or_create(&channel.1, channel.0);
            }
        });
    }
    async fn update_broker_channel(&self, channel: &Channel) {
        self.channels
            .write()
            .unwrap()
            .remove(&channel.title().to_string());
        self.get_or_create(&channel.title().to_string(), channel.required_auth());
    }
}
