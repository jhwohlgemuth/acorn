# Check and convert metadata

The six pages under **Metadata** work the same way. Put content in the editor, choose options under **Settings**, and run the page's action. Results appear below the editor.

To fill the editor, paste text, open **Select content**, or select **Use example**. When the editor holds a file from the workspace, **Save** or <kbd>Ctrl</kbd>+<kbd>S</kbd> (<kbd>⌘</kbd>+<kbd>S</kbd> on a Mac) updates the copy in your browser. These pages do not upload your content.

| Page | Use it to |
| --- | --- |
| [Review](#review) | Validate a record, assess it against the FAIR principles, or measure how readable it is |
| [Format](#format) | Normalize a record's layout and vocabulary |
| [Discover](#discover-and-inspect) | Find persistent identifiers in any text |
| [Inspect](#discover-and-inspect) | Check one identifier and look up its citation |
| [Compare](#compare) | See what changed between two documents |
| [Convert](#convert) | Turn metadata from one standard or format into another |

## Review

Review has three tabs. **Metadata** validates a record against research activity data, DataCite, Citation File Format or another standard that you choose in **Settings**. **FAIR assessment** compares a record with the 41 indicators of the RDA FAIR Data Maturity Model. **Readability** scores prose.

![Results for an example with mistakes: 63 diagnostics, with the field, message and severity of each](../_assets/browser/review.webp)

**Use example** on the Metadata tab loads a record with deliberate mistakes, which is a quick way to see what the checks report. Each finding names the field and the problem. If a finding has a line number, select it to jump to that place in the editor. Suggestions and information do not make a record invalid.

The FAIR assessment uses only what is written in the record. It does not open links or look up identifiers, so a finding can mean that the evidence is missing from the record and not from the project. [FAIR evidence assessment](../concepts/fair-assessment.md) explains the findings.

## Format

Format normalizes research activity data, CFF, DataCite, Dublin Core, InvenioRDM and [ACRE](../concepts/acre.md) content, and shows the changes. If the editor holds a loaded file in the same format, the result is saved to that file in the workspace. **Undo** restores the earlier text. Comments in JSONC files are removed.

## Discover and Inspect

**Discover** finds DOIs, ORCIDs, ROR IDs and other [persistent identifiers](../concepts/persistent-identifiers.md) in text, and lists each one once in its standard form.

**Inspect** checks the form of a single identifier. A valid identifier may still not exist. For a DOI, Handle or arXiv identifier, **Look up** asks the registry where it leads and, for DOIs and arXiv identifiers, asks CiteAs for a citation. This is the one action on these pages that sends something from your device, and it sends only that identifier.

## Compare

Compare shows the difference between two documents as a unified text diff or as a JSON Patch. JSON Patch ignores the order of fields and the formatting, so it lists only changes in the data.

## Convert

Convert translates between research activity data, DataCite, RAiD and Dublin Core. Choose the standards and formats in **Settings**, or leave them on **Auto**. To change only the format of a file, such as JSON to YAML, choose **ANY** as the standard.

![Convert results with 48 loss warnings, each naming a field that has no equivalent in the target standard](../_assets/browser/convert.webp)

Standards do not cover the same information, so a conversion can lose some. Each warning names a field that was left out and why. Read the warnings before you use the result. The converted file is added to the workspace in a folder named for today's date, and the original stays as it was.

## Limits

| Content | Largest input |
| --- | --- |
| A record to review, format or convert | 256 KiB |
| Each side of a comparison | 128 KiB |
| Text for Discover or Readability | 16 KiB |
| One identifier | 2 KiB |

For larger files, use the [command line](../cli-reference/).

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;See how your records <a href="analyze.md">connect</a>.</p>
