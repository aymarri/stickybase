//! Works out where a note goes, in physical pixels. No window calls here.

use crate::notes::{Frame, OnScreen};

/// A screen that is there now.
#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub whole: OnScreen,
    // The part that the taskbar does not cover.
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
}

const MARGIN: f64 = 24.0;
const STEP: f64 = 32.0;
/// How much of the top of a note must be on a screen for it to be reachable.
const GRAB_WIDTH: f64 = 60.0;
const GRAB_HEIGHT: f64 = 24.0;

/// The place a person gave this note, if its screen is there now. Positions are measured
/// from the main screen, so they all shift when another screen becomes the main one.
pub fn home(frame: &Frame, screens: &[Screen]) -> Option<(i32, i32)> {
    let at = frame.position?;
    let size = (frame.width, frame.height);
    let to = match &frame.screen {
        None => at,
        Some(was) => {
            let now = same_screen(was, screens)?;
            (at.0 + now.x - was.x, at.1 + now.y - was.y)
        }
    };
    can_reach(to, size, screens).then_some(to)
}

/// Names can change when a screen is plugged in again, but then it is still the same size
/// and in the same place.
fn same_screen<'a>(was: &OnScreen, screens: &'a [Screen]) -> Option<&'a OnScreen> {
    let mut all = screens.iter().map(|s| &s.whole);
    let same_place =
        |s: &&OnScreen| (s.x, s.y, s.width, s.height) == (was.x, was.y, was.width, was.height);
    all.clone()
        .find(|s| s.id == was.id)
        .or_else(|| all.find(same_place))
}

/// Whether a note is on another screen than its own, although it could be at home.
pub fn was_sent_away(frame: &Frame, now: &OnScreen, screens: &[Screen]) -> bool {
    let own = frame.screen.as_ref();
    home(frame, screens).is_some()
        && own
            .and_then(|was| same_screen(was, screens))
            .is_some_and(|own| own != now)
}

pub fn can_reach(at: (i32, i32), size: (f64, f64), screens: &[Screen]) -> bool {
    screens.iter().any(|s| reachable(at, size, s))
}

/// Keeps a saved position when the note can still be reached there. Otherwise
/// uses the top right of the main screen, which comes first in `screens`.
pub fn place(
    saved: Option<(i32, i32)>,
    size: (f64, f64),
    screens: &[Screen],
    others: &[(i32, i32)],
) -> (i32, i32) {
    if let Some(at) = saved {
        if screens.is_empty() || can_reach(at, size, screens) {
            return at;
        }
    }
    let Some(main) = screens.first() else {
        return (0, 0);
    };
    let px = |v: f64| (v * main.scale).round() as i32;
    let start = (
        (main.x + main.width - px(size.0 + MARGIN)).max(main.x),
        main.y + px(MARGIN),
    );
    // Step down and left so that new notes do not hide each other.
    (0..20)
        .map(|n| (start.0 - n * px(STEP), start.1 + n * px(STEP)))
        .take_while(|at| reachable(*at, size, main))
        .find(|at| {
            others
                .iter()
                .all(|o| (o.0 - at.0).abs() >= px(STEP) / 2 || (o.1 - at.1).abs() >= px(STEP) / 2)
        })
        .unwrap_or(start)
}

fn reachable((x, y): (i32, i32), (width, _): (f64, f64), s: &Screen) -> bool {
    let px = |v: f64| (v * s.scale).round() as i32;
    let visible = (x + px(width)).min(s.x + s.width) - x.max(s.x);
    visible >= px(GRAB_WIDTH) && y >= s.y && y + px(GRAB_HEIGHT) <= s.y + s.height
}

/// Left, top, width and height in physical pixels.
pub type Rect = (i32, i32, i32, i32);

