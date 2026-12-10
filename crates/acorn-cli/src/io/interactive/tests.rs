use super::*;
#[cfg(unix)]
use core::time::Duration;
#[cfg(unix)]
use nix::pty::{openpty, Winsize};
#[cfg(unix)]
use std::{
    fs::File,
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::Instant,
};

#[test]
fn test_clip_preserves_complete_wide_characters() {
    assert_eq!(clip_to_width("ab界cd", 4), "ab界");
    assert_eq!(clip_to_width("ab界cd", 3), "ab");
}
#[test]
fn test_confirm_button_palettes() {
    let options = |focused, no_color, true_color| ConfirmButtonOptions {
        column: 0,
        focused,
        no_color,
        row: 0,
        text: "   Yes   ",
        true_color,
    };
    let render = |focused, no_color, true_color| {
        let mut output = Vec::new();
        print_confirm_button(&mut output, options(focused, no_color, true_color)).expect("render button");
        String::from_utf8(output).expect("terminal bytes")
    };
    assert_eq!(
        confirm_palette(options(true, false, true)),
        (Color::Rgb { r: 255, g: 135, b: 215 }, Color::Rgb { r: 255, g: 255, b: 215 })
    );
    assert_eq!(
        confirm_palette(options(false, false, true)),
        (Color::Rgb { r: 38, g: 38, b: 38 }, Color::Rgb { r: 228, g: 228, b: 228 })
    );
    assert_eq!(
        confirm_palette(options(true, false, false)),
        (Color::AnsiValue(212), Color::AnsiValue(230))
    );
    assert_eq!(
        confirm_palette(options(false, false, false)),
        (Color::AnsiValue(235), Color::AnsiValue(254))
    );
    assert!(!render(true, true, true).contains("[48;"));
}
#[test]
fn test_confirm_layout_keeps_both_buttons_and_focus() {
    let render = |height, width, no_color, yes| {
        let viewport = core::mem::ManuallyDrop::new(
            Viewport::builder()
                .anchor(0)
                .height(height)
                .origin(0)
                .width(width)
                .overlay(Overlay::Confirm {
                    prompt: "Apply?".into(),
                    yes,
                    no_color,
                })
                .build(),
        );
        let mut output = Vec::new();
        viewport.render_overlay(&mut output).expect("render buttons");
        String::from_utf8(output).expect("terminal bytes")
    };
    for yes in [false, true] {
        for (height, width, yes_position, no_position) in [
            (3, 20, "\x1b[3;1H", "\x1b[3;12H"),
            (2, 20, "\x1b[2;1H", "\x1b[2;12H"),
            (4, 19, "\x1b[3;1H", "\x1b[4;1H"),
            (3, 10, "\x1b[2;1H", "\x1b[3;1H"),
        ] {
            let colored = render(height, width, false, yes);
            let plain = render(height, width, true, yes);
            assert!(colored.contains("   Yes   ") && colored.contains("   No   "), "{colored:?}");
            assert!(!colored.contains('>') && !colored.contains("[Yes]") && !colored.contains("[No]"));
            assert!(colored.contains(yes_position) && colored.contains(no_position), "{colored:?}");
            assert!(colored.contains("\x1b[?25l"), "cursor must be hidden: {colored:?}");
            assert!(plain.contains("[Yes]") && plain.contains("[No]"));
            assert!(plain.contains(if yes { "> [Yes]" } else { "> [No]" }), "{plain:?}");
            if env::var_os("NO_COLOR").is_none() {
                assert!(colored.contains("[48;"), "{colored:?}");
            }
            assert!(!plain.contains("[38;") && !plain.contains("[48;"));
        }
        for (height, width) in [(3, 9), (2, 19)] {
            let compact = render(height, width, false, yes);
            assert!(compact.contains(if yes { ">Y  N" } else { " Y >N" }), "{compact:?}");
        }
    }
}
#[test]
fn test_multi_select_keys_toggle_limit_scroll_and_commit_in_display_order() {
    let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
    let press = |selection: MultiSelect, code| {
        let next = match selection.step(key(code)) {
            | MultiSelectStep::Next(next) => Some(next),
            | _ => None,
        };
        next.expect("navigation or toggle step")
    };
    let start = MultiSelect::new(4, 2);
    let bottom = [KeyCode::Down, KeyCode::Char('j'), KeyCode::Down, KeyCode::Down]
        .into_iter()
        .fold(start.clone(), press);
    assert_eq!(bottom.cursor, 3);
    assert_eq!(press(press(start.clone(), KeyCode::Up), KeyCode::Char('k')).cursor, 0);
    let two = [
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Char(' '),
        KeyCode::Up,
        KeyCode::Up,
        KeyCode::Char(' '),
    ]
    .into_iter()
    .fold(start.clone(), press);
    assert_eq!(two.chosen(), vec![0, 2]);
    let refused = press(press(two.clone(), KeyCode::Down), KeyCode::Char(' '));
    assert!(refused.limited);
    assert_eq!(refused.chosen(), vec![0, 2]);
    let untoggled = press(press(refused, KeyCode::Down), KeyCode::Char(' '));
    assert!(!untoggled.limited);
    assert_eq!(untoggled.chosen(), vec![0]);
    assert_eq!(two.step(key(KeyCode::Enter)), MultiSelectStep::Done(PromptOutcome::Selected(vec![0, 2])));
    assert_eq!(start.step(key(KeyCode::Enter)), MultiSelectStep::Done(PromptOutcome::Selected(vec![])));
    assert_eq!(two.step(key(KeyCode::Esc)), MultiSelectStep::Done(PromptOutcome::Cancelled));
    assert_eq!(
        two.step(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        MultiSelectStep::Done(PromptOutcome::Cancelled)
    );
    assert_eq!(two.step(key(KeyCode::Char('x'))), MultiSelectStep::Unchanged);
}
#[test]
fn test_multi_select_rejects_empty_options_and_zero_limit() {
    let mut viewport = core::mem::ManuallyDrop::new(Viewport::builder().anchor(0).height(4).origin(0).width(20).build());
    assert!(viewport.choose_many("Fields", &[], 1, true).is_err());
    assert!(viewport.choose_many("Fields", &["title".to_string()], 0, true).is_err());
}
#[test]
fn test_multi_select_renders_markers_scrolls_and_fits_narrow_widths() {
    let options = ["title", "creators", "keywords", "funding"].map(String::from).to_vec();
    let render = |height, width, no_color, selection: MultiSelect| {
        let viewport = core::mem::ManuallyDrop::new(
            Viewport::builder()
                .anchor(0)
                .height(height)
                .origin(0)
                .width(width)
                .overlay(Overlay::ChooseMany {
                    prompt: "Fields".into(),
                    options: options.clone(),
                    selection,
                    no_color,
                })
                .build(),
        );
        let mut output = Vec::new();
        viewport.render_overlay(&mut output).expect("render multi-select");
        String::from_utf8(output).expect("terminal bytes")
    };
    let selected = MultiSelect::new(4, 2).toggled().moved(true);
    let colored = render(5, 30, false, selected.clone());
    let plain = render(5, 30, true, selected.clone());
    assert!(colored.contains("Fields (1/2)"), "{colored:?}");
    assert!(colored.contains("\x1b[38;5;212m  ✓ title"), "{colored:?}");
    assert!(colored.contains("> • creators") && colored.contains("  • funding"), "{colored:?}");
    assert!(plain.contains("  ✓ title") && plain.contains("> • creators"), "{plain:?}");
    assert!(!plain.contains("[38;"), "{plain:?}");
    let limited = selected.toggled().moved(true).toggled();
    let limited_plain = render(5, 40, true, limited.clone());
    assert!(limited_plain.contains("Fields (2/2)\x1b[1;13H limit reached"), "{limited_plain:?}");
    assert!(!limited_plain.contains("[38;"), "{limited_plain:?}");
    let limited_colored = render(5, 40, false, limited.clone());
    assert!(
        limited_colored.contains("Fields (2/2)\x1b[1;13H\x1b[38;5;9m limit reached"),
        "{limited_colored:?}"
    );
    assert!(!render(5, 13, false, limited).contains("limit"));
    let scrolled = render(3, 30, true, MultiSelect::new(4, 2).moved(true).moved(true).moved(true));
    assert!(scrolled.contains("> • funding") && scrolled.contains("  • keywords"), "{scrolled:?}");
    assert!(!scrolled.contains("title") && !scrolled.contains("creators"), "{scrolled:?}");
    let narrow = render(5, 7, true, MultiSelect::new(4, 2));
    assert!(narrow.contains("> • ti") && !narrow.contains("tit"), "{narrow:?}");
}
#[test]
fn test_non_tty_is_rejected_before_raw_mode() {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        assert!(Viewport::open_at(0, 40, 12).is_err());
    }
}
#[cfg(unix)]
#[test]
fn test_viewport_pty_child() {
    if std::env::var_os("ACORN_VIEWPORT_CHILD").is_none() {
        return;
    }
    crossterm::execute!(io::stdout(), MoveTo(0, 3)).expect("position command row");
    let mut viewport = Viewport::open_at(3, 24, 20).expect("PTY viewport");
    viewport.push("A long line that wraps inside the viewport").expect("draw history");
    viewport.resize(12, 7);
    viewport.render().expect("draw resized region");
    assert_eq!(viewport.read_line().expect("first input"), Input::Submitted("ok".to_string()));
    assert_eq!(viewport.read_line().expect("cancellation"), Input::Cancelled);
    assert_eq!(viewport.read_line().expect("interruption"), Input::Cancelled);
    assert_eq!(
        viewport
            .choose("Choose standard", &["RAD".to_string(), "DataCite".to_string()], false)
            .expect("choose"),
        PromptOutcome::Selected(1)
    );
    let fields = ["title", "creators", "keywords"].map(String::from);
    assert_eq!(
        viewport.choose_many("Choose fields", &fields, 2, false).expect("choose many"),
        PromptOutcome::Selected(vec![0, 1])
    );
    assert_eq!(
        viewport.choose_many("Choose fields", &fields, 2, false).expect("cancel choose many"),
        PromptOutcome::Cancelled
    );
    assert_eq!(
        viewport.confirm("Narrow?", false).expect("narrow refusal"),
        PromptOutcome::Selected(false)
    );
    viewport.resize(24, 20);
    viewport.render().expect("restore wide viewport");
    assert_eq!(
        viewport.confirm("Apply change?", false).expect("default refusal"),
        PromptOutcome::Selected(false)
    );
    assert_eq!(viewport.confirm("Apply change?", true).expect("approval"), PromptOutcome::Selected(true));
    assert_eq!(viewport.confirm("Apply change?", true).expect("cancellation"), PromptOutcome::Cancelled);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("runtime");
    assert_eq!(
        runtime
            .block_on(viewport.spin("Working", async { Ok::<_, color_eyre::Report>(7) }))
            .expect("complete spin"),
        PromptOutcome::Selected(7)
    );
    assert!(runtime
        .block_on(viewport.spin("Failing", async { Err::<(), _>(eyre!("operation failed")) }))
        .is_err());
    assert_eq!(
        runtime
            .block_on(viewport.spin("Waiting", core::future::pending::<color_eyre::eyre::Result<()>>()))
            .expect("cancel spin"),
        PromptOutcome::Cancelled
    );
    drop(viewport);
    assert!(!terminal::is_raw_mode_enabled().expect("raw mode query"));
    crossterm::execute!(io::stdout(), MoveTo(0, 19)).expect("position bottom row");
    let mut bottom = Viewport::open_at(19, 24, 20).expect("bottom-row viewport");
    bottom.push("BOTTOM_VIEWPORT").expect("draw bottom-row history");
    drop(bottom);
    println!("AFTER_VIEWPORT");
}
#[cfg(unix)]
#[test]
fn test_viewport_stays_inline_and_restores_terminal_in_pty() {
    let pty = openpty(
        Some(&Winsize {
            ws_row: 20,
            ws_col: 24,
            ws_xpixel: 0,
            ws_ypixel: 0,
        }),
        None,
    )
    .expect("PTY pair");
    let mut master: File = pty.master.into();
    let mut reader = master.try_clone().expect("PTY reader");
    let output = thread::spawn(move || {
        let mut rendered = Vec::new();
        let mut chunk = [0_u8; 4096];
        loop {
            match reader.read(&mut chunk) {
                | Ok(0) | Err(_) => break,
                | Ok(count) => rendered.extend_from_slice(chunk.get(..count).expect("read count should fit in the buffer")),
            }
        }
        String::from_utf8_lossy(&rendered).into_owned()
    });
    let slave: File = pty.slave.into();
    let mut child = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", "io::interactive::tests::test_viewport_pty_child", "--nocapture"])
        .env("ACORN_VIEWPORT_CHILD", "1")
        .stdin(Stdio::from(slave.try_clone().expect("stdin clone")))
        .stdout(Stdio::from(slave.try_clone().expect("stdout clone")))
        .stderr(Stdio::null())
        .spawn()
        .expect("PTY child");
    drop(slave);
    thread::sleep(Duration::from_millis(200));
    master.write_all(b"ok\r").expect("send input");
    thread::sleep(Duration::from_millis(100));
    master.write_all(b"\x1b").expect("send Escape");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b"\x03").expect("send Ctrl-C");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b"\x1b[B\r").expect("choose second option");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b" j j \r").expect("choose two fields past the limit");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b" \x1b").expect("cancel multi-select");
    thread::sleep(Duration::from_millis(250));
    master.write_all(b"\r").expect("confirm narrow default No");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b"\r").expect("confirm default No");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b"\x1b[C\r").expect("confirm Yes");
    thread::sleep(Duration::from_millis(200));
    master.write_all(b"\x1b").expect("cancel confirm");
    thread::sleep(Duration::from_millis(250));
    master.write_all(b"\x1b").expect("cancel spinner");
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = child.try_wait().expect("child status") {
            break Some(status);
        }
        if Instant::now() >= deadline {
            child.kill().expect("stop stalled child");
            break None;
        }
        thread::sleep(Duration::from_millis(20));
    };
    let status = status.expect("PTY viewport child did not finish");
    drop(master);
    let rendered = output.join().expect("PTY output reader");
    assert!(status.success(), "PTY child failed: {rendered}");
    assert!(rendered.contains("[4;1H"), "viewport must start on row four: {rendered:?}");
    assert!(rendered.contains("A long line"), "history was not rendered: {rendered:?}");
    assert!(
        rendered.contains("Choose stan") && rendered.contains("DataCite"),
        "choose control missing: {rendered:?}"
    );
    assert!(
        rendered.contains("[Yes]") && rendered.contains("[No]"),
        "confirm buttons missing: {rendered:?}"
    );
    assert!(
        rendered.contains("Choose fiel") && rendered.contains('✓'),
        "multi-select control missing: {rendered:?}"
    );
    assert!(
        rendered.contains("Working") && rendered.contains("Failing") && rendered.contains("Waiting"),
        "spinner missing: {rendered:?}"
    );
    assert!(
        rendered.contains("[9;1H") && rendered.contains("BOTTOM_VIEWPORT"),
        "bottom-row viewport did not reserve space: {rendered:?}"
    );
    assert!(rendered.contains("AFTER_VIEWPORT"), "guard did not restore terminal: {rendered:?}");
}
#[test]
fn test_wraps_long_text_and_narrow_widths() {
    assert_eq!(wrap_lines("abcdefgh", 3), vec!["abc", "def", "gh"]);
    assert_eq!(wrap_lines("one\ntwo", 1), vec!["o", "n", "e", "t", "w", "o"]);
    assert_eq!(wrap_lines("A\r\x1b[B", 20), vec!["A��[B"]);
    assert_eq!(wrap_lines("", 1), vec![""]);
}
