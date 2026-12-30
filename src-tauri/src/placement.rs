//! Works out where a note goes, in physical pixels. No window calls here.

use crate::notes::{Frame, OnScreen, Spot};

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

impl Screen {
    pub fn area(&self) -> Rect {
        (self.x, self.y, self.width, self.height)
    }
}

const MARGIN: f64 = 24.0;
/// The space between two labels in a column.
const GAP: f64 = 8.0;
const STEP: f64 = 32.0;
/// How much of the top of a note must be on a screen for it to be reachable.
const GRAB_WIDTH: f64 = 60.0;
const GRAB_HEIGHT: f64 = 24.0;

/// The place a person gave this note, if its screen is there now. Positions are measured
/// from the main screen, so they all shift when another screen becomes the main one.
pub fn home(frame: &Frame, screens: &[Screen]) -> Option<(i32, i32)> {
    let size = (frame.width, frame.height);
    own_place(frame, screens).filter(|at| can_reach(*at, size, screens))
}

/// The same, but also when nobody can reach the note there with the display scale of now.
pub fn own_place(frame: &Frame, screens: &[Screen]) -> Option<(i32, i32)> {
    let at = frame.position?;
    Some(match &frame.screen {
        None => at,
        Some(was) => shifted(at, was, &same_screen(was, screens)?.whole),
    })
}

fn shifted(at: (i32, i32), was: &OnScreen, now: &OnScreen) -> (i32, i32) {
    (at.0 + now.x - was.x, at.1 + now.y - was.y)
}

/// Names can change when a screen is plugged in again, but then it is still the same size
/// and in the same place.
fn same_screen<'a>(was: &OnScreen, screens: &'a [Screen]) -> Option<&'a Screen> {
    let place = |s: &OnScreen| (s.x, s.y, s.width, s.height);
    let mut all = screens.iter();
    all.clone()
        .find(|s| s.whole.id == was.id)
        .or_else(|| all.find(|s| place(&s.whole) == place(was)))
}

/// Whether a note is on another screen than its own, although it could be at home.
pub fn was_sent_away(frame: &Frame, now: &OnScreen, screens: &[Screen]) -> bool {
    let own = frame.screen.as_ref();
    home(frame, screens).is_some()
        && own
            .and_then(|was| same_screen(was, screens))
            .is_some_and(|own| own.whole != *now)
}

/// How far the window of a note reaches past what people can see of it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Border {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Border {
    /// The size of the window around something of this size.
    pub fn around(self, (width, height): (i32, i32)) -> (i32, i32) {
        (
            width + self.left + self.right,
            height + self.top + self.bottom,
        )
    }
}

/// The place nearest to `frame` where something of this size, in logical pixels, can be seen
/// completely.
pub fn nearby(frame: &Frame, size: (f64, f64), border: Border, screens: &[Screen]) -> Spot {
    let at = frame.position.unwrap_or_default();
    let was = frame.screen.as_ref();
    let px = |v: f64, scale: f64| (v * scale).round() as i32;
    let inside = |at, scale, area| {
        let size = border.around((px(size.0, scale), px(size.1, scale)));
        within(at, size, with_border(area, border))
    };
    if let Some((was, now)) = was.and_then(|was| Some((was, same_screen(was, screens)?))) {
        let at = inside(shifted(at, was, &now.whole), now.scale, now.area());
        return (at, Some(now.whole.clone()));
    }
    // Its screen is unplugged. This is for when it is back.
    if let Some(was) = was {
        let scale = screens.first().map_or(1.0, |s| s.scale);
        let at = inside(at, scale, (was.x, was.y, was.width, was.height));
        return (at, Some(was.clone()));
    }
    let on = |s: &&Screen| within(at, (1, 1), s.area()) == at;
    match screens.iter().find(on).or(screens.first()) {
        Some(s) => (inside(at, s.scale, s.area()), Some(s.whole.clone())),
        None => (at, None),
    }
}

fn with_border((x, y, width, height): Rect, border: Border) -> Rect {
    let (width, height) = border.around((width, height));
    (x - border.left, y - border.top, width, height)
}

fn within(at: (i32, i32), size: (i32, i32), area: Rect) -> (i32, i32) {
    let along = |at: i32, size: i32, from: i32, length: i32| at.min(from + length - size).max(from);
    (
        along(at.0, size.0, area.0, area.2),
        along(at.1, size.1, area.1, area.3),
    )
}

