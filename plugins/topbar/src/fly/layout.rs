//! topbar flyouts: panel geometry and hit-test rectangle layout.

use super::*;

pub(super) fn rects(k: Kind) -> Vec<(RECT, Act)> {
    let (w, h) = size(k);
    match k {
        Kind::Quick => {
            // the switches this PC supports; some have an arrow to their list or page (found first: act_at searches backwards)
            let mut v = vec![];
            for i in visible_tiles() {
                if let Some(rc) = tile_rect(i) {
                    v.push((rc, Act::Tile(i)));
                }
                v.extend(more_rect(i));
                v.extend(vpn_quit_rect(i));
            }
            let mut y = sl_top();
            if crate::mac() {
                let mc = media_card(w);
                for j in 0..3u8 {
                    let x = mc.right - sc(12 + 40 * (3 - j as i32));
                    v.push((RECT { left: x, top: mc.top + sc(12), right: x + sc(36), bottom: mc.bottom - sc(12) }, Act::Media(j)));
                }
                // a slider is a capsule 30 high from QM + 38 to the right margin; its knob's centre runs from 15 inside
                // one end to 15 inside the other, and slide() reads a row 8 inside its rectangle: so 7 in at each end
                let row = |y: i32| r(QM + 38 + 7, y, w - QM - 7, y + 40);
                if BRIGHT.get() >= 0 {
                    v.push((row(y), Act::BrightSlide));
                    y += 44;
                }
                v.push((r(QM, y + 4, QM + 32, y + 36), Act::Mute));
                v.push((row(y), Act::VolSlide));
                v.push((out_row(w, y + 44), Act::Outputs));
                v.push((r(w - QM - 36, h - QM - 36, w - QM, h - QM), Act::Settings("ms-settings:")));
                return v;
            }
            let track = |y: i32| r(46, y, w - 48, y + Q_ROW);
            if BRIGHT.get() >= 0 {
                v.push((track(y), Act::BrightSlide));
                y += Q_ROW;
            }
            v.push((r(12, y + 4, 44, y + 36), Act::Mute));
            v.push((track(y), Act::VolSlide));
            v.push((r(w - 44, y + 4, w - 12, y + 36), Act::Mixer));
            let foot = h - Q_FOOT;
            v.push((r(if BAT.get().0 >= 0 { 88 } else { 12 }, foot, w - 84, foot + 32), Act::Outputs));
            v.push((r(w - 80, foot, w - 48, foot + 32), Act::TilesEdit));
            v.push((r(w - 44, foot, w - 12, foot + 32), Act::Settings("ms-settings:")));
            v
        }
        Kind::Cal => {
            let mini = CAL_MINI.get();
            let mut v = if !mini { vec![] } else { vec![(rm(CAL_W - 84, 10, CAL_W - 52, 42), Act::CalPrev), (rm(CAL_W - 48, 10, CAL_W - 16, 42), Act::CalNext), (rm(16, 10, CAL_W - 100, 42), Act::CalToday)] };
            let folded = !mini && notes::folded();
            if !mini {
                v.push((r(16, month_y() + 9, w - if folded { 52 } else { 124 }, month_y() + 41), Act::CalToday));
                if !folded { v.extend([(month_button(0), Act::CalPrev), (month_button(1), Act::CalNext)]); }
                v.push((month_button(2), Act::CalFold));
            }
            let (y, m) = CAL.get();
            let (first, dim) = cal_grid(y, m);
            v.extend((1..=dim).filter(|_| !folded).map(|d| {
                let (col, row) = ((first + d - 1) % 7, (first + d - 1) / 7);
                (rm(18 + 42 * col, 84 + 40 * row, 60 + 42 * col, 120 + 40 * row), Act::CalDay(d))
            }));
            if mini {
                return v; // the month alone: no reminders, no notifications under it
            }
            if !REM_PAST.get() { // the warning has the whole line
                v.push((rem_every(w), Act::RemEvery));
            }
            v.push((rem_add(w), Act::RemAdd));
            let page = calendar_page();
            v.extend((0..page.reminders.0.len()).map(|i| (rem_del(w, i as i32), Act::RemDel(i))));
            v.extend(notes::hits(w));
            v
        }
        Kind::Wifi => {
            let rows = wifi_rows().0;
            let mut v = vec![];
            if let Some(i) = PASS.with_borrow(|p| p.as_ref().map(|p| p.0)) {
                // while a password is typed only its buttons take a click, not the networks around it
                if let Some(&(_, b)) = rows.get(i) { v.extend([(page::pass_button(w, b, 0), Act::PassNo), (page::pass_button(w, b, 1), Act::PassGo)]); }
            } else {
                v.extend(rows.iter().enumerate().map(|(i, &(t, b))| (r(20, t, w - 20, b), Act::Net(i))));
                NETS.with_borrow(|n| {
                    for (i, &(t, b)) in rows.iter().enumerate().filter(|(i, _)| n[*i].connected) {
                        v.push((r(w - 136, t + 14, w - 28, b - 14), Act::NetOff(i)));
                    }
                });
            }
            v.extend(page::head(w, Some(Act::WifiSwitch), wifi_on().then_some(Act::WifiScan)));
            v.push((r(12, h - 44, w - 84, h - 8), Act::Settings("ms-settings:network-wifi")));
            v.push((r(w - 80, h - 44, w - 12, h - 8), Act::Settings("ms-settings:network-vpn"))); // #340
            v.extend(ctx_rects()); // last: on top of the rows
            v
        }
        Kind::Bt => {
            let rows = bt_rows().0;
            let mut v = Vec::with_capacity(rows.len() + 5);
            BT_DEVS.with_borrow(|devs| {
                for (i, &(t, b)) in rows.iter().enumerate() {
                    v.push((r(20, t, w - 20, b), Act::BtDev(i)));
                    if devs.get(i).is_some_and(|d| d.connected) {
                        v.push((r(w - 136, t + 14, w - 28, b - 14), Act::BtOff(i)));
                    }
                }
            });
            v.extend(page::head(w, Some(Act::BtSwitch), (BT_ON.get() == Some(true)).then_some(Act::BtScan)));
            v.push((r(12, h - 44, w - 12, h - 8), Act::Settings("ms-settings:bluetooth")));
            v
        }
        Kind::Sound => sound::rects(w, h),
        Kind::Menu => {
            let rows = menu_rows().0;
            let mut v = Vec::with_capacity(rows.len() + 1);
            if MHEAD.with_borrow(|h| h.is_some()) && MHEAD_ACT.with_borrow(|a| a.is_some()) {
                v.push((menu_head_rect(w), Act::MenuHead));
            }
            // a section caption has no rect: it cannot be clicked or lit
            MITEMS.with_borrow(|m| v.extend(rows.iter().enumerate().filter(|(i, _)| !m.get(*i).is_some_and(|it| it.head)).map(|(i, &(t, b))| (r(6, t, w - 6, b), Act::Menu(i as u8)))));
            // after the rows: the × wins over the row it sits on
            MITEMS.with_borrow(|m| {
                let closable = rows.iter().enumerate().filter(|(i, _)| m.get(*i).is_some_and(|it| it.close));
                v.extend(closable.map(|(i, &(t, b))| (close_box(w, t, b), Act::MenuClose(i as u8))));
            });
            v
        }
        Kind::Tools => crate::tools_keys().iter().enumerate().map(|(i, &key)| (win7::tool_rect(i), Act::Tool(key))).collect(),
        Kind::Start => {
            let mut v = if crate::start_win7() {
                // Win7 two-column Start: left column rows, search box, right column links, shut-down split button.
                let sy = SCROLL_Y.get();
                let mut nodes_v = Vec::new();
                let (pin_n, total_rows) = win7_rows();
                for i in 0..total_rows {
                    let Some(rc) = win7::row_clip(win7::left_row(i, sy), h) else { continue };
                    if i < pin_n {
                        nodes_v.push((rc, Act::PinItem(i)));
                    } else {
                        nodes_v.push((rc, Act::App(i - pin_n)));
                    }
                }
                // Search box at the bottom of the left column — only the glyph button opens OSK.
                if show_start_search() { nodes_v.push((win7::keyboard_rect(h), Act::Keyboard)); }
                // Right column links, as many as clear the shut-down button.
                for (j, &li) in win7_links(h).iter().enumerate() {
                    nodes_v.push((win7::link_rect(j, w), Act::Link(li as u8)));
                }
                // Shut-down split button at bottom right; while Start asks "really?" its two buttons take its place.
                if asks_power() {
                    let (cancel, go) = win7::confirm_rects(w, h);
                    nodes_v.push((cancel, Act::PowerNo));
                    nodes_v.push((go, Act::PowerGo(CONFIRM.get() as u8)));
                } else {
                    nodes_v.push((win7::shutdown_main_rect(w, h), Act::Power(3)));
                    nodes_v.push((win7::shutdown_arrow_rect(w, h), Act::PowerMenu));
                }
                // The power menu, while open, lies over the panel; a click anywhere else closes it.
                if POWER_MENU.get() && !asks_power() {
                    let pw = power_order();
                    let n = win7::power_menu_rows(w, h, pw.len());
                    if n > 0 {
                        nodes_v.push((r(0, 0, w, h), Act::PowerMenuClose));
                        let menu = win7::power_menu_rect(w, h, n);
                        for (i, &p) in pw.iter().take(n).enumerate() {
                            nodes_v.push((win7::power_menu_row(menu, i), Act::Power(p)));
                        }
                        nodes_v.push((win7::shutdown_arrow_rect(w, h), Act::PowerMenu)); // the arrow toggles the menu shut
                    }
                }
                nodes_v
            } else if crate::mac() {
                let f = filtered();
                let s = SCROLL.get();
                let indent = if grid() { 0 } else { sc(FOLDER_HALF_ICON) };
                let rows_n = (s + start_rows()).min(f.len()).saturating_sub(s);
                // worked out before app_rect(): it reaches favourites(), which takes APPS again (a second lock would deadlock)
                let mut indented = vec![false; rows_n];
                if indent > 0 {
                    let open = lock_open_group().clone();
                    if !open.is_empty() {
                        let apps = lock_apps();
                        for (row, flag) in indented.iter_mut().enumerate() {
                            *flag = f.get(s + row).and_then(|&ai| apps.get(ai)).is_some_and(|a| is_open_folder_child(a, &open));
                        }
                    }
                }
                (0..rows_n)
                    .map(|i| {
                        let mut rc = app_rect(w, i);
                        // a row under an expanded folder sits half an icon to the right of the folder row
                        if indented[i] {
                            rc.left += indent;
                        }
                        (rc, Act::App(s + i))
                    })
                    .collect()
            } else {
                let layout = start_layout(w);
                let sy = SCROLL_Y.get();
                let mut nodes_v = Vec::new();
                for node in &layout.nodes {
                    match *node {
                        StartNode::PinTile { idx, left, top, right, bottom } => {
                            if let Some(rc) = clip_to_vp(start_node_rect(left, top, right, bottom, sy)) {
                                nodes_v.push((rc, Act::PinItem(idx)));
                            }
                        }
                        StartNode::AppRow { idx, left, top, right, bottom, .. } => {
                            if let Some(rc) = clip_to_vp(start_node_rect(left, top, right, bottom, sy)) {
                                nodes_v.push((rc, Act::App(idx)));
                            }
                        }
                        StartNode::LetterHeader { top, .. } => nodes_v.extend(clip_to_vp(start_node_rect(ROW_X, top + 8, w - ROW_X, top + 48, sy)).map(|rc| (rc, Act::Letter(INDEX)))),
                        StartNode::SectionHeader { .. } => {}
                    }
                }
                if letters_open() { nodes_v = letter_rects(&layout, w); }
                nodes_v.extend(head_rects(&layout, w).into_iter().map(|(rc, pins)| (rc, Act::StartView(pins))));
                nodes_v
            };
            v.extend(start_bar::strip().map(|rc| (rc, Act::StartScroll))); // over the rows, under an open card or menu
            if !crate::start_win7() {
                if store_on() {
                    v.push((r(20, start_top(), w - 20, start_top() + 52), Act::Store));
                }
                if crate::mac() {
                    v.push((r(12, h - 54, (w - 16 - power_order().len() as i32 * 44 - 12).min(12 + 220), h - 10), Act::Settings("ms-settings:yourinfo"))); // who is signed in
                }
                if links_on() {
                    let top = fav_y() + fav_h() + LINK_PAD;
                    v.extend(links().into_iter().enumerate().map(|(j, i)| (r(w - SIDE_W, top + LINK_H * j as i32, w - 12, top + LINK_H * (j as i32 + 1)), Act::Link(i as u8))));
                }
                if crate::mac() { v.extend(power_rects(w, h)); } else { v.extend(foot_rects(w, h)); v.extend(edit_rect(w).map(|rc| (rc, Act::StartEdit))); }
                if show_start_search() { v.push((search_kb_rect(w), Act::Keyboard)); }
                if fav_on() {
                    let tw = (w - 32) / FAV_N as i32;
                    v.extend(favorites().into_iter().enumerate().map(|(j, ai)| {
                        let (c, top) = ((j % FAV_N) as i32, fav_y() + FAV_ROW * (j / FAV_N) as i32);
                        (r(16 + tw * c, top + 2, 16 + tw * (c + 1), top + FAV_H - 8), Act::Fav(ai))
                    }));
                }
                if !crate::mac() && QUERY.with_borrow(|q| q.is_empty()) {
                    if let Some((og, _, members)) = open_group_snapshot() {
                        let vis_rows = group_visible_rows(h);
                        let card = group_card_rect(w, h);
                        v.push((r(0, 0, w, h), Act::PinGroupBackdrop));
                        v.push((card, Act::PinGroupCard));
                        v.push((group_title_rect(card), Act::PinGroupTitle));
                        for j in 0..members.len() {
                            if let Some(mrc) = group_member_rect(card, j, og.scroll_row, vis_rows) {
                                v.push((mrc, Act::PinGroupMember(j)));
                            }
                        }
                    }
                }
            }
            if !crate::start_win7() && let Some((_, rows)) = foot_menu(w, h) {
                v.push((r(0, 0, w, h), Act::PowerMenuClose));
                v.extend(rows);
            }
            // Win7: the open group card lies over the two columns, so its hit rects come last (act_at searches backwards).
            if crate::start_win7() && QUERY.with_borrow(|q| q.is_empty()) {
                if let Some((og, _, members)) = open_group_snapshot() {
                    let vis_rows = group_visible_rows(h);
                    let card = group_card_rect(w, h);
                    v.push((r(0, 0, w, h), Act::PinGroupBackdrop));
                    v.push((card, Act::PinGroupCard));
                    v.push((group_title_rect(card), Act::PinGroupTitle));
                    for j in 0..members.len() {
                        if let Some(mrc) = group_member_rect(card, j, og.scroll_row, vis_rows) {
                            v.push((mrc, Act::PinGroupMember(j)));
                        }
                    }
                }
            }
            v
        }
    }
}

pub(super) fn act_at(k: Kind, x: i32, y: i32) -> Option<(RECT, Act)> {
    if k == Kind::Cal { return calendar_hit(x, y); }
    rects(k).into_iter().rev().find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
}

// ---------- open / close ----------

