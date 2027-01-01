# See connections

The pages under **Analyze** read the validated activities in the workspace. Validate your records in [Portfolio](./portfolio.md) first if a page is empty.

## Graph

**Graph** draws activities, projects, people, organizations and identifiers as points, and the relationships written in your records as lines.

![A graph of the sample activities with one activity selected, its neighbors highlighted and its details beside the graph](../_assets/browser/graph.webp)

Select a point to highlight what it connects to and read its details. Drag points to rearrange them, drag the background to move, and scroll to zoom. In **Settings** you can search, hide types of entities or relationships, and limit the graph to the neighborhood of your selection.

An **unresolved reference** is a link to a record that is not loaded. It may be a mistake in the record, or the other project may live in a repository that you have not opened.

The **Entities** and **Relationships** tabs list the same information as text. The download button saves the whole graph as Turtle, for use in linked-data tools.

## Geospatial

**Geospatial** places organizations on a map when a record names them by [ROR](https://ror.org) identifier.

![A world map with markers for the sample organizations in Japan, above a table of organizations](../_assets/browser/geospatial.webp)

Filter by project, organization or country. The table below the map lists the same organizations, so you do not need the map to use the page. The locations and the map images come with ACORN, and the page does not contact ROR or an online map service.

You can also load a CZML scene or a GPX flight log over the map, up to 2 MiB. It stays on your device and is not saved with the workspace.

## Code

The **Big-O** tab under **Code** compares how two algorithms grow, from expressions such as `O(n log n)` and `O(n^2)`. The **Overview** and **Quality** tabs are still under construction.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;<a href="oakley.md">Ask Oakley</a> to find connections for you.</p>