/// Places for labels, one below the other along the right side of a screen, and in a next
/// column on the left when it is full. Leaves out places where something in `taken` is.
pub fn columns(
    s: &Screen,
    size: (f64, f64),
    border: Border,
    taken: &[(i32, i32)],
    count: usize,
) -> Vec<(i32, i32)> {
    let px = |v: f64| (v * s.scale).round() as i32;
    let (width, height, gap) = (px(size.0), px(size.1), px(GAP));
    let (right, top) = (
        s.x + s.width - px(MARGIN) - width - border.left,
        s.y + px(MARGIN) - border.top,
    );
    let in_one = ((s.height - 2 * px(MARGIN) + gap) / (height + gap)).max(1) as usize;
    let is_free = |at: &(i32, i32)| {
        taken
            .iter()
            .all(|t| (t.0 - at.0).abs() >= width + gap || (t.1 - at.1).abs() >= height + gap)
    };
    (0..)
        .map(|n| {
            let (across, down) = ((n / in_one) as i32, (n % in_one) as i32);
            let left = (right - across * (width + gap)).max(s.x);
            (left, top + down * (height + gap))
        })
        // More than fit on the screen can only lie on top of each other.
        .filter(|at| is_free(at) || at.0 == s.x)
        .take(count)
        .collect()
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

    const NOTE: (f64, f64) = (280.0, 300.0);
    const LABEL: (f64, f64) = (200.0, 36.0);
    const BORDER: Border = Border {
        left: 7,
        top: 1,
        right: 7,
        bottom: 7,
    };

    #[test]
    fn something_that_can_be_seen_completely_stays_where_it_is() {
        let frame = on(&main(), (300, 200));
        let spot = nearby(&frame, NOTE, BORDER, &[main(), left()]);
        assert_eq!(spot, ((300, 200), Some(main().whole)));
        // Dragged against the side. Only the invisible border is outside.
        let frame = on(&main(), (-7, 200));
        assert_eq!(nearby(&frame, NOTE, BORDER, &[main()]).0, (-7, 200));
    }

    #[test]
    fn a_place_that_a_bigger_scale_puts_out_of_reach_is_still_its_own() {
        let mut bigger = main();
        bigger.scale = 1.5;
        let low = on(&main(), (1700, 1010));
        assert_eq!(home(&low, &[main()]), Some((1700, 1010)));
        assert_eq!(home(&low, &[bigger.clone()]), None);
        assert_eq!(own_place(&low, &[bigger]), Some((1700, 1010)));
    }

    #[test]
    fn a_note_that_opens_at_an_edge_moves_inward_until_all_of_it_can_be_seen() {
        let corner = on(&main(), (1700, 1000));
        let (at, _) = nearby(&corner, NOTE, BORDER, &[main()]);
        // What people see ends at the side of the screen and at the taskbar.
        assert_eq!((at.0 + 7 + 280, at.1 + 1 + 300), (1920, 1040));
        // At the scale of its own screen.
        let (at, screen) = nearby(
            &on(&left(), (-100, 100)),
            NOTE,
            Border::default(),
            &[main(), left()],
        );
        assert_eq!((at.0 + 420, screen), (0, Some(left().whole)));
    }

    #[test]
    fn a_place_on_an_unplugged_screen_is_worked_out_for_when_it_is_back() {
        let (at, screen) = nearby(
            &on(&left(), (-100, 100)),
            NOTE,
            Border::default(),
            &[main()],
        );
        assert!(at.0 < -100 && at.0 > -500, "{at:?}");
        assert_eq!(screen, Some(left().whole));
    }

    #[test]
    fn labels_line_up_along_the_right_and_then_in_a_next_column() {
        let all = columns(&main(), LABEL, BORDER, &[], 30);
        assert_eq!(all[0], (1920 - 24 - 200 - 7, 24 - 1));
        assert_eq!(all[1], (all[0].0, 23 + 44));
        let first = all.iter().take_while(|at| at.0 == all[0].0).count();
        assert!(all[first - 1].1 + 1 + 36 <= 1040 && first < 30);
        assert_eq!(all[first], (all[0].0 - 208, 23));
    }

    #[test]
    fn labels_leave_out_the_place_of_a_label_that_stays() {
        let (x, _) = columns(&main(), LABEL, BORDER, &[], 1)[0];
        let ys = |taken| {
            let all = columns(&main(), LABEL, BORDER, &[taken], 2);
            all.iter().map(|at| at.1).collect::<Vec<_>>()
        };
        assert_eq!(ys((x, 60)), [111, 155]);
        assert_eq!(ys((300, 60)), [23, 67]);
    }

    #[test]
    fn more_labels_than_fit_still_all_get_a_place() {
        let small = screen("small", 0, (400, 200), 1.0);
        let all = columns(&small, LABEL, BORDER, &[], 20);
        assert_eq!(all.len(), 20);
        assert!(all.iter().all(|at| at.0 >= 0 && at.1 + 36 <= 160));
    }
}
