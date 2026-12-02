use crate::config::ThemePalette;
use cosmic::iced::{Background, Border, Color, Shadow};
use cosmic::theme;
use cosmic::widget::container;
use cosmic::Theme;

pub fn popup_surface_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_m.into();
        if palette.use_custom {
            let bg = Color::from_rgba(
                palette.background.r,
                palette.background.g,
                palette.background.b,
                palette.opacity,
            );
            let border_color = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.16,
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius,
                },
                shadow: Shadow::default(),
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let cosmic = theme.cosmic();
        let surface = cosmic.background(true);
        let bg = Color::from(surface.base);
        let border_color = Color::from(surface.divider);
        let on = Color::from(surface.on);
        container::Style {
            text_color: Some(on),
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: Some(on),
            snap: true,
        }
    })
}

pub fn idle_pill_class(_expanded: bool, palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        // The pill itself is fully transparent so it blends into the panel.
        // Individual indicator chips (e.g. the music chip) keep their own
        // backgrounds. Corner radius still follows the system theme.
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        let (text_color, icon_color) = if palette.use_custom {
            (Some(palette.foreground), Some(palette.foreground))
        } else {
            (None, None)
        };
        container::Style {
            text_color,
            background: None,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color,
            snap: true,
        }
    })
}

pub fn indicator_chip_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        let fg = if palette.use_custom {
            palette.foreground
        } else {
            Color::from_rgba(0.95, 0.97, 1.0, 0.95)
        };
        let bg = if palette.use_custom {
            Color::from_rgba(palette.accent.r, palette.accent.g, palette.accent.b, 0.18)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.12)
        };
        let border = if palette.use_custom {
            Color::from_rgba(palette.accent.r, palette.accent.g, palette.accent.b, 0.32)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.16)
        };
        container::Style {
            text_color: Some(fg),
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 0.75,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: Some(fg),
            snap: true,
        }
    })
}

pub fn eq_bar_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        let color = if palette.use_custom {
            palette.accent
        } else {
            Color::from_rgb(0.49, 0.83, 0.99)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(color)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn timer_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.99, 0.90, 0.54)),
        background: Some(Background::Color(Color::from_rgba(0.98, 0.75, 0.14, 0.18))),
        border: Border {
            color: Color::from_rgba(0.98, 0.75, 0.14, 0.28),
            width: 0.75,
            radius: theme.cosmic().corner_radii.radius_xl.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.99, 0.90, 0.54)),
        snap: true,
    })
}

pub fn charging_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.65, 0.95, 0.81)),
        background: Some(Background::Color(Color::from_rgba(0.20, 0.83, 0.60, 0.18))),
        border: Border {
            color: Color::from_rgba(0.20, 0.83, 0.60, 0.28),
            width: 0.75,
            radius: theme.cosmic().corner_radii.radius_xl.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.65, 0.95, 0.81)),
        snap: true,
    })
}

pub fn hotspot_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.73, 0.90, 0.99)),
        background: Some(Background::Color(Color::from_rgba(0.22, 0.74, 0.97, 0.20))),
        border: Border {
            color: Color::from_rgba(0.22, 0.74, 0.97, 0.30),
            width: 0.75,
            radius: theme.cosmic().corner_radii.radius_xl.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.73, 0.90, 0.99)),
        snap: true,
    })
}

pub fn play_button_circle_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        if palette.use_custom {
            let fg = Color::from_rgb(0.05, 0.06, 0.08);
            return container::Style {
                text_color: Some(fg),
                background: Some(Background::Color(palette.accent)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius,
                },
                shadow: Shadow::default(),
                icon_color: Some(fg),
                snap: true,
            };
        }

        let is_dark = theme.cosmic().is_dark;
        let (bg, fg) = if is_dark {
            (
                Color::from_rgb(0.98, 0.99, 1.0),
                Color::from_rgb(0.05, 0.06, 0.08),
            )
        } else {
            (
                Color::from_rgb(0.07, 0.08, 0.10),
                Color::from_rgb(0.98, 0.99, 1.0),
            )
        };
        container::Style {
            text_color: Some(fg),
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: Some(fg),
            snap: true,
        }
    })
}

