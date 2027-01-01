# Browser workspace

The ACORN workspace opens research activity data (RAD) in your browser. You can check and convert metadata, browse projects as a portfolio, and see how people, organizations and identifiers connect. It needs no installation and no account.

**[Open the workspace](../../)**

![The Home page of the workspace, with buttons to take a tour, try sample data, and open files, templates or a repository](../_assets/browser/home.webp)

## Try it with sample data

1. On **Home**, select **Try Sample Data**. ACORN loads 11 fictional research activities and opens **Portfolio**.
2. Select an activity. A panel opens with its images, people, organizations and identifiers.
3. Select **Open in Review** at the bottom of the panel, then **Validate**, to check that record.
4. Open **Graph** in the sidebar to see how the 11 activities connect.

To unload the sample, go back to **Home** and select **Remove** beside **Sample data**. For a guided introduction, select **Take a tour** on the same page.

## Find your way around

| Sidebar | Pages | Guide |
| --- | --- | --- |
| Workspace | Home | [Open your data](./open-data.md) from your device, a link, a template or a repository |
| | Portfolio | [Browse a portfolio](./portfolio.md), read project details and make presentations |
| | Planning | [Follow plans](./planning.md) kept in `.wiki` folders |
| Metadata | Review, Format, Discover, Inspect, Compare, Convert | [Check and convert metadata](./metadata.md) |
| Analyze | Geospatial, Graph, Code | [See connections](./analyze.md) on a graph and a map |
| Application | WebMCP, Skills | [Work with AI agents](./agents.md) |
| | Settings | [Settings and saved data](./settings.md) |

[Oakley](./oakley.md), the chat assistant, can sit at the edge of every page. It starts hidden in a browser.

<kbd>Ctrl</kbd>+<kbd>\\</kbd> (<kbd>⌘</kbd>+<kbd>\\</kbd> on a Mac) hides or shows the sidebar on any page.

## What leaves your device

The checks, conversions, graph and map run on your device, and ACORN collects no telemetry. Data leaves the browser only when you do one of these things:

- **Load a link or repository.** The browser contacts the site that hosts it.
- **Select Look up in Inspect.** That one identifier goes to doi.org, hdl.handle.net or [CiteAs](https://citeas.org).
- **Chat with Oakley.** Your messages, and the workspace data you choose to share, go to the assistant service you connect. Nothing is sent before you allow it.
- **Let a browser agent use ACORN's tools.** The agent may send the text it checks, and the results, to its own model.

## Workspace, desktop app or command line

| | Use it when |
| --- | --- |
| Browser workspace | You want to read, check, convert or present records without installing anything |
| ACORN Desktop | You also want PDF and PowerPoint export, saving to your own folders, or local models. Packages are not published yet; the workspace's [Install page](../../install) shows their status |
| [Command line](../getting-started.md#install-the-command-line) | You want to automate checks and exports, run them in CI, or work with many repositories |

All three read the same files, so you can start in the browser and move to the command line later.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;<a href="open-data.md">Open your own data</a> in the workspace.</p>
