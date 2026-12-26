//! Works out where a note goes, in physical pixels. No window calls here.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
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

/// Keeps a saved position when the note can still be reached there. Otherwise
/// uses the top right of the main screen, which comes first in `screens`.
pub fn place(
    saved: Option<(i32, i32)>,
    size: (f64, f64),
    screens: &[Screen],
    others: &[(i32, i32)],
) -> (i32, i32) {
    if let Some(at) = saved {
        if screens.is_empty() || screens.iter().any(|s| reachable(at, size, s)) {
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

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Screen = Screen {
        x: 0,
        y: 0,
        width: 1920,
        height: 1040,
        scale: 1.0,
    };
    const LEFT: Screen = Screen {
        x: -2560,
        y: 0,
        width: 2560,
        height: 1400,
        scale: 1.5,
    };
    const SIZE: (f64, f64) = (280.0, 300.0);

    #[test]
    fn the_first_note_goes_top_right() {
        assert_eq!(place(None, SIZE, &[MAIN, LEFT], &[]), (1616, 24));
    }

    #[test]
    fn a_position_on_a_second_screen_is_kept() {
        let at = Some((-2000, 300));
        assert_eq!(place(at, SIZE, &[MAIN, LEFT], &[]), (-2000, 300));
    }

    #[test]
    fn a_note_on_an_unplugged_screen_moves_to_the_main_one() {
        assert_eq!(place(Some((-2000, 300)), SIZE, &[MAIN], &[]), (1616, 24));
    }

    #[test]
    fn a_note_whose_top_is_off_the_screen_is_brought_back() {
        assert_eq!(place(Some((100, -200)), SIZE, &[MAIN], &[]), (1616, 24));
        assert_eq!(place(Some((100, 1035)), SIZE, &[MAIN], &[]), (1616, 24));
    }

    #[test]
    fn new_notes_do_not_land_on_each_other() {
        let first = place(None, SIZE, &[MAIN], &[]);
        let second = place(None, SIZE, &[MAIN], &[first]);
        assert_eq!(second, (1584, 56));
    }

    #[test]
    fn no_screens_still_gives_an_answer() {
        assert_eq!(place(Some((5, 6)), SIZE, &[], &[]), (5, 6));
        assert_eq!(place(None, SIZE, &[], &[]), (0, 0));
    }
}
