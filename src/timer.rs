use chrono::{NaiveDate, Timelike};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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
    remaining: Duration,
    last_update: Option<Instant>,
}

impl CountdownTimer {
    pub fn new(initial_secs: u64) -> Self {
        Self {
            initial_secs,
            remaining_secs: initial_secs,
            running: false,
            started: false,
            remaining: Duration::from_secs(initial_secs),
            last_update: None,
        }
    }

    pub fn toggle(&mut self) {
        let now = Instant::now();
        let was_running = self.running;
        self.update_at(now);
        if was_running {
            self.running = false;
            self.last_update = None;
        } else {
            if self.remaining.is_zero() {
                self.remaining = Duration::from_secs(self.initial_secs);
                self.remaining_secs = self.initial_secs;
            }
            self.running = true;
            self.started = true;
            self.last_update = Some(now);
        }
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.started = false;
        self.remaining = Duration::from_secs(self.initial_secs);
        self.remaining_secs = self.initial_secs;
        self.last_update = None;
    }

    pub fn set_preset(&mut self, secs: u64) {
        self.initial_secs = secs;
        self.reset();
    }

    pub fn adjust_seconds(&mut self, delta: i64) {
        let now = Instant::now();
        self.update_at(now);
        let next = (self.remaining_secs as i64 + delta).clamp(60, 7200) as u64;
        self.remaining = Duration::from_secs(next);
        self.remaining_secs = next;
        if self.running {
            self.last_update = Some(now);
        }
        if !self.started {
            self.initial_secs = next;
        }
    }

    pub fn tick(&mut self) {
        self.update_at(Instant::now());
    }

    fn update_at(&mut self, now: Instant) {
        if let Some(last) = self.last_update {
            self.remaining = self.remaining.saturating_sub(now.saturating_duration_since(last));
            self.remaining_secs = self.remaining.as_secs() + u64::from(self.remaining.subsec_nanos() > 0);
            if self.remaining.is_zero() {
                self.running = false;
                self.last_update = None;
            } else {
                self.last_update = Some(now);
            }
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
}

#[derive(Debug, Clone, Default)]
pub struct Stopwatch {
    pub elapsed_tenths: u64,
    pub running: bool,
    pub laps: Vec<u64>,
    elapsed: Duration,
    last_update: Option<Instant>,
}

impl Stopwatch {
    pub fn toggle(&mut self) {
        let now = Instant::now();
        self.update_at(now);
        self.running = !self.running;
        self.last_update = self.running.then_some(now);
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.elapsed_tenths = 0;
        self.elapsed = Duration::ZERO;
        self.last_update = None;
        self.laps.clear();
    }

    pub fn lap(&mut self) {
        self.update_at(Instant::now());
        if self.elapsed_tenths == 0 {
            return;
        }
        self.laps.insert(0, self.elapsed_tenths);
        if self.laps.len() > 8 {
            self.laps.truncate(8);
        }
    }

    pub fn tick_tenth(&mut self) {
        self.update_at(Instant::now());
    }

    fn update_at(&mut self, now: Instant) {
        if let Some(last) = self.last_update {
            self.elapsed = self.elapsed.saturating_add(now.saturating_duration_since(last));
            self.elapsed_tenths = (self.elapsed.as_millis() / 100).min(u64::MAX as u128) as u64;
            self.last_update = Some(now);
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
    ringing: Vec<AlarmItem>,
    last_fired_key: Option<(NaiveDate, u32, u32)>,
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
            ringing: Vec::new(),
            last_fired_key: None,
        }
    }

    pub fn items(&self) -> &[AlarmItem] {
        &self.items
    }

    pub fn ringing(&self) -> Option<&AlarmItem> {
        self.ringing.first()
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
        self.ringing.retain(|a| a.id != id);
        self.save();
    }

    pub fn dismiss(&mut self) {
        if !self.ringing.is_empty() {
            self.ringing.remove(0);
        }
    }

    pub fn check_trigger(&mut self, date: NaiveDate, time: impl Timelike) -> Vec<AlarmItem> {
        let key = (date, time.hour(), time.minute());
        if self.last_fired_key == Some(key) {
            return Vec::new();
        }
        self.last_fired_key = Some(key);
        let fired: Vec<_> = self.items.iter()
            .filter(|a| a.enabled && a.hour == key.1 && a.minute == key.2)
            .cloned()
            .collect();
        for alarm in &fired {
            if !self.ringing.iter().any(|ringing| ringing.id == alarm.id) {
                self.ringing.push(alarm.clone());
            }
        }
        fired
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    #[test]
    fn countdown_accounts_for_delayed_updates_and_pause() {
        let start = Instant::now();
        let mut timer = CountdownTimer::new(10);
        timer.running = true;
        timer.started = true;
        timer.last_update = Some(start);
        timer.update_at(start + Duration::from_millis(2500));
        assert_eq!(timer.remaining_secs, 8);
        timer.update_at(start + Duration::from_secs(10));
        assert_eq!(timer.remaining_secs, 0);
        assert!(!timer.running);
        assert!(timer.last_update.is_none());

        timer.toggle();
        timer.toggle();
        let paused = timer.remaining;
        timer.update_at(Instant::now() + Duration::from_secs(5));
        assert_eq!(timer.remaining, paused);
    }

    #[test]
    fn stopwatch_accounts_for_delayed_updates_and_pause() {
        let start = Instant::now();
        let mut stopwatch = Stopwatch::default();
        stopwatch.running = true;
        stopwatch.last_update = Some(start);
        stopwatch.update_at(start + Duration::from_millis(1250));
        assert_eq!(stopwatch.elapsed_tenths, 12);
        stopwatch.last_update = None;
        stopwatch.running = false;
        stopwatch.update_at(start + Duration::from_secs(5));
        assert_eq!(stopwatch.elapsed_tenths, 12);
        stopwatch.last_update = Some(start + Duration::from_secs(5));
        stopwatch.running = true;
        stopwatch.update_at(start + Duration::from_millis(5750));
        assert_eq!(stopwatch.elapsed_tenths, 20);
    }

    #[test]
    fn alarms_at_same_time_all_fire_once_per_date_and_can_be_dismissed() {
        let mut store = AlarmStore::default();
        store.items = vec![
            AlarmItem { id: 1, hour: 7, minute: 30, label: "First".into(), enabled: true },
            AlarmItem { id: 2, hour: 7, minute: 30, label: "Second".into(), enabled: true },
            AlarmItem { id: 3, hour: 7, minute: 30, label: "Disabled".into(), enabled: false },
        ];
        let day = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let time = NaiveTime::from_hms_opt(7, 30, 0).unwrap();
        assert_eq!(store.check_trigger(day, time).len(), 2);
        assert!(store.check_trigger(day, time).is_empty());
        assert_eq!(store.ringing().unwrap().id, 1);
        store.dismiss();
        assert_eq!(store.ringing().unwrap().id, 2);
        store.dismiss();
        assert!(store.ringing().is_none());
        assert_eq!(store.check_trigger(day.succ_opt().unwrap(), time).len(), 2);
    }
}
