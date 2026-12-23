# 🖥️ TUI

<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Open ACORN's interactive terminal workspace with <code>acorn tui</code>.</p>
</blockquote>

```sh
acorn tui

# Equivalent global shortcut
acorn --interactive
```

The TUI uses the configured local database and respects global database and offline options:

```sh
acorn --database-path ./acorn.db --offline tui
```

Type `/` on the dashboard to see available commands. `/check`, `/doctor`, `/gather` (also `/harvest`), and `/theme` open their screens. `/exit` leaves the TUI; `/quit` remains an alias. The dashboard filters this list as you type.

The gather screen loads, discovers, and stores inputs in the same way as [`acorn gather`](gather.md), including the global `--offline` and `--no-local-database` options. Work runs in the background, so the screen stays responsive. `Ctrl+L` clears the screen and cancels a gather that is still running; a gather canceled while it loads stores nothing. CSS field extraction is available only from the command line.

Use command mode instead when scripting or when the installed build does not include TUI support.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Browse every automation path in the <a href="./">command reference</a>.</p>
