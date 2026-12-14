use crate::settings::AppSettings;
use crate::sleep::pick_idea_and_color;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BreakKind {
    Mini,
    Regular,
    Long,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveBreak {
    pub kind: BreakKind,
    pub title: String,
    pub text: String,
    pub color: String,
    pub opacity: f32,
    pub duration_sec: u64,
    pub remaining_sec: u64,
    pub strict: bool,
    pub can_postpone: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseReason {
    Manual { remaining_sec: Option<u64> },
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NextBreaks {
    pub mini: Option<u64>,
    pub regular: Option<u64>,
    pub long: Option<u64>,
}

#[derive(Debug)]
pub struct BreaksPlanner {
    pub settings: AppSettings,
    pub break_number: u32,
    pub next_kind: Option<BreakKind>,
    pub seconds_to_next: u64,
    pub seconds_to_long: u64,
    pub postpones_used: u32,
    pub active_break: Option<ActiveBreak>,
    pub pause_reason: Option<PauseReason>,
    was_idle_over_20s: bool,
    last_idle_sec: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickEvent {
    None,
    StartBreak,
    FinishBreak,
}

impl BreaksPlanner {
    pub fn new(settings: AppSettings) -> Self {
        let long_sec = settings.long_interval_sec;
        let mut planner = Self {
            settings,
            break_number: 0,
            next_kind: None,
            seconds_to_next: 0,
            seconds_to_long: long_sec,
            postpones_used: 0,
            active_break: None,
            pause_reason: None,
            was_idle_over_20s: false,
            last_idle_sec: 0,
        };
        planner.schedule_next();
        planner
    }

    pub fn update_settings(&mut self, settings: AppSettings) {
        self.settings = settings;
        self.reset();
    }

    pub fn reset(&mut self) {
        self.active_break = None;
        self.pause_reason = None;
        self.break_number = 0;
        self.postpones_used = 0;
        self.seconds_to_long = self.settings.long_interval_sec;
        self.schedule_next();
    }

    pub fn pause_manual(&mut self, duration_sec: Option<u64>) {
        self.active_break = None;
        self.pause_reason = Some(PauseReason::Manual {
            remaining_sec: duration_sec,
        });
        self.break_number = 0;
        self.postpones_used = 0;
        self.seconds_to_long = self.settings.long_interval_sec;
    }

    pub fn resume(&mut self) {
        self.pause_reason = None;
        self.seconds_to_long = self.settings.long_interval_sec;
        self.schedule_next();
    }

    pub fn is_paused(&self) -> bool {
        self.pause_reason.is_some()
    }

    pub fn skip_to(&mut self, kind: BreakKind, local_hour: u32) {
        self.pause_reason = None;
        self.postpones_used = 0;
        self.start_break(kind, local_hour);
    }

    pub fn postpone_active(&mut self) -> bool {
        let Some(active) = &self.active_break else {
            return false;
        };
        if !active.can_postpone {
            return false;
        }
        let kind = active.kind;
        self.active_break = None;
        self.postpones_used += 1;
        self.next_kind = Some(kind);
        self.seconds_to_next = self.settings.postpone_sec;
        if kind == BreakKind::Long {
            self.seconds_to_long = self.settings.postpone_sec;
        }
        true
    }

    pub fn finish_active(&mut self) {
        if let Some(active) = self.active_break.take() {
            if active.kind == BreakKind::Long {
                self.seconds_to_long = self.settings.long_interval_sec;
            }
            self.schedule_next();
        }
    }

    pub fn tick(&mut self, idle_sec: u64, local_hour: u32) -> TickEvent {
        if self.settings.natural_breaks
            && self.active_break.is_none()
            && !matches!(self.pause_reason, Some(PauseReason::Manual { .. }))
        {
            if !self.was_idle_over_20s && idle_sec > 20 {
                self.was_idle_over_20s = true;
            }
            if self.was_idle_over_20s && idle_sec < 20 {
                self.was_idle_over_20s = false;
                if self.last_idle_sec > self.settings.idle_reset_sec
                    && matches!(self.pause_reason, Some(PauseReason::Idle))
                {
                    self.resume();
                }
            }
            if self.was_idle_over_20s && idle_sec > self.settings.idle_reset_sec {
                self.pause_reason = Some(PauseReason::Idle);
                self.break_number = 0;
                self.seconds_to_long = self.settings.long_interval_sec;
            }
            self.last_idle_sec = idle_sec;
        }

        if let Some(PauseReason::Manual {
            remaining_sec: Some(rem),
        }) = self.pause_reason
        {
            if rem <= 1 {
                self.resume();
            } else {
                self.pause_reason = Some(PauseReason::Manual {
                    remaining_sec: Some(rem - 1),
                });
            }
            return TickEvent::None;
        }

        if self.pause_reason.is_some() {
            return TickEvent::None;
        }

        if let Some(active) = self.active_break.as_mut() {
            if active.remaining_sec <= 1 {
                self.finish_active();
                return TickEvent::FinishBreak;
            }
            active.remaining_sec -= 1;
            return TickEvent::None;
        }

        if self.settings.long_enabled && self.seconds_to_long > 0 {
            self.seconds_to_long -= 1;
        }

        let Some(kind) = self.next_kind else {
            return TickEvent::None;
        };

        if self.seconds_to_next <= 1 {
            self.start_break(kind, local_hour);
            return TickEvent::StartBreak;
        }
        self.seconds_to_next -= 1;
        TickEvent::None
    }

    fn start_break(&mut self, kind: BreakKind, local_hour: u32) {
        let (title, text, color) = pick_idea_and_color(kind, &self.settings, local_hour);
        let (duration_sec, strict) = match kind {
            BreakKind::Mini => (
                self.settings.microbreak_duration_sec,
                self.settings.microbreak_strict,
            ),
            BreakKind::Regular => (
                self.settings.regular_duration_sec,
                self.settings.regular_strict,
            ),
            BreakKind::Long => (self.settings.long_duration_sec, self.settings.long_strict),
        };
        self.active_break = Some(ActiveBreak {
            kind,
            title,
            text,
            color,
            opacity: self.settings.opacity,
            duration_sec,
            remaining_sec: duration_sec,
            strict,
            can_postpone: self.postpones_used < self.settings.postpone_limit,
        });
    }

    fn schedule_next(&mut self) {
        self.postpones_used = 0;
        let s = &self.settings;
        let interval = s.microbreak_interval_sec;
        let cycle = s.regular_every_n_microbreaks + 1;

        let (mut kind, mut delay) = match (s.microbreak_enabled, s.regular_enabled) {
            (true, false) => (Some(BreakKind::Mini), interval),
            (false, true) => (Some(BreakKind::Regular), interval * u64::from(cycle)),
            (true, true) => {
                self.break_number += 1;
                if self.break_number % cycle == 0 {
                    (Some(BreakKind::Regular), interval)
                } else {
                    (Some(BreakKind::Mini), interval)
                }
            }
            (false, false) => (None, u64::MAX),
        };

        if s.long_enabled && self.seconds_to_long <= delay {
            kind = Some(BreakKind::Long);
            delay = self.seconds_to_long;
        }

        self.next_kind = kind;
        self.seconds_to_next = if kind.is_some() { delay } else { 0 };
    }

    pub fn time_to_next_breaks(&self) -> NextBreaks {
        if self.pause_reason.is_some() || self.active_break.is_some() || self.next_kind.is_none() {
            return NextBreaks {
                mini: None,
                regular: None,
                long: None,
            };
        }

        let s = &self.settings;
        let next_kind = self.next_kind.unwrap();
        let next_sec = self.seconds_to_next;
        let cycle = u64::from(s.regular_every_n_microbreaks + 1);

        let long = if s.long_enabled {
            Some(self.seconds_to_long)
        } else {
            None
        };

        let mini = if s.microbreak_enabled {
            match next_kind {
                BreakKind::Mini => Some(next_sec),
                BreakKind::Regular => {
                    Some(next_sec + s.regular_duration_sec + s.microbreak_interval_sec)
                }
                BreakKind::Long => Some(next_sec + s.long_duration_sec + s.microbreak_interval_sec),
            }
        } else {
            None
        };

        let regular = if s.regular_enabled {
            match next_kind {
                BreakKind::Regular => Some(next_sec),
                BreakKind::Mini => {
                    let rem_cycles = cycle - u64::from(self.break_number) % cycle;
                    Some(
                        next_sec
                            + rem_cycles * (s.microbreak_duration_sec + s.microbreak_interval_sec),
                    )
                }
                BreakKind::Long => {
                    let after_long = if s.microbreak_enabled {
                        cycle * (s.microbreak_interval_sec + s.microbreak_duration_sec)
                            - s.microbreak_duration_sec
                    } else {
                        cycle * s.microbreak_interval_sec
                    };
                    Some(next_sec + s.long_duration_sec + after_long)
                }
            }
        } else {
            None
        };

        NextBreaks {
            mini,
            regular,
            long,
        }
    }

    pub fn tray_title(&self) -> String {
        let next = self.time_to_next_breaks();
        [next.mini, next.regular, next.long]
            .into_iter()
            .flatten()
            .map(format_compact_duration)
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn tray_lines(&self) -> Vec<String> {
        if self.active_break.is_some() {
            return vec!["Break in progress".into()];
        }
        if let Some(reason) = self.pause_reason {
            return vec![match reason {
                PauseReason::Manual {
                    remaining_sec: Some(sec),
                } => format!("Paused - resuming in {}", format_compact_duration(sec)),
                PauseReason::Manual {
                    remaining_sec: None,
                } => "Paused indefinitely".into(),
                PauseReason::Idle => "Paused - idle".into(),
            }];
        }

        let next = self.time_to_next_breaks();
        let mut lines = Vec::new();
        if let Some(sec) = next.mini {
            lines.push(format!("Next Mini break in {}", format_compact_duration(sec)));
        }
        if let Some(sec) = next.regular {
            lines.push(format!(
                "Next Regular break in {}",
                format_compact_duration(sec)
            ));
        }
        if let Some(sec) = next.long {
            lines.push(format!("Next Long break in {}", format_compact_duration(sec)));
        }
        lines
    }
}

pub fn format_compact_duration(sec: u64) -> String {
    let total_minutes = sec.div_ceil(60);
    if total_minutes == 0 {
        return "<1m".into();
    }
    if total_minutes < 60 {
        return format!("{total_minutes}m");
    }
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    if minutes > 0 {
        format!("{hours}h{minutes}m")
    } else {
        format!("{hours}h")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_title_shows_all_three_breaks_without_pipes() {
        let planner = BreaksPlanner::new(AppSettings::default());
        assert_eq!(planner.tray_title(), "10m 31m 3h");
    }

    #[test]
    fn active_user_with_zero_idle_does_not_pause() {
        let mut planner = BreaksPlanner::new(AppSettings::default());
        for _ in 0..10 {
            planner.tick(0, 14);
        }
        assert!(!planner.is_paused());
        assert_eq!(planner.seconds_to_next, 590);
    }

    #[test]
    fn sleep_override_applies_color_to_active_break() {
        let mut planner = BreaksPlanner::new(AppSettings::default());
        planner.skip_to(BreakKind::Mini, 18);
        assert_eq!(planner.active_break.as_ref().unwrap().color, "#C26A1B");
        planner.finish_active();

        planner.skip_to(BreakKind::Regular, 20);
        assert_eq!(planner.active_break.as_ref().unwrap().color, "#A63434");
    }
}
