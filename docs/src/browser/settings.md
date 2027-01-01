# Settings and saved data

ACORN saves the files you load, and your edits, in this browser on this device. They are there when you come back. Other browsers, private windows and devices do not see them.

![The Browser storage section of Settings, with a table of saved sources and the button to protect saved data](../_assets/browser/settings.webp)

**Settings → Browser storage** lists each source, where its original lives and how much space it takes. It also says when ACORN holds the only copy.

> [!WARNING]
> Clearing this site's data in your browser deletes your saved work. The browser may also delete it when disk space runs low or after a long time without a visit. **Protect saved data** asks the browser not to. Download anything you cannot afford to lose.

## Take your work with you

Under **Settings → Your data**:

- **Download open workspace** saves everything that is loaded.
- **Download current project ZIP** saves the files of one project, up to 2 MiB, ready to put back in a folder or repository.

On the Metadata pages, **Download result** saves a single result.

## Change how the workspace looks

Use the switch at the top of a page to change between light and dark. **Settings → Appearance** has more themes and a separate choice of code colors. **Export settings** and **Import settings** carry these choices to another browser. The settings file never contains your files, bookmarks, searches or access tokens.

## Start over

| Button | Removes | Keeps |
| --- | --- | --- |
| **Clear saved settings**, under Appearance | Theme, layouts and the choices you made on each page | Files and bookmarks |
| **Delete all data**, under Browser storage | Loaded files, edits, bookmarks, Oakley's notes and conversation, and access tokens | Theme and other settings |

Neither can be undone, and neither changes the original files on your device or in a repository.

## If something goes wrong

- **Saving failed:** the browser may be out of space, or another tab may have changed the workspace. Your current session stays open. Download the open workspace, then free some space or reload.
- **A repository does not load:** check the address and, for a private repository, the token. A self-hosted GitLab must allow requests from the workspace's address (CORS). If it does not, clone the repository and open the folder.
- **A folder loads without some files:** ACORN skips `.git`, `node_modules` and `target`. Change the list under **Settings → Your data → Skip folders when loading**.
- **The page stops responding:** turn on **Show debug log** under **Settings → Debugging** and include what it says when you [report the problem](https://code.ornl.gov/research-enablement/acorn/-/issues).

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Do the same checks from a terminal with the <a href="../cli-reference/">command line</a>.</p>
