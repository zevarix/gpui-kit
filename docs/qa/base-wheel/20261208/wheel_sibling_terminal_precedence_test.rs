    #[gpui::test]
    fn a_sibling_terminal_outweighs_a_queued_zero_rest_packet(cx: &mut TestAppContext) {
        for terminal in [TouchPhase::Ended, TouchPhase::Cancelled] {
            for visible_stretch in [false, true] {
                eprintln!("terminal={terminal:?}, visible_stretch={visible_stretch}");
                let mut app = cx.new_app();
                let (areas, cx) = siblings(&mut app);
                let outer_origin = areas.outer.bounds().origin.y;
                let earlier_relative = areas.earlier.bounds().origin.y - outer_origin;
                let later_relative = areas.later.bounds().origin.y - outer_origin;
                let initial_delta = if visible_stretch { -60. } else { -50. };
                packets(&[(150., initial_delta, TouchPhase::Started)], cx);
                draw(cx);
                assert_eq!(areas.outer.offset().y, px(0.));
                assert_eq!(areas.earlier.offset().y, px(0.));
                assert_eq!(areas.later.offset().y, px(-300.));
                let displacement =
                    areas.later.bounds().origin.y - outer_origin - later_relative;
                if visible_stretch {
                    assert!(displacement < px(0.), "the later owner visibly stretched");
                } else {
                    assert_eq!(displacement, px(0.), "the later owner reached its exact edge");
                }

                // No new Started and no paint between these packets. The earlier
                // sibling consumes Capture before the later owner's listeners.
                // A rest packet from an acquired drag must not hide its release.
                packets(
                    &[(50., 0., TouchPhase::Moved), (50., 0., terminal)],
                    cx,
                );
                assert_eq!(areas.outer.offset().y, px(0.));
                assert_eq!(areas.earlier.offset().y, px(0.));
                assert_eq!(areas.later.offset().y, px(-300.));
                draw(cx);
                for _ in 0..120 {
                    cx.executor().advance_clock(Duration::from_millis(16));
                    draw(cx);
                }
                trace("after rest and terminal consumed by the earlier sibling", &areas);
                assert_eq!(areas.outer.offset().y, px(0.));
                assert_eq!(areas.earlier.offset().y, px(0.));
                assert_eq!(areas.later.offset().y, px(-300.));
                assert_eq!(areas.outer.bounds().origin.y, outer_origin);
                assert_eq!(areas.earlier.bounds().origin.y - outer_origin, earlier_relative);
                assert_eq!(
                    areas.later.bounds().origin.y - outer_origin,
                    later_relative,
                    "the real terminal must release the edge without another input event"
                );

                packets(&[(150., -10., TouchPhase::Moved)], cx);
                draw(cx);
                assert_eq!(
                    areas.outer.offset().y,
                    px(-10.),
                    "the released later owner must yield a fresh outward wheel"
                );
                assert_eq!(areas.earlier.offset().y, px(0.));
                assert_eq!(areas.later.offset().y, px(-300.));
                assert_eq!(areas.outer.bounds().origin.y, outer_origin);
                assert_eq!(
                    areas.earlier.bounds().origin.y - outer_origin,
                    earlier_relative - px(10.)
                );
                assert_eq!(
                    areas.later.bounds().origin.y - outer_origin,
                    later_relative - px(10.),
                    "both viewports follow only the parent's logical scrolling"
                );
            }
        }
    }
