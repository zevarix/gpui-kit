// Insert inside scroll_bounce.rs's existing wheel_lifecycle test module.
// This covers page-body and unclaimed window-space releases around one
// ordinary nested hierarchy, without a custom stopper or window switch.

fn exercise_terminal_over_the_page(
    cx: &mut TestAppContext,
    terminal: TouchPhase,
    visible_edge: bool,
    unclaimed_terminal: bool,
) {
    let (areas, cx) = nested(cx, true);
    paint(cx);
    let bottom = -areas.inner.max_offset().y;
    assert!(bottom < px(-20.));
    assert!(areas.outer.max_offset().y > px(10.));
    areas.inner.set_offset(point(px(0.), bottom + px(20.)));
    paint(cx);
    let outer_origin = areas.outer.bounds().origin.y;
    let inner_origin = areas.inner.bounds().origin.y;
    let inner = point(px(50.), areas.inner.bounds().center().y);
    let release = point(
        px(50.),
        if unclaimed_terminal {
            areas.outer.bounds().bottom() + px(20.)
        } else {
            outer_origin + px(20.)
        },
    );
    let viewport_size = cx.update(|window, _| window.viewport_size());
    let window_bounds = gpui::Bounds::new(point(px(0.), px(0.)), viewport_size);
    assert!(window_bounds.contains(&release), "the terminal is inside the test window");
    assert!(areas.inner.bounds().contains(&inner));
    assert!(areas.outer.bounds().contains(&inner));
    assert_eq!(
        areas.outer.bounds().contains(&release),
        !unclaimed_terminal,
        "the terminal either hits page body or misses every scroll viewport"
    );
    assert!(
        !areas.inner.bounds().contains(&release),
        "the terminal must miss the acquired inner viewport"
    );
    assert_eq!(areas.outer.offset().y, px(0.));
    assert_eq!(areas.inner.offset().y, bottom + px(20.));

    let start_delta = if visible_edge { -30. } else { -20. };
    packets(cx, inner.y.as_f32(), &[(start_delta, TouchPhase::Started)]);
    paint(cx);
    assert_eq!(areas.outer.offset().y, px(0.));
    assert_eq!(areas.inner.offset().y, bottom);
    assert_eq!(areas.outer.bounds().origin.y, outer_origin);
    if visible_edge {
        assert!(areas.inner.bounds().origin.y < inner_origin);
    } else {
        assert_eq!(areas.inner.bounds().origin.y, inner_origin);
    }

    packets(cx, release.y.as_f32(), &[(0., terminal)]);
    paint(cx);
    assert_eq!(areas.outer.offset().y, px(0.), "a zero terminal moves no content");
    assert_eq!(areas.inner.offset().y, bottom);
    if visible_edge {
        // No later input: the old owner's notified prepaint must release it.
        settle(cx);
        assert_eq!(areas.outer.offset().y, px(0.));
        assert_eq!(areas.inner.offset().y, bottom);
        assert_eq!(areas.outer.bounds().origin.y, outer_origin);
        assert_eq!(
            areas.inner.bounds().origin.y,
            inner_origin,
            "a terminal outside its viewport must release the old visible edge"
        );
    } else {
        cx.executor().advance_clock(Duration::from_millis(300));
        paint(cx);
        packets(cx, inner.y.as_f32(), &[(-10., TouchPhase::Moved)]);
        paint(cx);
        assert_eq!(
            areas.outer.offset().y,
            px(-10.),
            "a released inner drag must yield a fresh outward wheel to its parent"
        );
        assert_eq!(areas.inner.offset().y, bottom);
        assert_eq!(areas.outer.bounds().origin.y, outer_origin);
        assert_eq!(
            areas.inner.bounds().origin.y,
            inner_origin - px(10.),
            "the inner viewport follows only its parent's logical scrolling"
        );
    }
}

#[gpui::test]
fn a_terminal_over_the_page_retires_an_inner_drag_at_its_exact_boundary(
    cx: &mut TestAppContext,
) {
    for terminal in [TouchPhase::Ended, TouchPhase::Cancelled] {
        for unclaimed_terminal in [false, true] {
            eprintln!("terminal={terminal:?}, unclaimed_terminal={unclaimed_terminal}");
            let mut app = cx.new_app();
            exercise_terminal_over_the_page(&mut app, terminal, false, unclaimed_terminal);
        }
    }
}

#[gpui::test]
fn a_terminal_over_the_page_releases_the_inner_edge_without_more_input(
    cx: &mut TestAppContext,
) {
    for terminal in [TouchPhase::Ended, TouchPhase::Cancelled] {
        for unclaimed_terminal in [false, true] {
            eprintln!("terminal={terminal:?}, unclaimed_terminal={unclaimed_terminal}");
            let mut app = cx.new_app();
            exercise_terminal_over_the_page(&mut app, terminal, true, unclaimed_terminal);
        }
    }
}
