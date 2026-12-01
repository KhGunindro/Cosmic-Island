use crate::app::Message;
use crate::style;
use chrono::{Datelike, NaiveDate};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{button, column, container, icon, row, space, text};
use cosmic::Element;

const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

#[derive(Debug, Clone)]
pub struct CalendarState {
    pub year: i32,
    pub month: u32,
    pub today: NaiveDate,
    pub selected: NaiveDate,
}

impl CalendarState {
    pub fn from_date(date: NaiveDate) -> Self {
        Self {
            year: date.year(),
            month: date.month(),
            today: date,
            selected: date,
        }
    }

    pub fn sync_today(&mut self, today: NaiveDate) {
        self.today = today;
    }

    pub fn prev_month(&mut self) {
        if self.month == 1 {
            self.month = 12;
            self.year -= 1;
        } else {
            self.month -= 1;
        }
    }

    pub fn next_month(&mut self) {
        if self.month == 12 {
            self.month = 1;
            self.year += 1;
        } else {
            self.month += 1;
        }
    }

    pub fn select_day(&mut self, day: u32) {
        if let Some(date) = NaiveDate::from_ymd_opt(self.year, self.month, day) {
            self.selected = date;
        }
    }

    pub fn month_title(&self) -> String {
        let name = match self.month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            _ => "December",
        };
        format!("{} {}", name, self.year)
    }

    pub fn days_in_month(&self) -> u32 {
        let (next_y, next_m) = if self.month == 12 {
            (self.year + 1, 1)
        } else {
            (self.year, self.month + 1)
        };
        let first_this = NaiveDate::from_ymd_opt(self.year, self.month, 1).unwrap();
        let first_next = NaiveDate::from_ymd_opt(next_y, next_m, 1).unwrap();
        (first_next - first_this).num_days() as u32
    }

    pub fn leading_blanks(&self) -> u32 {
        let first = NaiveDate::from_ymd_opt(self.year, self.month, 1).unwrap();
        first.weekday().num_days_from_sunday()
    }
}

pub fn view_calendar(state: &CalendarState, palette: crate::config::ThemePalette) -> Element<'_, Message> {
    let nav = row![
        button::text(state.month_title())
            .on_press(Message::CalendarResetToday),
        space::horizontal(),
        button::icon(icon::from_name("go-previous-symbolic"))
            .icon_size(14)
            .on_press(Message::CalendarPrevMonth),
        button::icon(icon::from_name("go-next-symbolic"))
            .icon_size(14)
            .on_press(Message::CalendarNextMonth),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let header_row = row::with_children(
        WEEKDAYS
            .iter()
            .map(|label| {
                container(text(*label).size(11))
                    .width(Length::FillPortion(1))
                    .align_x(Horizontal::Center)
                    .into()
            })
            .collect::<Vec<Element<'_, Message>>>(),
    )
    .spacing(2)
    .width(Length::Fill);

    let leading = state.leading_blanks();
    let total_days = state.days_in_month();
    let total_cells = ((leading + total_days + 6) / 7) * 7;

    let mut week_rows: Vec<Element<'_, Message>> = Vec::new();
    let mut current_week: Vec<Element<'_, Message>> = Vec::new();

    for cell in 0..total_cells {
        if cell < leading || cell >= leading + total_days {
            current_week.push(
                container(text(""))
                    .width(Length::FillPortion(1))
                    .height(Length::Fixed(28.0))
                    .into(),
            );
        } else {
            let day = cell - leading + 1;
            let date = NaiveDate::from_ymd_opt(state.year, state.month, day).unwrap();
            let is_today = date == state.today;
            let is_selected = date == state.selected;

            let day_box = container(text(format!("{}", day)).size(12))
                .width(Length::Fill)
                .height(Length::Fixed(28.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::calendar_day_class(is_today, is_selected, palette));

            let day_btn = button::custom(day_box)
                .padding(0)
                .width(Length::FillPortion(1))
                .class(cosmic::theme::Button::Text)
                .on_press(Message::CalendarSelectDay(day));

            current_week.push(day_btn.into());
        }

        if current_week.len() == 7 {
            let finished = std::mem::take(&mut current_week);
            week_rows.push(
                row::with_children(finished)
                    .spacing(2)
                    .width(Length::Fill)
                    .into(),
            );
        }
    }

    column![
        nav,
        header_row,
        column::with_children(week_rows).spacing(2),
    ]
    .spacing(8)
    .width(Length::Fill)
    .into()
}