/// Where a note goes when a new display scale has changed its size. It keeps its distance
/// from the nearest edges, so a note at the right does not grow off the screen.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn after_scaling(before: Rect, size: (i32, i32), area: Rect) -> (i32, i32) {
    let along = |start: i32, old: i32, new: i32, from: i32, length: i32| {
        let (gap_before, gap_after) = (start - from, from + length - start - old);
        let at = if gap_after < gap_before {
            start + old - new
        } else {
            start
        };
        // A note that was partly off the screen may stay that way, but no further.
        at.min(from + length - new - gap_after.min(0))
            .max(from + gap_before.min(0))
    };
    (
        along(before.0, before.2, size.0, area.0, area.2),
        along(before.1, before.3, size.1, area.1, area.3),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(id: &str, x: i32, (width, height): (i32, i32), scale: f64) -> Screen {
        let whole = OnScreen {
            id: id.into(),
            x,
            y: 0,
            width,
            height,
        };
        // The taskbar is 40 pixels high.
        Screen {
            whole,
            x,
            y: 0,
            width,
            height: height - 40,
            scale,
        }
    }
    fn main() -> Screen {
        screen("main", 0, (1920, 1080), 1.0)
    }
    fn left() -> Screen {
        screen("left", -2560, (2560, 1440), 1.5)
    }
    fn on(screen: &Screen, at: (i32, i32)) -> Frame {
        Frame {
            position: Some(at),
            screen: Some(screen.whole.clone()),
            ..Frame::default()
        }
    }
    const SIZE: (f64, f64) = (280.0, 300.0);

    #[test]
    fn the_first_note_goes_top_right() {
        assert_eq!(place(None, SIZE, &[main(), left()], &[]), (1616, 24));
    }

    #[test]
    fn a_position_on_a_second_screen_is_kept() {
        let at = Some((-2000, 300));
        assert_eq!(place(at, SIZE, &[main(), left()], &[]), (-2000, 300));
    }

    #[test]
    fn a_note_on_an_unplugged_screen_moves_to_the_main_one() {
        assert_eq!(place(Some((-2000, 300)), SIZE, &[main()], &[]), (1616, 24));
    }

    #[test]
    fn a_note_whose_top_is_off_the_screen_is_brought_back() {
        assert_eq!(place(Some((100, -200)), SIZE, &[main()], &[]), (1616, 24));
        assert_eq!(place(Some((100, 1035)), SIZE, &[main()], &[]), (1616, 24));
    }

    #[test]
    fn new_notes_do_not_land_on_each_other() {
        let first = place(None, SIZE, &[main()], &[]);
        let second = place(None, SIZE, &[main()], &[first]);
        assert_eq!(second, (1584, 56));
    }

    #[test]
    fn no_screens_still_gives_an_answer() {
        assert_eq!(place(Some((5, 6)), SIZE, &[], &[]), (5, 6));
        assert_eq!(place(None, SIZE, &[], &[]), (0, 0));
    }

    #[test]
    fn a_note_that_grows_keeps_its_distance_from_the_nearest_edges() {
        let area = (0, 0, 1920, 1040);
        let small = (1616, 24, 280, 300);
        let at = after_scaling(small, (420, 450), area);
        assert_eq!(at, (1476, 24));
        // And returns to the same place when the scale is set back.
        let back = after_scaling((at.0, at.1, 420, 450), (280, 300), area);
        assert_eq!(back, (1616, 24));
        assert_eq!(
            after_scaling((24, 700, 280, 300), (420, 450), area),
            (24, 550)
        );
    }

    #[test]
    fn a_note_that_grows_stays_on_the_screen() {
        let area = (0, 0, 1000, 700);
        // In the middle, with too little room on either side.
        let (x, y) = after_scaling((300, 200, 390, 300), (780, 600), area);
        assert!(x >= 0 && x + 780 <= 1000 && y >= 0 && y + 600 <= 700);
        // Taller than the screen: the top stays reachable.
        assert_eq!(after_scaling((300, 200, 280, 400), (560, 800), area).1, 0);
        // Seven pixels of invisible border may stay outside.
        assert_eq!(after_scaling((-7, 0, 280, 300), (350, 375), area), (-7, 0));
    }

    #[test]
    fn a_note_belongs_on_its_own_screen_only_while_that_is_there() {
        let frame = on(&left(), (-2000, 300));
        assert_eq!(home(&frame, &[main(), left()]), Some((-2000, 300)));
        assert_eq!(home(&frame, &[main()]), None);
        assert_eq!(home(&frame, &[]), None);
        // Also when the same place happens to be on the screen that is left.
        let only = screen("left", 0, (2560, 1440), 1.0);
        assert_eq!(home(&on(&only, (100, 100)), &[main()]), None);
    }

    #[test]
    fn a_note_stays_on_its_screen_when_another_one_becomes_the_main_one() {
        let frame = on(&left(), (-2000, 300));
        let swapped = [
            screen("left", 0, (2560, 1440), 1.5),
            screen("main", 2560, (1920, 1080), 1.0),
        ];
        assert_eq!(home(&frame, &swapped), Some((560, 300)));
        assert_eq!(home(&on(&main(), (1616, 24)), &swapped), Some((4176, 24)));
    }

    #[test]
    fn a_screen_that_comes_back_under_another_name_is_recognised() {
        let renamed = screen("other", -2560, (2560, 1440), 1.5);
        let frame = on(&left(), (-2000, 300));
        assert_eq!(home(&frame, &[main(), renamed]), Some((-2000, 300)));
    }

    #[test]
    fn a_note_on_another_screen_was_sent_there_only_if_its_own_is_still_there() {
        let note = on(&left(), (-1000, 100));
        let (here, there) = (main().whole, left().whole);
        assert!(was_sent_away(&note, &here, &[main(), left()]));
        assert!(!was_sent_away(&note, &there, &[main(), left()]));
        // Unplugged, so the app or Windows moved it.
        assert!(!was_sent_away(&note, &here, &[main()]));
    }

    #[test]
    fn a_lower_resolution_does_not_change_where_a_note_belongs() {
        let small = screen("main", 0, (1024, 768), 1.0);
        let far = on(&main(), (1500, 300));
        assert_eq!(home(&far, std::slice::from_ref(&small)), None);
        assert_eq!(home(&far, &[main()]), Some((1500, 300)));
        assert_eq!(home(&on(&main(), (300, 200)), &[small]), Some((300, 200)));
    }

    #[test]
    fn a_note_from_before_screens_were_saved_keeps_its_position() {
        let frame = Frame {
            position: Some((-2000, 300)),
            ..Frame::default()
        };
        assert_eq!(home(&frame, &[main(), left()]), Some((-2000, 300)));
        assert_eq!(home(&frame, &[main()]), None);
    }
}
