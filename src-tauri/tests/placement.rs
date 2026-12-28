use dropdock_lib::platform::placement::{Screen, place};

const SIZE: (f64, f64) = (320.0, 420.0);

const fn screen(x: i32, width: i32, height: i32, scale: f64) -> Screen {
    Screen {
        x,
        y: 0,
        width,
        height,
        scale,
    }
}

#[test]
fn first_run_uses_the_bottom_right_at_every_scale() {
    for (scale, expected) in [(1.0, (1576, 596)), (1.5, (1404, 374)), (2.0, (1232, 152))] {
        let screens = [screen(0, 1920, 1040, scale)];
        assert_eq!(place(None, SIZE, &screens), Some(expected), "scale {scale}");
    }
}

#[test]
fn a_visible_position_is_kept_even_on_a_monitor_to_the_left() {
    let screens = [screen(0, 1920, 1040, 1.0), screen(-1920, 1920, 1040, 1.0)];
    assert_eq!(place(Some((100, 100)), SIZE, &screens), Some((100, 100)));
    assert_eq!(place(Some((-1500, 50)), SIZE, &screens), Some((-1500, 50)));
}

#[test]
fn a_position_on_a_disconnected_monitor_falls_back() {
    let screens = [screen(0, 1920, 1040, 1.0)];
    assert_eq!(place(Some((3000, 100)), SIZE, &screens), Some((1576, 596)));
    assert_eq!(
        place(Some((-32000, -32000)), SIZE, &screens),
        Some((1576, 596))
    );
}

#[test]
fn a_partly_hidden_window_is_moved_into_view() {
    let screens = [screen(0, 1920, 1040, 1.0)];
    assert_eq!(place(Some((1800, 900)), SIZE, &screens), Some((1600, 620)));
}

#[test]
fn the_title_bar_stays_reachable_on_a_tiny_screen() {
    assert_eq!(place(None, SIZE, &[screen(0, 300, 300, 1.0)]), Some((0, 0)));
    assert_eq!(place(None, SIZE, &[]), None);
}
