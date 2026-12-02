use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockTab {
    Timer,
    Stopwatch,
    Alarm,
}

#[derive(Debug, Clone)]
pub struct CountdownTimer {
    pub initial_secs: u64,
    pub remaining_secs: u64,
    pub running: bool,
    pub started: bool,
}

impl CountdownTimer {
    pub fn new(initial_secs: u64) -> Self {
        Self {
            initial_secs,
            remaining_secs: initial_secs,
            running: false,
            started: false,
        }
    }

    pub fn toggle(&mut self) {
        if self.remaining_secs == 0 {
            self.remaining_secs = self.initial_secs;
        }
        self.running = !self.running;
        if self.running {
            self.started = true;
        }
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.started = false;
        self.remaining_secs = self.initial_secs;
    }

    pub fn set_preset(&mut self, secs: u64) {
        self.initial_secs = secs;
        self.remaining_secs = secs;
        self.running = false;
        self.started = false;
    }

    pub fn adjust_seconds(&mut self, delta: i64) {
        let next = (self.remaining_secs as i64 + delta).clamp(60, 7200) as u64;
        self.remaining_secs = next;
        if !self.started {
            self.initial_secs = next;
        }
    }

    pub fn tick(&mut self) {
        if !self.running {
            return;
        }
        if self.remaining_secs > 1 {
            self.remaining_secs -= 1;
        } else {
            self.remaining_secs = 0;
            self.running = false;
        }
    }

    pub fn is_active_indicator(&self) -> bool {
        self.running || (self.started && self.remaining_secs > 0)
    }

    pub fn formatted_remaining(&self) -> String {
        let mins = self.remaining_secs / 60;
        let secs = self.remaining_secs % 60;
        format!("{:02}:{:02}", mins, secs)
    }

    pub fn is_finished(&self) -> bool {
        self.started && self.remaining_secs == 0
    }

    /// Fraction of the countdown elapsed, for a progress bar.
    pub fn progress(&self) -> f32 {
        if self.initial_secs == 0 {
            return 0.0;
        }
        let elapsed = self.initial_secs.saturating_sub(self.remaining_secs);
        (elapsed as f32 / self.initial_secs as f32).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stopwatch {
    pub elapsed_tenths: u64,
    pub running: bool,
    pub laps: Vec<u64>,
}

impl Stopwatch {
    pub fn toggle(&mut self) {
        self.running = !self.running;
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.elapsed_tenths = 0;
        self.laps.clear();
    }

    pub fn lap(&mut self) {
        if self.elapsed_tenths == 0 {
            return;
        }
        self.laps.insert(0, self.elapsed_tenths);
        if self.laps.len() > 8 {
            self.laps.truncate(8);
        }
    }

    pub fn tick_tenth(&mut self) {
        if self.running {
            self.elapsed_tenths = self.elapsed_tenths.saturating_add(1);
        }
    }

    pub fn is_active_indicator(&self) -> bool {
        self.running || self.elapsed_tenths > 0
    }

    pub fn formatted_full(&self) -> String {
        Self::format_tenths(self.elapsed_tenths)
    }

    pub fn formatted_short(&self) -> String {
        let total_secs = self.elapsed_tenths / 10;
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        format!("{:02}:{:02}", mins, secs)
    }

    pub fn format_tenths(tenths: u64) -> String {
        let total_secs = tenths / 10;
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        let dec = tenths % 10;
        format!("{:02}:{:02}.{}", mins, secs, dec)
    }

    /// (lap number, split tenths, cumulative tenths) newest first.
    pub fn lap_entries(&self) -> Vec<(usize, u64, u64)> {
        let total = self.laps.len();
        self.laps
            .iter()
            .enumerate()
            .map(|(i, &t)| {
                let prev = self.laps.get(i + 1).copied().unwrap_or(0);
                (total - i, t.saturating_sub(prev), t)
            })
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmItem {
    pub id: u64,
    pub hour: u32,
    pub minute: u32,
    pub label: String,
    pub enabled: bool,
}

impl AlarmItem {
    pub fn formatted_time(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

#[derive(Debug, Clone, Default)]
pub struct AlarmStore {
    items: Vec<AlarmItem>,
    next_id: u64,
    ringing: Option<AlarmItem>,
    last_fired_key: Option<(u32, u32)>,
    snooze: Option<(u32, u32)>,
}

impl AlarmStore {
    pub fn load() -> Self {
        let path = alarms_storage_path();
        let items = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Vec<AlarmItem>>(&raw).ok())
            .unwrap_or_default();
        let next_id = items.iter().map(|a| a.id).max().unwrap_or(0) + 1;
        Self {
            items,
            next_id,
            ringing: None,
            last_fired_key: None,
            snooze: None,
        }
    }

    pub fn items(&self) -> &[AlarmItem] {
        &self.items
    }

    pub fn ringing(&self) -> Option<&AlarmItem> {
        self.ringing.as_ref()
    }

    pub fn add(&mut self, hour: u32, minute: u32, label: String) {
        let item = AlarmItem {
            id: self.next_id,
            hour: hour % 24,
            minute: minute % 60,
            label,
            enabled: true,
        };
        self.next_id += 1;
        self.items.push(item);
        self.items.sort_by_key(|a| (a.hour, a.minute, a.id));
        self.save();
    }

    pub fn toggle(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|a| a.id == id) {
            item.enabled = !item.enabled;
            self.save();
        }
    }

    pub fn delete(&mut self, id: u64) {
        self.items.retain(|a| a.id != id);
        if self.ringing.as_ref().map(|a| a.id) == Some(id) {
            self.ringing = None;
        }
        self.save();
    }

    pub fn dismiss(&mut self) {
        self.ringing = None;
        self.snooze = None;
    }

    /// Re-ring the current alarm `mins` minutes from now.
    pub fn snooze(&mut self, hour: u32, minute: u32, mins: u32) {
        let total = (hour * 60 + minute + mins) % (24 * 60);
        self.snooze = Some((total / 60, total % 60));
        self.ringing = None;
    }

    pub fn check_trigger(&mut self, hour: u32, minute: u32) -> Option<AlarmItem> {
        let key = (hour, minute);
        if self.last_fired_key == Some(key) {
            return None;
        }
        if self.snooze == Some(key) {
            self.snooze = None;
            self.last_fired_key = Some(key);
            let item = AlarmItem {
                id: u64::MAX,
                hour,
                minute,
                label: "Snoozed alarm".to_string(),
                enabled: true,
            };
            self.ringing = Some(item.clone());
            return Some(item);
        }
        if let Some(alarm) = self
            .items
            .iter()
            .find(|a| a.enabled && a.hour == hour && a.minute == minute)
            .cloned()
        {
            self.last_fired_key = Some(key);
            self.ringing = Some(alarm.clone());
            return Some(alarm);
        }
        self.last_fired_key = None;
        None
    }

    fn save(&self) {
        let path = alarms_storage_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(serialized) = serde_json::to_string_pretty(&self.items) {
            let _ = fs::write(path, serialized);
        }
    }
}

fn alarms_storage_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cosmic-applet-island")
        .join("alarms.json")
}
