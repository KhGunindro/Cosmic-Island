use crate::calendar::{self, CalendarState};
use crate::dbus_mpris::{self, MediaCommand, MediaState};
use crate::dbus_network::{self, NetworkState};
use crate::dbus_power::{self, PowerState};
use crate::notes::{NoteStore, QuickNote};
use crate::style;
use crate::sysmon::{self, SystemStats};
use crate::timer::{AlarmItem, AlarmStore, ClockTab, CountdownTimer, Stopwatch};
use chrono::{DateTime, Local, Timelike};
use cosmic::app::{Core, Task};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::SinkExt;
use cosmic::iced::window::Id;
use cosmic::iced::{Alignment, ContentFit, Length, Limits, Subscription};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::surface::surface_task;
use cosmic::widget::{button, column, container, icon, image, row, scrollable, space, text, text_input, Space};
use cosmic::{Application, Element};
use std::time::Duration;

pub const APP_ID: &str = "com.system76.CosmicAppletIsland";

pub struct IslandApplet {
    core: Core,
    popup: Option<Id>,
    now: DateTime<Local>,
    calendar: CalendarState,
    sys_stats: SystemStats,
    media: MediaState,
    power: PowerState,
    network: NetworkState,
    clock_tab: ClockTab,
    timer: CountdownTimer,
    stopwatch: Stopwatch,
    alarms: AlarmStore,
    alarm_draft_hour: u32,
    alarm_draft_minute: u32,
    notes: NoteStore,
    note_draft: String,
    eq_phase: f32,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    ClockTick,
    SysStatsUpdated(SystemStats),
    MediaUpdated(MediaState),
    MediaAction(MediaCommand),
    PowerUpdated(PowerState),
    NetworkUpdated(NetworkState),
    CalendarPrevMonth,
    CalendarNextMonth,
    CalendarSelectDay(u32),
    CalendarResetToday,
    ClockTabSelected(ClockTab),
    TimerToggle,
    TimerReset,
    TimerPreset(u64),
    TimerAdjust(i64),
    TimerTick,
    StopwatchToggle,
    StopwatchLap,
    StopwatchReset,
    StopwatchTick,
    AlarmAdjustHour(i32),
    AlarmAdjustMinute(i32),
    AlarmAdd,
    AlarmToggle(u64),
    AlarmDelete(u64),
    AlarmDismiss,
    EqTick,
    NoteDraftChanged(String),
    NoteAdd,
    NoteToggle(u64),
    NoteDelete(u64),
    Noop,
}

