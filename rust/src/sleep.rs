use crate::planner::BreakKind;
use crate::settings::AppSettings;
use rand::seq::SliceRandom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SleepMode {
    PrepareSleep,
    GoSleep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SleepOverride {
    pub mode: SleepMode,
    pub color: String,
}

pub fn get_sleep_override(settings: &AppSettings, local_hour: u32) -> Option<SleepOverride> {
    if local_hour >= settings.go_sleep_hour {
        Some(SleepOverride {
            mode: SleepMode::GoSleep,
            color: settings.go_sleep_color.clone(),
        })
    } else if local_hour >= settings.prepare_sleep_hour {
        Some(SleepOverride {
            mode: SleepMode::PrepareSleep,
            color: settings.prepare_sleep_color.clone(),
        })
    } else {
        None
    }
}

const MINI_IDEAS: &[(&str, &str)] = &[
    ("Mini break", "Go grab a glass of water."),
    ("Mini break", "Close your eyes and take a few deep breaths."),
    ("Mini break", "Stand from your chair and stretch your arms and legs."),
    ("Mini break", "Refocus your eyes on an object at least 20 meters away."),
    ("Mini break", "Slowly turn your head side to side and relax your shoulders."),
    ("Mini break", "Check your sitting posture and unclench your jaw."),
];

const REGULAR_IDEAS: &[(&str, &str)] = &[
    ("Step away", "Step away from the computer for a few minutes and let your mind wander."),
    ("Move", "Take a short walk around the room to get your circulation moving."),
    ("Blink & rest", "Give your eyes a break from the screen and look out a window."),
    ("Stretch", "Stretch your back, neck, and wrists gently before returning to work."),
    ("Hydrate", "Refill your water glass and take a few slow, deep breaths."),
];

const LONG_IDEAS: &[(&str, &str)] = &[
    ("Long break", "Step away from your computer for a longer rest."),
    ("Recharge", "Take a full break away from screens — eat, walk, or rest your eyes."),
];

const PREPARE_SLEEP_IDEAS: &[(&str, &str)] = &[
    ("Wind down", "Evening is here. Dim your screen brightness and enable night light to ease your eyes toward rest."),
    ("Slow the pace", "Wrap up open threads and note down what can wait until tomorrow so your mind can let go."),
    ("Step away", "Take a few minutes away from screens. Stretch gently and let your breathing slow down."),
    ("Prepare for rest", "Avoid starting new heavy tasks now. Finish what you are in the middle of and start shutting down."),
    ("Rest your eyes", "Look away from the monitor, soften your gaze, and give your eyes a quiet break from artificial light."),
    ("Hydrate lightly", "Sip a little water or herbal tea and check in with how tired your body feels right now."),
];

const GO_SLEEP_IDEAS: &[(&str, &str)] = &[
    ("Time for sleep", "It is late. Save your work, close the computer, and give yourself a full night of rest."),
    ("Shut down for the night", "Nothing left on the screen is worth your sleep. Everything else can wait until morning."),
    ("Let tomorrow handle it", "Write a quick note if you need to remember something, then power down and head to bed."),
    ("Protect your rest", "Staying up later costs more energy than it saves. Step away from the desk and go to sleep."),
    ("Close the day", "Your body and mind need sleep to recover. Turn off the screen and wind down in a dark, quiet room."),
];

pub fn pick_idea_and_color(
    kind: BreakKind,
    settings: &AppSettings,
    local_hour: u32,
) -> (String, String, String) {
    let mut rng = rand::thread_rng();
    if let Some(ov) = get_sleep_override(settings, local_hour) {
        let pool = match ov.mode {
            SleepMode::PrepareSleep => PREPARE_SLEEP_IDEAS,
            SleepMode::GoSleep => GO_SLEEP_IDEAS,
        };
        let (title, text) = pool.choose(&mut rng).copied().unwrap_or(("Rest", "Take a break."));
        return (title.into(), text.into(), ov.color);
    }

    let pool = match kind {
        BreakKind::Mini => MINI_IDEAS,
        BreakKind::Regular => REGULAR_IDEAS,
        BreakKind::Long => LONG_IDEAS,
    };
    let (title, text) = pool.choose(&mut rng).copied().unwrap_or(("Break", "Take a break."));
    (title.into(), text.into(), settings.main_color.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_override_boundaries() {
        let s = AppSettings::default();
        assert_eq!(get_sleep_override(&s, 9), None);
        assert_eq!(get_sleep_override(&s, 17), None);
        assert_eq!(
            get_sleep_override(&s, 18),
            Some(SleepOverride {
                mode: SleepMode::PrepareSleep,
                color: "#C26A1B".into()
            })
        );
        assert_eq!(
            get_sleep_override(&s, 19),
            Some(SleepOverride {
                mode: SleepMode::PrepareSleep,
                color: "#C26A1B".into()
            })
        );
        assert_eq!(
            get_sleep_override(&s, 20),
            Some(SleepOverride {
                mode: SleepMode::GoSleep,
                color: "#A63434".into()
            })
        );
        assert_eq!(
            get_sleep_override(&s, 23),
            Some(SleepOverride {
                mode: SleepMode::GoSleep,
                color: "#A63434".into()
            })
        );
    }
}
