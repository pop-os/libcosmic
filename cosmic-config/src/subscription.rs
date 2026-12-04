use iced_futures::futures::SinkExt;
use iced_futures::futures::channel::mpsc;
use iced_futures::stream;
use notify::RecommendedWatcher;
use std::borrow::Cow;
use std::hash::Hash;

use crate::{Config, CosmicConfigEntry};

pub enum ConfigState<T> {
    Init(Cow<'static, str>, u64, bool),
    Waiting(T, RecommendedWatcher, mpsc::Receiver<Vec<String>>, Config),
    Failed,
}

pub enum ConfigUpdate<T> {
    Update(crate::Update<T>),
    Failed,
}

#[cold]
pub fn config_subscription<
    I: 'static + Hash,
    T: 'static + Send + Sync + PartialEq + Clone + CosmicConfigEntry,
>(
    id: I,
    config_id: Cow<'static, str>,
    config_version: u64,
) -> iced_futures::Subscription<crate::Update<T>> {
    iced_futures::Subscription::run_with(
        (id, config_id, config_version, false),
        // FIXME there are type issues related to the 'static lifetime of the Cow if this is extracted to a named function...
        |(_, config_id, config_version, is_state)| {
            let config_id = config_id.clone();
            let config_version = *config_version;
            let is_state = *is_state;

            stream::channel(100, move |mut output| async move {
                let config_id = config_id.clone();
                let mut state = ConfigState::Init(config_id.clone(), config_version, is_state);

                loop {
                    state = match start_listening::<T>(state, &mut output).await {
                        ConfigState::Failed => {
                            ConfigState::Init(config_id.clone(), config_version, is_state)
                        }
                        state => state,
                    };
                }
            })
        },
    )
}

#[cold]
pub fn config_state_subscription<
    I: 'static + Hash,
    T: 'static + Send + Sync + PartialEq + Clone + CosmicConfigEntry,
>(
    id: I,
    config_id: Cow<'static, str>,
    config_version: u64,
) -> iced_futures::Subscription<crate::Update<T>> {
    iced_futures::Subscription::run_with(
        (id, config_id, config_version, true),
        |(_, config_id, config_version, is_state)| {
            let config_id = config_id.clone();
            let config_version = *config_version;
            let is_state = *is_state;

            stream::channel(100, move |mut output| async move {
                let config_id = config_id.clone();
                let mut state = ConfigState::Init(config_id.clone(), config_version, is_state);

                loop {
                    state = match start_listening::<T>(state, &mut output).await {
                        ConfigState::Failed => {
                            ConfigState::Init(config_id.clone(), config_version, is_state)
                        }
                        state => state,
                    };
                }
            })
        },
    )
}

async fn start_listening<T: 'static + Send + Sync + PartialEq + Clone + CosmicConfigEntry>(
    state: ConfigState<T>,
    output: &mut mpsc::Sender<crate::Update<T>>,
) -> ConfigState<T> {
    use iced_futures::futures::StreamExt;
    use iced_futures::futures::future::pending;

    match state {
        ConfigState::Init(config_id, version, is_state) => {
            let mut attempts = 0;
            let config = loop {
                let config = if is_state {
                    Config::new_state(&config_id, version)
                } else {
                    Config::new(&config_id, version)
                };
                match config {
                    Ok(config) => break config,
                    Err(err) => {
                        tracing::error!("Failed to open config {config_id}: {err}");
                        wait_before_retry(&mut attempts).await;
                    }
                }
            };

            let (errors, mut conf_data) = read_entry::<T>(&config);
            _ = output
                .send(crate::Update {
                    errors,
                    keys: Vec::new(),
                    config: conf_data.clone(),
                })
                .await;

            let (tx, rx) = mpsc::channel(100);
            let watcher = loop {
                let tx = tx.clone();
                match config.watch(move |_helper, keys| {
                    let mut tx = tx.clone();
                    let _ = tx.try_send(keys.to_vec());
                }) {
                    Ok(watcher) => break watcher,
                    Err(err) => {
                        tracing::error!("Failed to watch config {config_id}: {err}");
                        wait_before_retry(&mut attempts).await;
                    }
                }
            };

            let (errors, current) = read_entry::<T>(&config);
            if current != conf_data {
                conf_data = current;
                _ = output
                    .send(crate::Update {
                        errors,
                        keys: Vec::new(),
                        config: conf_data.clone(),
                    })
                    .await;
            }

            ConfigState::Waiting(conf_data, watcher, rx, config)
        }
        ConfigState::Waiting(mut conf_data, watcher, mut rx, config) => match rx.next().await {
            Some(keys) if keys.iter().any(String::is_empty) => ConfigState::Failed,
            Some(keys) => {
                let (errors, changed) = conf_data.update_keys(&config, &keys);

                if !changed.is_empty() {
                    _ = output
                        .send(crate::Update {
                            errors,
                            keys: changed,
                            config: conf_data.clone(),
                        })
                        .await;
                }
                ConfigState::Waiting(conf_data, watcher, rx, config)
            }
            None => ConfigState::Failed,
        },
        ConfigState::Failed => pending().await,
    }
}

fn read_entry<T: CosmicConfigEntry>(config: &Config) -> (Vec<crate::Error>, T) {
    match T::get_entry(config) {
        Ok(t) => (Vec::new(), t),
        Err((errors, t)) => (errors, t),
    }
}

pub(crate) async fn wait_before_retry(attempts: &mut u32) {
    let delay = std::time::Duration::from_secs(2_u64.pow((*attempts).min(5)));
    #[cfg(feature = "tokio")]
    ::tokio::time::sleep(delay).await;
    #[cfg(feature = "smol")]
    smol::Timer::after(delay).await;
    #[cfg(not(any(feature = "tokio", feature = "smol")))]
    {
        let _ = delay;
        iced_futures::futures::future::pending::<()>().await;
    }
    *attempts += 1;
}