impl Application for IslandApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let now = Local::now();
        let app = Self {
            core,
            popup: None,
            now,
            calendar: CalendarState::from_date(now.date_naive()),
            sys_stats: SystemStats::default(),
            media: MediaState::default(),
            power: PowerState::default(),
            network: NetworkState::default(),
            clock_tab: ClockTab::Timer,
            timer: CountdownTimer::new(1500),
            stopwatch: Stopwatch::default(),
            alarms: AlarmStore::load(),
            alarm_draft_hour: 7,
            alarm_draft_minute: 30,
            notes: NoteStore::load(),
            note_draft: String::new(),
            eq_phase: 0.0,
        };
        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let clock_sub = Subscription::run(|| {
            cosmic::iced::stream::channel(
                8,
                move |mut output: mpsc::Sender<Message>| async move {
                    loop {
                        let now = Local::now();
                        let wait = Duration::from_secs((60 - now.second()) as u64)
                            - Duration::from_nanos(now.nanosecond() as u64);
                        tokio::time::sleep(wait).await;
                        if output.send(Message::ClockTick).await.is_err() {
                            break;
                        }
                    }
                },
            )
        });

        let mut subs = vec![
            clock_sub,
            dbus_mpris::subscription().map(Message::MediaUpdated),
            dbus_power::subscription().map(Message::PowerUpdated),
            dbus_network::subscription().map(Message::NetworkUpdated),
        ];

        if self.timer.running {
            subs.push(
                cosmic::iced::time::every(Duration::from_secs(1)).map(|_| Message::TimerTick),
            );
        }

        if self.stopwatch.running {
            subs.push(
                cosmic::iced::time::every(Duration::from_millis(100))
                    .map(|_| Message::StopwatchTick),
            );
        }

        if self.media.is_playing() {
            subs.push(
                cosmic::iced::time::every(Duration::from_millis(50)).map(|_| Message::EqTick),
            );
        }

        if self.popup.is_some() {
            subs.push(sysmon::subscription().map(Message::SysStatsUpdated));
        }

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::TogglePopup => {
                tracing::info!(open = self.popup.is_some(), "toggle popup");
                if let Some(id) = self.popup.take() {
                    return surface_task(destroy_popup(id));
                }
                return surface_task(app_popup::<Self>(
                    |_| Default::default(),
                    |app: &mut Self| {
                        let new_id = Id::unique();
                        app.popup.replace(new_id);
                        let mut popup_settings = app.core.applet.get_popup_settings(
                            app.core.main_window_id().unwrap(),
                            new_id,
                            Some((720, 520)),
                            None,
                            None,
                        );
                        popup_settings.positioner.size_limits = Limits::NONE
                            .min_width(680.0)
                            .max_width(760.0)
                            .min_height(1.0)
                            .max_height(820.0);
                        popup_settings
                    },
                    None,
                ));
            }
            Message::PopupClosed(id) => {
                tracing::info!(?id, "popup closed");
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }
            Message::ClockTick => {
                self.now = Local::now();
                self.calendar.sync_today(self.now.date_naive());
                let fired = self.alarms.check_trigger(self.now.date_naive(), self.now.time());
                return Task::batch(fired.into_iter().map(|alarm| {
                    let summary = format!("Alarm · {}", alarm.formatted_time());
                    let body = alarm.label;
                    Task::perform(
                        async move {
                            let _ = tokio::process::Command::new("notify-send")
                                .args(["-a", "COSMIC Dynamic Island", &summary, &body])
                                .output()
                                .await;
                        },
                        |_| cosmic::Action::App(Message::Noop),
                    )
                }));
            }
            Message::SysStatsUpdated(stats) => {
                self.sys_stats = stats;
            }
            Message::MediaUpdated(media) => {
                self.media = media;
            }
            Message::MediaAction(cmd) => {
                if let Some(bus_name) = self.media.bus_name.clone() {
                    return Task::perform(
                        async move {
                            let _ = dbus_mpris::send_command(bus_name, cmd).await;
                        },
                        |_| cosmic::Action::App(Message::Noop),
                    );
                }
            }
            Message::PowerUpdated(power) => {
                self.power = power;
            }
            Message::NetworkUpdated(network) => {
                self.network = network;
            }
            Message::CalendarPrevMonth => {
                self.calendar.prev_month();
            }
            Message::CalendarNextMonth => {
                self.calendar.next_month();
            }
            Message::CalendarSelectDay(day) => {
                self.calendar.select_day(day);
            }
            Message::CalendarResetToday => {
                self.now = Local::now();
                self.calendar = CalendarState::from_date(self.now.date_naive());
            }
            Message::ClockTabSelected(tab) => {
                self.clock_tab = tab;
            }
            Message::TimerToggle => {
                self.timer.toggle();
            }
            Message::TimerReset => {
                self.timer.reset();
            }
            Message::TimerPreset(secs) => {
                self.timer.set_preset(secs);
            }
            Message::TimerAdjust(delta) => {
                self.timer.adjust_seconds(delta);
            }
            Message::TimerTick => {
                self.timer.tick();
            }
            Message::StopwatchToggle => {
                self.stopwatch.toggle();
            }
            Message::StopwatchLap => {
                self.stopwatch.lap();
            }
            Message::StopwatchReset => {
                self.stopwatch.reset();
            }
            Message::StopwatchTick => {
                self.stopwatch.tick_tenth();
            }
            Message::AlarmAdjustHour(delta) => {
                self.alarm_draft_hour = (self.alarm_draft_hour as i32 + delta).rem_euclid(24) as u32;
            }
            Message::AlarmAdjustMinute(delta) => {
                self.alarm_draft_minute = (self.alarm_draft_minute as i32 + delta).rem_euclid(60) as u32;
            }
            Message::AlarmAdd => {
                let label = format!("Alarm {:02}:{:02}", self.alarm_draft_hour, self.alarm_draft_minute);
                self.alarms.add(self.alarm_draft_hour, self.alarm_draft_minute, label);
            }
            Message::AlarmToggle(id) => {
                self.alarms.toggle(id);
            }
            Message::AlarmDelete(id) => {
                self.alarms.delete(id);
            }
            Message::AlarmDismiss => {
                self.alarms.dismiss();
            }
            Message::EqTick => {
                self.eq_phase = (self.eq_phase + 0.05) % 628.3185;
            }
            Message::NoteDraftChanged(value) => {
                self.note_draft = value;
            }
            Message::NoteAdd => {
                let trimmed = self.note_draft.trim().to_string();
                if !trimmed.is_empty() {
                    self.notes.add(trimmed);
                    self.note_draft.clear();
                }
            }
            Message::NoteToggle(id) => {
                self.notes.toggle(id);
            }
            Message::NoteDelete(id) => {
                self.notes.delete(id);
            }
            Message::Noop => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let mut pill_items: Vec<Element<'_, Self::Message>> = Vec::new();

        if self.media.is_playing() {
            let short_title = truncate_label(&self.media.title, 16);
            let mut media_row: Vec<Element<'_, Self::Message>> = Vec::new();
            if let Some(ref handle) = self.media.art_handle {
                media_row.push(
                    image(handle.clone())
                        .width(Length::Fixed(16.0))
                        .height(Length::Fixed(16.0))
                        .content_fit(ContentFit::Cover)
                        .border_radius(4.0)
                        .into(),
                );
            }
            media_row.push(self.view_eq_bars(false));
            media_row.push(text(short_title).size(12).into());
            let media_chip = container(
                row::with_children(media_row)
                    .spacing(6)
                    .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::indicator_chip_class());
            pill_items.push(media_chip.into());
        }

        if let Some(alarm) = self.alarms.ringing() {
            let alarm_chip = container(
                row![
                    icon::from_name("alarm-symbolic").size(13),
                    text(format!("{}!", alarm.formatted_time())).size(12)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::alarm_ring_chip_class());
            pill_items.push(alarm_chip.into());
        }

        if self.timer.is_active_indicator() {
            let timer_chip = container(
                row![
                    icon::from_name("alarm-symbolic").size(13),
                    text(self.timer.formatted_remaining()).size(12)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::timer_chip_class());
            pill_items.push(timer_chip.into());
        }

        if self.stopwatch.is_active_indicator() {
            let sw_chip = container(
                row![
                    icon::from_name("preferences-system-time-symbolic").size(13),
                    text(self.stopwatch.formatted_short()).size(12)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::stopwatch_chip_class());
            pill_items.push(sw_chip.into());
        }

        let formatted_clock = self.now.format("%a, %b %-d  %H:%M").to_string();
        pill_items.push(
            text(formatted_clock)
                .size(13)
                .into(),
        );

        if self.power.charging {
            let charge_chip = container(
                row![
                    icon::from_name("battery-full-charging-symbolic").size(13),
                    text(format!("{}%", self.power.percentage.round() as u8)).size(12)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::charging_chip_class());
            pill_items.push(charge_chip.into());
        }

        if self.network.hotspot_active {
            let hotspot_chip = container(
                row![
                    icon::from_name("network-wireless-hotspot-symbolic").size(13),
                    text("AP").size(11)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::hotspot_chip_class());
            pill_items.push(hotspot_chip.into());
        }

        let pill_body = container(
            row::with_children(pill_items)
                .spacing(8)
                .align_y(Alignment::Center),
        )
        .padding([4, 14])
        .class(style::idle_pill_class(self.popup.is_some()));

        let trigger = button::custom(pill_body)
            .padding(0)
            .class(cosmic::theme::Button::AppletIcon)
            .on_press_down(Message::TogglePopup);

        self.core.applet.autosize_window(trigger).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let header = row![
            column![
                text(self.now.format("%A, %B %-d").to_string()).size(18),
                text(self.now.format("%H:%M").to_string()).size(13),
            ]
            .spacing(2),
            space::horizontal(),
            self.view_system_badges(),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill);

        let left_column = column![
            container(calendar::view_calendar(&self.calendar))
                .padding(14)
                .width(Length::Fill)
                .class(style::glass_card_class()),
            container(self.view_sysmon())
                .padding(14)
                .width(Length::Fill)
                .class(style::glass_card_class()),
        ]
        .spacing(12)
        .width(Length::FillPortion(10));

        let right_column = column![
            container(self.view_media_player())
                .padding(14)
                .width(Length::Fill)
                .class(style::glass_card_class()),
            container(self.view_clock_widget())
                .padding(14)
                .width(Length::Fill)
                .class(style::glass_card_class()),
            container(self.view_notes_widget())
                .padding(14)
                .width(Length::Fill)
                .class(style::glass_card_class()),
        ]
        .spacing(12)
        .width(Length::FillPortion(11));

        let body = column![
            header,
            row![left_column, right_column]
                .spacing(12)
                .width(Length::Fill),
        ]
        .spacing(14)
        .padding(18)
        .width(Length::Fixed(720.0));

        self.core
            .applet
            .popup_container(scrollable(body).height(Length::Shrink))
            .limits(
                Limits::NONE
                    .min_width(680.0)
                    .max_width(760.0)
                    .min_height(1.0)
                    .max_height(820.0),
            )
            .into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl IslandApplet {
    fn view_system_badges(&self) -> Element<'_, Message> {
        let mut badges: Vec<Element<'_, Message>> = Vec::new();

        let battery_icon = if self.power.charging {
            "battery-full-charging-symbolic"
        } else {
            "battery-good-symbolic"
        };

        let battery_label = if let Some(ref rem) = self.power.time_remaining {
            format!("{}% · {}", self.power.percentage.round() as u8, rem)
        } else {
            format!("{}%", self.power.percentage.round() as u8)
        };

        badges.push(
            container(
                row![
                    icon::from_name(battery_icon).size(15),
                    text(battery_label).size(12),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .class(style::badge_surface_class(self.power.charging))
            .into(),
        );

        let hotspot_label = if self.network.hotspot_active {
            if self.network.hotspot_ssid.is_empty() {
                "Hotspot On".to_string()
            } else {
                format!("AP · {}", truncate_label(&self.network.hotspot_ssid, 12))
            }
        } else {
            "Hotspot Off".to_string()
        };

        badges.push(
            container(
                row![
                    icon::from_name("network-wireless-hotspot-symbolic").size(15),
                    text(hotspot_label).size(12),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .class(style::badge_surface_class(self.network.hotspot_active))
            .into(),
        );

        row::with_children(badges)
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_sysmon(&self) -> Element<'_, Message> {
        column![
            text("System Monitor").size(13),
            row![
                self.view_usage_meter("CPU", self.sys_stats.cpu_percent, true),
                self.view_usage_meter("RAM", self.sys_stats.ram_percent, false),
            ]
            .spacing(12)
            .width(Length::Fill),
            row![
                column![
                    text("Download").size(11),
                    text(sysmon::format_rate(self.sys_stats.rx_bytes_per_sec)).size(13),
                ]
                .spacing(2)
                .width(Length::FillPortion(1)),
                column![
                    text("Upload").size(11),
                    text(sysmon::format_rate(self.sys_stats.tx_bytes_per_sec)).size(13),
                ]
                .spacing(2)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12)
            .width(Length::Fill),
        ]
        .spacing(10)
        .width(Length::Fill)
        .into()
    }

    fn view_usage_meter<'a>(
        &self,
        label: &'a str,
        percent: f32,
        is_cpu: bool,
    ) -> Element<'a, Message> {
        let clamped = percent.clamp(0.0, 100.0);
        let filled = clamped.round() as u16;
        let remaining = 100u16.saturating_sub(filled);

        let mut bar_segments: Vec<Element<'a, Message>> = Vec::new();
        if filled > 0 {
            bar_segments.push(
                container(Space::new().width(Length::Fill).height(Length::Fixed(6.0)))
                    .width(Length::FillPortion(filled))
                    .height(Length::Fixed(6.0))
                    .class(style::progress_fill_class(is_cpu))
                    .into(),
            );
        }
        if remaining > 0 {
            bar_segments.push(
                Space::new()
                    .width(Length::FillPortion(remaining))
                    .height(Length::Fixed(6.0))
                    .into(),
            );
        }

        let bar = container(row::with_children(bar_segments).width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fixed(6.0))
            .class(style::progress_track_class());

        column![
            row![
                text(label).size(11),
                space::horizontal(),
                text(format!("{:.0}%", clamped)).size(15),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill),
            bar,
        ]
        .spacing(5)
        .width(Length::FillPortion(1))
        .into()
    }

    fn view_media_player(&self) -> Element<'_, Message> {
        let title_text = if self.media.title.is_empty() {
            "No active player".to_string()
        } else {
            truncate_label(&self.media.title, 26)
        };

        let artist_text = if self.media.artist.is_empty() {
            if self.media.player_identity.is_empty() {
                "Waiting for MPRIS playback".to_string()
            } else {
                truncate_label(&self.media.player_identity, 28)
            }
        } else {
            truncate_label(&self.media.artist, 28)
        };

        let player_label = if self.media.player_identity.is_empty() {
            "Player".to_string()
        } else {
            truncate_label(&self.media.player_identity, 14)
        };

        let status_label = if self.media.is_playing() {
            format!("MPRIS · {} · Playing", player_label)
        } else if self.media.bus_name.is_some() {
            format!("MPRIS · {} · Paused", player_label)
        } else {
            "MPRIS · Ready".to_string()
        };

        let status_row: Element<'_, Message> = if self.media.is_playing() {
            row![self.view_eq_bars(false), text(status_label).size(11)]
                .spacing(6)
                .align_y(Alignment::Center)
                .into()
        } else {
            text(status_label).size(11).into()
        };

        let play_icon = if self.media.is_playing() {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        };

        let artwork: Element<'_, Message> = if let Some(ref handle) = self.media.art_handle {
            container(
                image(handle.clone())
                    .width(Length::Fixed(48.0))
                    .height(Length::Fixed(48.0))
                    .content_fit(ContentFit::Cover)
                    .border_radius(12.0),
            )
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .class(style::artwork_frame_class())
            .into()
        } else if self.media.is_playing() {
            container(self.view_eq_bars(true))
                .width(Length::Fixed(48.0))
                .height(Length::Fixed(48.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::artwork_frame_class())
                .into()
        } else {
            container(icon::from_name("audio-x-generic-symbolic").size(22))
                .width(Length::Fixed(48.0))
                .height(Length::Fixed(48.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::artwork_frame_class())
                .into()
        };

        let prev_btn = button::custom(
            container(icon::from_name("media-skip-backward-symbolic").size(15))
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::transport_button_circle_class()),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::MediaAction(MediaCommand::Previous));

        let play_btn = button::custom(
            container(icon::from_name(play_icon).size(16))
                .width(Length::Fixed(36.0))
                .height(Length::Fixed(36.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::play_button_circle_class()),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::MediaAction(MediaCommand::PlayPause));

        let next_btn = button::custom(
            container(icon::from_name("media-skip-forward-symbolic").size(15))
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::transport_button_circle_class()),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::MediaAction(MediaCommand::Next));

        let controls = row![prev_btn, play_btn, next_btn]
            .spacing(6)
            .align_y(Alignment::Center);

        row![
            artwork,
            column![
                text(title_text).size(14),
                text(artist_text).size(12),
                status_row,
            ]
            .spacing(2)
            .width(Length::Fill),
            controls,
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_clock_widget(&self) -> Element<'_, Message> {
        let readout = match self.clock_tab {
            ClockTab::Timer => self.timer.formatted_remaining(),
            ClockTab::Stopwatch => self.stopwatch.formatted_full(),
            ClockTab::Alarm => format!("{:02}:{:02}", self.alarm_draft_hour, self.alarm_draft_minute),
        };

        let header_row = row![
            clock_tab_button("Timer", ClockTab::Timer, self.clock_tab == ClockTab::Timer),
            clock_tab_button(
                "Stopwatch",
                ClockTab::Stopwatch,
                self.clock_tab == ClockTab::Stopwatch,
            ),
            clock_tab_button("Alarm", ClockTab::Alarm, self.clock_tab == ClockTab::Alarm),
            space::horizontal(),
            text(readout).size(20),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill);

        let mut sections: Vec<Element<'_, Message>> = vec![header_row.into()];

        if let Some(ringing) = self.alarms.ringing() {
            let banner = container(
                row![
                    icon::from_name("alarm-symbolic").size(14),
                    text(format!("{} ringing", ringing.formatted_time())).size(12),
                    space::horizontal(),
                    button::suggested("Dismiss").on_press(Message::AlarmDismiss),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .padding([6, 10])
            .width(Length::Fill)
            .class(style::alarm_ring_chip_class());
            sections.push(banner.into());
        }

        match self.clock_tab {
            ClockTab::Timer => {
                let toggle_label = if self.timer.running { "Pause" } else { "Start" };
                sections.push(
                    row![
                        button::standard("5m").on_press(Message::TimerPreset(300)),
                        button::standard("15m").on_press(Message::TimerPreset(900)),
                        button::standard("25m").on_press(Message::TimerPreset(1500)),
                        button::standard("+1m").on_press(Message::TimerAdjust(60)),
                        space::horizontal(),
                        button::suggested(toggle_label).on_press(Message::TimerToggle),
                        button::standard("Reset").on_press(Message::TimerReset),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .into(),
                );
            }
            ClockTab::Stopwatch => {
                let toggle_label = if self.stopwatch.running { "Pause" } else { "Start" };
                sections.push(
                    row![
                        button::suggested(toggle_label).on_press(Message::StopwatchToggle),
                        button::standard("Lap").on_press(Message::StopwatchLap),
                        button::standard("Reset").on_press(Message::StopwatchReset),
                        space::horizontal(),
                        text(format!("{} laps", self.stopwatch.laps.len())).size(11),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .into(),
                );

                if !self.stopwatch.laps.is_empty() {
                    let mut lap_rows: Vec<Element<'_, Message>> = Vec::new();
                    let total_laps = self.stopwatch.laps.len();
                    for (idx, lap_tenths) in self.stopwatch.laps.iter().take(3).enumerate() {
                        let lap_num = total_laps.saturating_sub(idx);
                        let lap_text = Stopwatch::format_tenths(*lap_tenths);
                        lap_rows.push(
                            row![
                                text(format!("Lap {}", lap_num)).size(12),
                                space::horizontal(),
                                text(lap_text).size(12),
                            ]
                            .width(Length::Fill)
                            .into(),
                        );
                    }
                    sections.push(column::with_children(lap_rows).spacing(4).into());
                }
            }
            ClockTab::Alarm => {
                sections.push(
                    row![
                        button::standard("-h").on_press(Message::AlarmAdjustHour(-1)),
                        button::standard("+h").on_press(Message::AlarmAdjustHour(1)),
                        button::standard("-5m").on_press(Message::AlarmAdjustMinute(-5)),
                        button::standard("+5m").on_press(Message::AlarmAdjustMinute(5)),
                        button::standard("+1m").on_press(Message::AlarmAdjustMinute(1)),
                        space::horizontal(),
                        button::suggested("Add").on_press(Message::AlarmAdd),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .into(),
                );

                let mut alarm_rows: Vec<Element<'_, Message>> = Vec::new();
                for alarm in self.alarms.items() {
                    alarm_rows.push(self.view_alarm_row(alarm));
                }
                if alarm_rows.is_empty() {
                    alarm_rows.push(text("No alarms set.").size(12).into());
                }
                sections.push(container(scrollable(column::with_children(alarm_rows).spacing(4))
                    .height(Length::Shrink))
                    .max_height(132.0)
                    .into());
            }
        }

        column::with_children(sections)
            .spacing(10)
            .width(Length::Fill)
            .into()
    }

    fn view_alarm_row<'a>(&self, alarm: &'a AlarmItem) -> Element<'a, Message> {
        let check_icon = if alarm.enabled {
            "checkbox-checked-symbolic"
        } else {
            "checkbox-symbolic"
        };
        let status = if alarm.enabled { "On" } else { "Off" };

        row![
            button::icon(icon::from_name(check_icon))
                .icon_size(14)
                .on_press(Message::AlarmToggle(alarm.id)),
            text(alarm.formatted_time()).size(13),
            text(format!("· {} ({})", alarm.label, status))
                .size(12)
                .width(Length::Fill),
            button::icon(icon::from_name("user-trash-symbolic"))
                .icon_size(14)
                .on_press(Message::AlarmDelete(alarm.id)),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_notes_widget(&self) -> Element<'_, Message> {
        let input_row = row![
            text_input("Add quick note or reminder...", &self.note_draft)
                .on_input(Message::NoteDraftChanged)
                .on_submit(|_| Message::NoteAdd)
                .width(Length::Fill),
            button::suggested("Add").on_press(Message::NoteAdd),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut list_items: Vec<Element<'_, Message>> = Vec::new();
        for note in self.notes.items() {
            list_items.push(self.view_note_row(note));
        }

        if list_items.is_empty() {
            list_items.push(text("No reminders saved yet.").size(12).into());
        }

        column![
            text("Quick Notes & Reminders").size(13),
            input_row,
            container(scrollable(column::with_children(list_items).spacing(6))
                .height(Length::Shrink))
                .max_height(180.0),
        ]
        .spacing(8)
        .width(Length::Fill)
        .into()
    }

    fn view_note_row<'a>(&self, note: &'a QuickNote) -> Element<'a, Message> {
        let check_icon = if note.done {
            "checkbox-checked-symbolic"
        } else {
            "checkbox-symbolic"
        };

        let label = if note.done {
            format!("[x] {}", note.text)
        } else {
            note.text.clone()
        };

        row![
            button::icon(icon::from_name(check_icon))
                .icon_size(14)
                .on_press(Message::NoteToggle(note.id)),
            text(label).size(13).width(Length::Fill),
            button::icon(icon::from_name("user-trash-symbolic"))
                .icon_size(14)
                .on_press(Message::NoteDelete(note.id)),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_eq_bars(&self, large: bool) -> Element<'_, Message> {
        let t = self.eq_phase;
        let (bar_w, gap, min_h, span_h, box_h) = if large {
            (4.0, 3, 5.0, 17.0, 22.0)
        } else {
            (3.0, 2, 3.0, 9.0, 12.0)
        };
        let h1 = eq_bar_height(t, 0.90, 0.00, min_h, span_h);
        let h2 = eq_bar_height(t, 0.72, 0.15, min_h, span_h);
        let h3 = eq_bar_height(t, 1.05, 0.30, min_h, span_h);

        container(
            row![eq_bar(bar_w, h1), eq_bar(bar_w, h2), eq_bar(bar_w, h3)]
                .spacing(gap)
                .align_y(Alignment::End),
        )
        .height(Length::Fixed(box_h))
        .align_y(Vertical::Bottom)
        .into()
    }
}

fn clock_tab_button<'a>(label: &'a str, tab: ClockTab, active: bool) -> Element<'a, Message> {
    let btn = if active {
        button::suggested(label)
    } else {
        button::standard(label)
    };
    btn.on_press(Message::ClockTabSelected(tab)).into()
}

fn eq_bar(width: f32, height: f32) -> Element<'static, Message> {
    container(
        Space::new()
            .width(Length::Fixed(width))
            .height(Length::Fixed(height)),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .class(style::eq_bar_class())
    .into()
}

fn eq_bar_height(t: f32, period_secs: f32, delay_secs: f32, min_h: f32, span_h: f32) -> f32 {
    let angle = ((t + delay_secs) / period_secs) * std::f32::consts::TAU;
    let wave = 0.5 - 0.5 * angle.cos();
    min_h + wave * span_h
}

fn truncate_label(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", collected.trim_end())
    } else {
        collected
    }
}