pub fn transport_button_circle_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        if palette.use_custom {
            let bg = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.10,
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius,
                },
                shadow: Shadow::default(),
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let is_dark = theme.cosmic().is_dark;
        let bg = if is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            Color::from_rgba(0.08, 0.09, 0.12, 0.07)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn glass_card_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_m.into();
        if palette.use_custom {
            let bg = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.07,
            );
            let border = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.14,
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius,
                },
                shadow: Shadow::default(),
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let cosmic = theme.cosmic();
        let component = &cosmic.background(true).component;
        let bg = Color::from(component.base);
        let border = Color::from(component.divider);
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn badge_surface_class(active: bool, palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let cosmic = theme.cosmic();
        let radius = cosmic.corner_radii.radius_xl.into();
        let (ar, ag, ab) = if palette.use_custom {
            (palette.accent.r, palette.accent.g, palette.accent.b)
        } else {
            let accent = cosmic.accent_color();
            (accent.red, accent.green, accent.blue)
        };
        let (bg, border) = if active {
            (
                Color::from_rgba(ar, ag, ab, 0.22),
                Color::from_rgba(ar, ag, ab, 0.48),
            )
        } else if palette.use_custom {
            (
                Color::from_rgba(palette.foreground.r, palette.foreground.g, palette.foreground.b, 0.08),
                Color::from_rgba(palette.foreground.r, palette.foreground.g, palette.foreground.b, 0.16),
            )
        } else if cosmic.is_dark {
            (
                Color::from_rgba(1.0, 1.0, 1.0, 0.07),
                Color::from_rgba(1.0, 1.0, 1.0, 0.12),
            )
        } else {
            (
                Color::from_rgba(0.08, 0.09, 0.12, 0.05),
                Color::from_rgba(0.08, 0.09, 0.12, 0.10),
            )
        };
        container::Style {
            text_color: if palette.use_custom {
                Some(palette.foreground)
            } else {
                None
            },
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: if palette.use_custom {
                Some(palette.foreground)
            } else {
                None
            },
            snap: true,
        }
    })
}

pub fn artwork_frame_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_s.into();
        let (ar, ag, ab) = if palette.use_custom {
            (palette.accent.r, palette.accent.g, palette.accent.b)
        } else {
            let accent = theme.cosmic().accent_color();
            (accent.red, accent.green, accent.blue)
        };
        container::Style {
            text_color: Some(Color::WHITE),
            background: Some(Background::Color(Color::from_rgba(ar, ag, ab, 0.28))),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                width: 1.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: Some(Color::WHITE),
            snap: true,
        }
    })
}

pub fn calendar_day_class(
    is_today: bool,
    is_selected: bool,
    palette: ThemePalette,
) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        let (ar, ag, ab) = if palette.use_custom {
            (palette.accent.r, palette.accent.g, palette.accent.b)
        } else {
            let accent = theme.cosmic().accent_color();
            (accent.red, accent.green, accent.blue)
        };
        let (bg, border, text_color) = if is_today {
            (
                Some(Background::Color(Color::from_rgb(ar, ag, ab))),
                Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius,
                },
                Some(Color::from_rgb(0.05, 0.07, 0.10)),
            )
        } else if is_selected {
            (
                Some(Background::Color(Color::from_rgba(ar, ag, ab, 0.22))),
                Border {
                    color: Color::from_rgba(ar, ag, ab, 0.55),
                    width: 1.0,
                    radius,
                },
                if palette.use_custom {
                    Some(palette.foreground)
                } else {
                    None
                },
            )
        } else {
            (
                None,
                Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius,
                },
                if palette.use_custom {
                    Some(palette.foreground)
                } else {
                    None
                },
            )
        };
        container::Style {
            text_color,
            background: bg,
            border,
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn progress_track_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| {
        let bg = if theme.cosmic().is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.12)
        } else {
            Color::from_rgba(0.08, 0.09, 0.12, 0.10)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: theme.cosmic().corner_radii.radius_xl.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn progress_fill_class(is_cpu: bool, palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let radius = theme.cosmic().corner_radii.radius_xl.into();
        let color = if is_cpu {
            if palette.use_custom {
                palette.accent
            } else {
                Color::from_rgb(0.49, 0.83, 0.99)
            }
        } else {
            Color::from_rgb(0.43, 0.91, 0.72)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(color)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius,
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn swatch_dot_class(color: Color, active: bool) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| container::Style {
        text_color: None,
        background: Some(Background::Color(color)),
        border: Border {
            color: if active {
                Color::WHITE
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.30)
            },
            width: if active { 2.0 } else { 1.0 },
            radius: theme.cosmic().corner_radii.radius_xl.into(),
        },
        shadow: Shadow::default(),
        icon_color: None,
        snap: true,
    })
}

pub fn stopwatch_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.84, 0.78, 1.0)),
        background: Some(Background::Color(Color::from_rgba(0.55, 0.36, 0.96, 0.22))),
        border: Border {
            color: Color::from_rgba(0.55, 0.36, 0.96, 0.36),
            width: 0.75,
            radius: theme.cosmic().corner_radii.radius_xl.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.84, 0.78, 1.0)),
        snap: true,
    })
}

pub fn alarm_ring_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(1.0, 0.80, 0.82)),
        background: Some(Background::Color(Color::from_rgba(0.96, 0.25, 0.37, 0.24))),
        border: Border {
            color: Color::from_rgba(0.96, 0.25, 0.37, 0.42),
            width: 0.75,
            radius: theme.cosmic().corner_radii.radius_xl.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(1.0, 0.80, 0.82)),
        snap: true,
    })
}
