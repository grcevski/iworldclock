//! BLE transport for iDotMatrix displays, built on btleplug.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use btleplug::api::{
    Central, Characteristic, Manager as _, Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Adapter, Manager, Peripheral};
use futures::StreamExt;
use tokio::time::{sleep, timeout};
use uuid::Uuid;

use super::protocol::{UploadStatus, parse_upload_notification};

pub const DEVICE_NAME_PREFIX: &str = "IDM-";
pub const WRITE_CHARACTERISTIC: Uuid = Uuid::from_u128(0x0000fa02_0000_1000_8000_00805f9b34fb);
pub const NOTIFY_CHARACTERISTIC: Uuid = Uuid::from_u128(0x0000fa03_0000_1000_8000_00805f9b34fb);

const UPLOAD_ACK_TIMEOUT: Duration = Duration::from_secs(5);
const UPLOAD_WRITE_INTERVAL: Duration = Duration::from_millis(20);

pub struct Transport {
    peripheral: Peripheral,
    write_char: Characteristic,
    notify_char: Characteristic,
    packet_size: usize,
}

impl Transport {
    pub async fn connect(address: Option<&str>) -> Result<Self> {
        let manager = Manager::new().await.context("opening Bluetooth manager")?;
        let adapter = manager
            .adapters()
            .await
            .context("listing Bluetooth adapters")?
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("no Bluetooth adapter found"))?;

        let peripheral = match address {
            Some(address) => find_by_address(&adapter, address).await?,
            None => discover(&adapter).await?,
        };

        peripheral.connect().await.context("connecting to display")?;
        peripheral
            .discover_services()
            .await
            .context("discovering GATT services")?;

        let characteristics = peripheral.characteristics();
        let write_char = characteristics
            .iter()
            .find(|c| c.uuid == WRITE_CHARACTERISTIC)
            .cloned()
            .ok_or_else(|| anyhow!("write characteristic {WRITE_CHARACTERISTIC} not found"))?;
        let notify_char = characteristics
            .iter()
            .find(|c| c.uuid == NOTIFY_CHARACTERISTIC)
            .cloned()
            .ok_or_else(|| anyhow!("notify characteristic {NOTIFY_CHARACTERISTIC} not found"))?;

        peripheral
            .subscribe(&notify_char)
            .await
            .context("subscribing to notifications")?;

        let mtu = peripheral.mtu() as usize;
        let packet_size = if mtu > 23 { (mtu - 3).min(512) } else { 512 };

        Ok(Self {
            peripheral,
            write_char,
            notify_char,
            packet_size,
        })
    }

    pub async fn disconnect(&self) -> Result<()> {
        let _ = self.peripheral.unsubscribe(&self.notify_char).await;
        self.peripheral
            .disconnect()
            .await
            .context("disconnecting from display")
    }

    pub async fn send_command(&self, data: &[u8]) -> Result<()> {
        self.peripheral
            .write(&self.write_char, data, WriteType::WithResponse)
            .await
            .context("writing command")
    }

    pub async fn set_brightness(&self, percent: u8) -> Result<()> {
        self.send_command(&super::protocol::brightness_command(percent))
            .await
    }

    /// Uploads a static image (PNG bytes or raw RGB) chunk by chunk, waiting for each acknowledgement.
    pub async fn upload_static_image(&self, image_data: &[u8]) -> Result<()> {
        let chunks = super::protocol::static_image_chunks(image_data);
        let mut notifications = self
            .peripheral
            .notifications()
            .await
            .context("opening notification stream")?;

        for (index, chunk) in chunks.iter().enumerate() {
            let deadline = tokio::time::Instant::now() + UPLOAD_ACK_TIMEOUT;
            for (part_index, part) in chunk.chunks(self.packet_size).enumerate() {
                if part_index > 0 {
                    sleep(UPLOAD_WRITE_INTERVAL).await;
                }
                self.peripheral
                    .write(&self.write_char, part, WriteType::WithResponse)
                    .await
                    .with_context(|| format!("writing chunk {} part {}", index + 1, part_index + 1))?;
            }

            let status = wait_for_ack(&mut notifications, deadline).await?;
            match status {
                UploadStatus::Next => {}
                UploadStatus::Finished => return Ok(()),
                UploadStatus::Error => bail!("device rejected the upload (chunk {})", index + 1),
            }
        }
        Ok(())
    }
}

async fn wait_for_ack(
    notifications: &mut (impl futures::Stream<Item = btleplug::api::ValueNotification> + Unpin),
    deadline: tokio::time::Instant,
) -> Result<UploadStatus> {
    let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
    let result = timeout(remaining, async {
        while let Some(notification) = notifications.next().await {
            if let Some(status) = parse_upload_notification(&notification.value) {
                return status;
            }
        }
        UploadStatus::Error
    })
    .await;

    result.map_err(|_| anyhow!("device did not acknowledge the upload within 5 seconds"))
}

async fn discover(adapter: &Adapter) -> Result<Peripheral> {
    adapter
        .start_scan(ScanFilter::default())
        .await
        .context("starting BLE scan")?;
    sleep(Duration::from_secs(3)).await;

    let peripherals = adapter.peripherals().await.context("listing BLE devices")?;
    let mut found = None;
    for peripheral in peripherals {
        if let Some(properties) = peripheral.properties().await? {
            let name = properties
                .local_name
                .or(properties.advertisement_name)
                .unwrap_or_default();
            if name.starts_with(DEVICE_NAME_PREFIX) {
                found = Some(peripheral);
                break;
            }
        }
    }
    let _ = adapter.stop_scan().await;
    found.ok_or_else(|| anyhow!("no {DEVICE_NAME_PREFIX}* device found"))
}

async fn find_by_address(adapter: &Adapter, address: &str) -> Result<Peripheral> {
    let target = address.to_uppercase();
    adapter
        .start_scan(ScanFilter::default())
        .await
        .context("starting BLE scan")?;
    sleep(Duration::from_secs(3)).await;

    let peripherals = adapter.peripherals().await.context("listing BLE devices")?;
    let found = peripherals.into_iter().find(|p| p.address().to_string().eq_ignore_ascii_case(&target));
    let _ = adapter.stop_scan().await;
    found.ok_or_else(|| anyhow!("device {address} not found"))
}
