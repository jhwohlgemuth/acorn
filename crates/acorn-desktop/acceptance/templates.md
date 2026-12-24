# Template, URL and popout acceptance

Results for [TPL-06](../../../.wiki/features/browser-rads-templates.md#tpl-06--accept-templates-and-url-loading-in-the-packaged-desktop-app). Acceptance needs a macOS or Linux package, which has not been tested. The Windows results below are supporting evidence.

## Windows development shell, 2026-12-24

- Build: `cargo build -p acorn-desktop --features custom-protocol` from `696277e8` plus uncommitted changes, with the release frontend built at `/`. It is an unpackaged debug executable without the companion.
- Host: Windows 11 Pro 10.0.26300, WebView2 159.0.4402.78.
- Method: a script drove the real window over the WebView2 debugging port, with a new profile and native dialogs operated through Windows messages.

| Check | Windows result | macOS or Linux package |
| --- | --- | --- |
| The picker offers the 19 starters | Pass | Not run |
| Each starter creates, in JSON and YAML, with its expected activity count and first file | Pass, 38 of 38 | Not run |
| Creating makes no request outside the app | Pass, none observed. The network was not disconnected. | Not run |
| Replacing a project is explicit | Pass. The preview says creating replaces the workspace, and Cancel keeps the project. | Not run |
| A project returns after a restart | Pass | Not run |
| A public HTTPS file loads from the URL field | Pass | Not run |
| A refused, missing or unreachable URL explains itself and keeps the content | Pass | Not run |
| Oversized and empty files, redirects, timeout and cancellation are refused | Not run in the window. Host tests cover them with a local HTTPS server. | Not run |
| The project saves to a new folder with matching files, and Cancel writes nothing | Pass, 4 of 4 files | Not run |
| The popout opens, syncs both ways, closes and returns the editor | Pass | Not run |
| Save in the popout opens the main window's native dialog | Pass, then cancelled | Not run |
| The popout may not call native commands, open more windows or leave the app, and the main window may not open other pages | Pass | Not run |
| Closing the main window closes its popouts and ends the app | Pass | Not run |
| The template picker and preview work by keyboard | Pass for choosing and creating one starter | Not run |
| The URL field works by keyboard, and focus returns to it after a refused load | Pass for loading. Focus return was added afterwards and is covered by the Chromium and WebKit fixture only. | Not run |
| The save flow works by keyboard | Not run | Not run |
| Screen-reader review | Not run | Not run |
