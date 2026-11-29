use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::SinkExt;
use cosmic::iced::Subscription;
use std::time::Duration;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, Networks, RefreshKind, System};

#[derive(Debug, Clone, Default)]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
}

pub fn subscription() -> Subscription<SystemStats> {
    Subscription::run(|| {
        cosmic::iced::stream::channel(
            8,
            move |mut output: mpsc::Sender<SystemStats>| async move {
                let mut sys = System::new_with_specifics(
                    RefreshKind::nothing()
                        .with_cpu(CpuRefreshKind::everything())
                        .with_memory(MemoryRefreshKind::everything()),
                );
                let mut networks = Networks::new_with_refreshed_list();
                tokio::time::sleep(Duration::from_millis(250)).await;

                loop {
                    sys.refresh_cpu_usage();
                    sys.refresh_memory();
                    networks.refresh(true);

                    let cpu_percent = sys.global_cpu_usage();
                    let total_mem = sys.total_memory().max(1);
                    let used_mem = sys.used_memory();
                    let ram_percent = (used_mem as f32 / total_mem as f32) * 100.0;

                    let mut rx_total: u64 = 0;
                    let mut tx_total: u64 = 0;
                    for (name, data) in &networks {
                        if name != "lo" {
                            rx_total = rx_total.saturating_add(data.received());
                            tx_total = tx_total.saturating_add(data.transmitted());
                        }
                    }

                    let stats = SystemStats {
                        cpu_percent,
                        ram_percent,
                        rx_bytes_per_sec: rx_total,
                        tx_bytes_per_sec: tx_total,
                    };

                    if output.send(stats).await.is_err() {
                        break;
                    }

                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            },
        )
    })
}

pub fn format_rate(bytes_per_sec: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let rate = bytes_per_sec as f64;
    if rate >= MB {
        format!("{:.1} MB/s", rate / MB)
    } else if rate >= KB {
        format!("{:.0} KB/s", rate / KB)
    } else {
        format!("{} B/s", bytes_per_sec)
    }
}
