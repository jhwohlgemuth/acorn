# Browse a portfolio

**Portfolio** lists the research activities in the files you loaded. An activity appears once its record is validated, so if the list is empty after you load files, select **Validate** under **Batch Actions**. Invalid files stay in the list of loaded files at the top of the page, where you can open them and see what is wrong.

![The Activities list in Portfolio, with a thumbnail, keywords and a status for each project](../_assets/browser/portfolio.webp)

Search covers titles, descriptions, people, organizations, identifiers and file paths. You can also filter by status and by tag, switch between a list and cards, and bookmark the activities you return to.

## Read an activity

Select an activity to open its details beside the list.

![The details of a sample activity, with its type, status and ASPECT profile](../_assets/browser/details.webp)

- **Preview** shows the images and summary, the [ASPECT](../concepts/aspect/) profile, people, organizations, identifiers and research focus. Point at a part of the ASPECT chart to read what its level means. **More activity details** holds the longer narrative sections.
- **Source** shows the file itself.
- **Checks** shows the findings from the last validation.

**Open in Review** loads the record into the [Review](./metadata.md#review) page, where you can edit it and check it again.

## Work on every record at once

**Batch Actions** read every loaded JSON file:

| Action | Result |
| --- | --- |
| **Validate** | Checks the records and adds the valid ones to the portfolio |
| **Format** | Normalizes the records, saves the changes in the workspace and validates them again |
| **Discover** | Finds persistent identifiers in the records |
| **Present** | Makes one presentation from the projects you choose |

## Read the dashboard

Below the activities, the **Dashboard** counts activities, organizations and contributors, and charts topics, statuses and identifiers. You can move, resize, add and remove its tiles. The layout is saved in your browser.

## Make a presentation

Select **Present** in an activity's details, or under **Batch Actions** for several projects. Choose a slide template and a theme from previews of your own slides.

![The presentation dialog, with previews of a sample project in three slide templates and four themes](../_assets/browser/present.webp)

**Open presentation** shows the slides in a new tab. **Download HTML** saves them as one file that works without a network connection. Anyone who has the file can read its speaker notes, so turn off **Include speaker notes** if they are private. [Presentations](../concepts/presentations.md) describes the templates and what each slide contains.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Fix what the checks found in <a href="metadata.md">Review</a>.</p>
