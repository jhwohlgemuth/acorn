# Open your data

Everything you load starts on **Home**. The workspace reads CFF, JSON, JSON-LD, RDF/XML, Turtle, YAML, Markdown and text files, along with SVG, PNG, JPEG and WebP images. It holds up to 10,000 files and 256 MiB in total, with at most 16 MiB in one file.

## From your device

Select **Open file or folder**, then **Files**, **Folder** or **Wiki**. You can also drop files and folders on **Drop content**. Choose **Folder** for a project, so that its images load with its record.

> [!IMPORTANT]
> Opening files or a folder replaces what is loaded. Repositories, templates and the sample data are added beside it.

ACORN works on a copy. Your edits are saved in the browser, and the files on your device do not change. To get edited files back out, see [Take your work with you](./settings.md#take-your-work-with-you).

## From a link

Select **Open file or folder → URL** to load a single file from a public HTTPS address. Links to files on GitHub and GitLab work as they are. Some sites do not let a browser read their files from another site. If a link fails for that reason, download the file and open it from your device.

## From a template

**Start from template** lists fictional starter projects in JSON or YAML, grouped by kind of research. **Minimal activity** is the smallest record that validates. Preview a template, then select **Create from template** and replace the fictional details with your own.

## From a GitHub or GitLab repository

Open **Open a GitHub or GitLab bucket** on Home. A [bucket](../concepts/#buckets) is a repository or folder of research activity data.

![The repository loader, with choices for what to load and what to keep, and a field for the repository address](../_assets/browser/repository.webp)

1. Under **Load**, choose what to read:
   - **Bucket** loads the research projects and any `.wiki` planning folders.
   - **Wiki only** loads just the `.wiki` folder.
   - **ACRE** loads the buckets and planning wikis that an [ACRE configuration](../concepts/acre.md) declares.
2. Under **Keep**, choose what stays in this browser:
   - **Keep a local copy** keeps every file, so the bucket works offline.
   - **Keep fetched files** keeps the files fetched so far and fetches the rest when the bucket loads.
   - **Fetch each visit** keeps only the file list and your edits.
3. Enter the repository as `owner/repo` for GitHub, or paste the web address of a repository, folder or file. To use something other than the default branch, open **Branch / tag / commit**.
4. Select **Add / refresh bucket**.

You can add several repositories. ACORN reads each one at a fixed commit, and links from a record back to its source point to that commit.

For a private repository, open **Private repository access** and add an access token. Give it read access to only the repositories you need, and a short expiration. ACORN sends the token only to the host you saved it for and keeps it for the current browser tab.

## Refresh, rename or remove a source

Home lists what is loaded under **Local sources** and under the repository loader. Each source has its own controls:

- **Refresh** reads a folder or repository again. In Chrome and Edge, one click is enough for a folder. Other browsers ask you to choose the folder again.
- **Rename…** changes the name shown in the workspace.
- **Remove** unloads the source. ACORN asks first if it holds the only copy, such as a project you created from a template.

Files that arrive without a folder go into one named for today's date, such as `2026-12-29`. So do files that the workspace creates, such as the output of Convert.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;See what you loaded in the <a href="portfolio.md">portfolio</a>.</p>
