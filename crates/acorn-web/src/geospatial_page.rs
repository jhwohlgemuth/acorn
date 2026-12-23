use crate::details::{self, Detail};
use crate::script;
use crate::ui::{Icon, Route};
use acorn_core::util::suffix;
use acorn_web::search::ui::SearchField;
use acorn_web::{
    geospatial::{self, CampaignSites, LocationIndex, Marker, Site, MARKER_LIMIT},
    research_index::ResearchIndex,
    search::{SearchOptions, SearchPattern},
    session::Workspace,
};
use alloc::collections::BTreeSet;
use dioxus::core::Task;
use dioxus::prelude::*;
use serde_json::Value;

/// Organization table rows added per frame after a page change, so no single task styles and lays out a whole 1,000-row page.
const ROW_CHUNK: usize = 100;
/// Retained ROR subset and the identifiers used to load it.
#[derive(Default)]
pub(crate) struct LocationIndexCache {
    identifiers: BTreeSet<String>,
    result: Option<Result<LocationIndex, String>>,
    request: u64,
}
/// The organization filters, applied to campaign sites too, so the table and the globe show the same sites.
pub(crate) struct SiteFilter<'a> {
    /// Compiled search; `None` (an invalid pattern) matches nothing, as it does for organizations.
    pub(crate) pattern: Option<&'a SearchPattern>,
    /// Project identifier, or empty for every project.
    pub(crate) project: &'a str,
    /// Country name, or empty for every country. Sites carry no country, so a country hides them all.
    pub(crate) country: &'a str,
}
#[derive(Clone, Default)]
pub(crate) struct MapPins {
    pub(crate) identifiers: BTreeSet<String>,
    selected: Option<String>,
}
#[component]
pub(crate) fn Geospatial() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let mut pins = use_context::<Signal<MapPins>>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let index = use_context::<Signal<LocationIndexCache>>();
    let mut search = use_signal(String::new);
    let search_options = use_signal(SearchOptions::default);
    let mut country = use_signal(String::new);
    let mut project = use_signal(String::new);
    let mut selected = use_signal(|| pins().selected);
    let expanded_projects = use_signal(|| None::<String>);
    let mut error = use_signal(String::new);
    let mut descending = use_signal(|| false);
    let mut marker_page = use_signal(|| 0_usize);
    let mut rows_shown = use_signal(|| (String::new(), ROW_CHUNK));
    let mut row_growth = use_signal(|| None::<Task>);
    // Memoized projections: selection, paging and each row chunk re-render the page without rebuilding the catalog,
    // the referenced identifiers or every marker; markers reuse the catalog instead of building their own.
    let catalog_memo = use_memo(move || ResearchIndex::from(&*workspace.read()));
    let requested_memo = use_memo(move || geospatial::referenced_identifiers(&workspace.read(), &pins.read().identifiers));
    let all_memo = use_memo(move || {
        index
            .read()
            .result
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .map(|index| {
                catalog_memo
                    .read()
                    .organization_markers(&workspace.read(), index, &pins.read().identifiers)
            })
            .unwrap_or_default()
    });
    let sites_memo = use_memo(move || CampaignSites::from(&*workspace.read()));
    use_effect(move || {
        reload_index(index, requested_memo(), false);
    });
    use_future(move || async move {
        let base = asset!("/assets/generated/geospatial").to_string();
        #[cfg(debug_assertions)]
        let module = option_env!("ACORN_MAP_DEV_URL")
            .map(|url| format!("{url}/src/main.tsx"))
            .unwrap_or_else(|| format!("{base}/map.js"));
        #[cfg(not(debug_assertions))]
        let module = format!("{base}/map.js");
        let css = if module.ends_with(".tsx") {
            String::new()
        } else {
            format!("{base}/map.css")
        };
        let mut channel = script::map_channel(&module, &css);
        while let Ok(event) = channel.recv::<Value>().await {
            if event.get("type").unwrap_or(&Value::Null) == "select" {
                let id = event.get("id").and_then(Value::as_str).map(str::to_owned);
                selected.set(id.clone());
                if let Some(marker) = all_memo.peek().iter().find(|marker| Some(&marker.id) == id.as_ref()) {
                    details::open(drawer, Detail::organization(marker));
                }
                if let Some(site) = sites_memo.peek().sites.iter().find(|site| Some(&site.id) == id.as_ref()) {
                    open_site(drawer, &workspace.peek(), site);
                }
            } else if event.get("type").unwrap_or(&Value::Null) == "error" {
                error.set(
                    event
                        .get("message")
                        .unwrap_or(&Value::Null)
                        .as_str()
                        .unwrap_or("Map unavailable. Use the table below.")
                        .into(),
                );
            }
        }
    });
    use_drop(move || {
        script::disconnect_map();
    });
    let data = index.read();
    let snapshot = workspace.read();
    let catalog = catalog_memo.read();
    let active_project = project();
    let active_project = if catalog.projects.iter().any(|item| item.id == active_project) {
        active_project
    } else {
        String::new()
    };
    let all = all_memo.read();
    let countries = all
        .iter()
        .filter_map(|marker| marker.location.as_ref().map(|location| location.country.clone()))
        .collect::<BTreeSet<_>>();
    let pattern = SearchPattern::with_options(&search(), search_options());
    let mut filtered = all
        .iter()
        .filter(|marker| {
            pattern
                .as_ref()
                .is_ok_and(|pattern| pattern.matches(&format!("{} {}", marker.name, marker.id)))
                && (country().is_empty() || marker.location.as_ref().is_some_and(|location| location.country == country()))
                && (active_project.is_empty() || marker.project_ids.contains(&active_project))
        })
        .cloned()
        .collect::<Vec<_>>();
    let sort = |left: &Marker, right: &Marker| {
        let order = left.name.cmp(&right.name).then(left.id.cmp(&right.id));
        if descending() {
            order.reverse()
        } else {
            order
        }
    };
    filtered.sort_by(sort);
    let total = filtered.len();
    let page_count = total.div_ceil(MARKER_LIMIT);
    let selected_position = filtered.iter().position(|marker| Some(&marker.id) == selected().as_ref());
    let selected_page = selected_position.map(|position| position / MARKER_LIMIT).unwrap_or(0);
    let requested_page = marker_page().min(page_count.saturating_sub(1));
    let current_page = if requested_page != 0 { requested_page } else { selected_page };
    let start = current_page.saturating_mul(MARKER_LIMIT);
    let end = start.saturating_add(MARKER_LIMIT).min(total);
    let visible = filtered.get(start..end).unwrap_or_default().to_vec();
    let campaign = sites_memo.read();
    let site_filter = SiteFilter {
        pattern: pattern.as_ref().ok(),
        project: &active_project,
        country: &country(),
    };
    let visible_sites = site_filter.sites(&campaign.sites, &catalog).into_iter().cloned().collect::<Vec<_>>();
    let selection = selected().filter(|id| visible.iter().any(|marker| &marker.id == id) || visible_sites.iter().any(|site| &site.id == id));
    let focused = visible.iter().find(|marker| Some(&marker.id) == selection.as_ref());
    let focused_site = visible_sites.iter().find(|site| Some(&site.id) == selection.as_ref()).cloned();
    let organization_noun = format!("organization{}", suffix(visible.len()));
    // Rows grow by `ROW_CHUNK` per frame for each new page or filter result; a selection keeps the rows already drawn.
    let page_key = format!(
        "{start}:{end}:{}:{}",
        visible.first().map_or("", |marker| marker.id.as_str()),
        visible.last().map_or("", |marker| marker.id.as_str())
    );
    let shown_rows = if rows_shown.read().0 == page_key {
        rows_shown.read().1
    } else {
        ROW_CHUNK
    };
    use_effect(use_reactive((&page_key, &visible.len()), move |(key, count)| {
        if let Some(task) = row_growth.write().take() {
            task.cancel();
        }
        rows_shown.set((key.clone(), ROW_CHUNK));
        let task = spawn(async move {
            let mut limit = ROW_CHUNK;
            while limit < count {
                script::next_frame().await;
                limit = limit.saturating_add(ROW_CHUNK);
                rows_shown.set((key.clone(), limit));
            }
        });
        row_growth.set(Some(task));
    }));
    let payload = geospatial::map_payload(&visible, &catalog.projects, &visible_sites, selection.as_deref());
    let skipped_label = match campaign.skipped.len() {
        | 1 => "1 spatial coverage entry is not on the map".to_owned(),
        | count => format!("{count} spatial coverage entries are not on the map"),
    };
    use_effect(use_reactive((&payload,), move |(payload,)| {
        script::update_map(&payload);
    }));
    rsx! {
        p { class: "lede", "Organizations from validated activities and selected ROR identifiers · local ROR lookup" }
        if snapshot.activities().is_empty() && pins().identifiers.is_empty() { div { class: "card empty", Icon { name: "globe" } h2 { "No validated activities" } p { "Load and validate research activities to explore their organization locations." } Link { to: Route::Page { page: "portfolio".into() }, "Open Portfolio →" } } }
        if !pins().identifiers.is_empty() {
            div { class: "map-pins actions",
                span { class: "small muted", "{pins().identifiers.len()} added from identifiers" }
                button { r#type: "button", onclick: move |_| { pins.set(MapPins::default()); selected.set(None); }, "Clear added locations" }
            }
        }
        // Always present, so a selection changes this panel's content rather than inserting an element ahead of the table, which would restyle every table row.
        div { class: "map-focus", role: "status", hidden: focused.is_none() && focused_site.is_none(),
            if let Some(site) = focused_site.clone() {
                Icon { name: "globe" }
                div { strong { "{site.title}" } small { "Campaign site · {site.record}" }
                    if let Some(aircraft) = &site.aircraft { small { "Aircraft: {aircraft}" } }
                    small { {[site.place.clone(), Some(format!("{:.4}, {:.4}", site.latitude, site.longitude))].into_iter().flatten().collect::<Vec<_>>().join(" · ")} }
                }
                button { r#type: "button", onclick: move |_| open_site(drawer, &workspace.read(), &site), "Inspect" }
            }
            if let Some(marker) = focused {
                {let detail = Detail::organization(marker); rsx! {
                    Icon { name: "globe" }
                    div { strong { "{marker.name}" } small { "{marker.id}" }
                        if !marker.project_ids.is_empty() { small { "Associated projects: {marker.project_ids.len()}" } }
                        if let Some(location) = &marker.location { small { "{location.country} · {location.latitude:.4}, {location.longitude:.4}" } }
                        else { small { if marker.resolved { "This ROR record has no usable coordinates in the local index." } else { "This ROR is not in the local index. No map location is available." } } }
                    }
                    button { r#type: "button", onclick: move |_| details::open(drawer, detail.clone()), "Inspect" }
                }}
            }
        }
        div { class: "options",
            label { class: "field", "Project" select { value: active_project, onchange: move |event| { project.set(event.value()); marker_page.set(0); selected.set(None); }, option { value: "", "All projects" } for item in &catalog.projects { option { value: "{item.id}", "{item.title}" } } } }
            SearchField { label: "Search organizations", placeholder: "Search name or ROR identifier…", query: search, options: search_options, error: pattern.as_ref().err().cloned() }
            label { class: "field", "Country" select { value: country(), onchange: move |event| { country.set(event.value()); marker_page.set(0); selected.set(None); }, option { value: "", "All countries" } for name in countries { option { value: "{name}", "{name}" } } } }
        }
        h2 { class: "section-heading", Icon { name: "globe" } "Organization locations" }
        div { id: "geospatial-map", class: "geospatial-map", hidden: !error().is_empty(), "aria-label": "Organization globe. The table below provides equivalent organization data." }
        if !error().is_empty() { p { role: "status", class: "status invalid", "{error}" } }
        match data.result.as_ref() {
            None => rsx! { p { role: "status", "Loading bundled organization locations…" } },
            Some(Err(message)) => rsx! { div { p { role: "alert", class: "error", "{message}" } button { r#type: "button", onclick: move |_| reload_index(index, geospatial::referenced_identifiers(&workspace.read(), &pins.read().identifiers), true), "Retry local index" } } },
            Some(Ok(index)) => rsx! {
                p { class: "small muted", "ROR {index.version} · {index.date} · {index.license}. Local NASA Black Marble imagery; no online map, terrain or registry services." }
                details { summary { "Dataset provenance" } p { a { href: index.source.clone(), target: "_blank", rel: "noopener noreferrer", "Pinned ROR data release ↗" } } p { class: "small digest", "Source JSON SHA-256: {index.source_sha256}" } a { href: asset!("/assets/geospatial/ROR_PROVENANCE.md"), "Generation and license details" } }
            },
        }
        if !campaign.sites.is_empty() || !campaign.skipped.is_empty() {
            h2 { class: "section-heading", Icon { name: "globe" } "Campaign sites" }
            if !campaign.sites.is_empty() {
                table { class: "organization-table site-table", caption { "{visible_sites.len()} of {campaign.sites.len()} campaign site{suffix(campaign.sites.len())}" }
                    thead { tr { th { scope: "col", "Site and record" } th { scope: "col", "Aircraft" } th { scope: "col", "Place" } th { scope: "col", "Coordinates" } } }
                    tbody { for site in visible_sites.iter() { {
                        let chosen = site.clone();
                        rsx! { tr {
                            td { button { "aria-pressed": selection.as_ref() == Some(&site.id), onclick: move |_| { selected.set(Some(chosen.id.clone())); open_site(drawer, &workspace.read(), &chosen); }, "{site.title}" } small { "{site.record}" } }
                            td { {site.aircraft.clone().unwrap_or_else(|| "None named".into())} }
                            td { {site.place.clone().unwrap_or_else(|| "Not named".into())} }
                            td { "{site.latitude:.4}, {site.longitude:.4}" }
                        } }
                    } } }
                }
                if visible_sites.is_empty() { p { class: "small muted", if country().is_empty() { "No campaign sites match this view." } else { "Campaign sites have no country; clear the country filter to show them." } } }
            }
            if !campaign.skipped.is_empty() {
                details { class: "site-skipped",
                    summary { "{skipped_label}" }
                    ul { for skipped in campaign.skipped.iter() { li { strong { "{skipped.title}" } " · {skipped.record} · " code { "{skipped.coverage}" } " — {skipped.reason}" } } }
                }
            }
        }
        p { "{catalog.projects.len()} projects · {all.len()} organizations · {all.iter().filter(|marker| !marker.resolved).count()} unresolved · {all.iter().filter(|marker| marker.resolved && marker.location.is_none()).count()} without coordinates" }
        if total > MARKER_LIMIT { div { class: "map-pages actions", role: "group", "aria-label": "Organization map pages",
            button { r#type: "button", disabled: current_page == 0, onclick: move |_| { marker_page.set(current_page.saturating_sub(1)); selected.set(None); }, "Previous organizations" }
            span { role: "status", "Showing {start + 1}–{end} of {total} matching organizations (page {current_page + 1} of {page_count}). The map and table show the same page." }
            button { r#type: "button", disabled: current_page + 1 >= page_count, onclick: move |_| { marker_page.set(current_page + 1); selected.set(None); }, "Next organizations" }
        } }
        if filtered.is_empty() && !all.is_empty() { div { class: "card empty", h2 { "No matching organizations" } p { "Try another search or reset the filters." } button { onclick: move |_| { search.set(String::new()); country.set(String::new()); project.set(String::new()); }, "Reset filters" } } }
        table { class: "organization-table", caption { "{visible.len()} visible {organization_noun} of {total} matching" }
            thead { tr { th { scope: "col", "aria-sort": if descending() { "descending" } else { "ascending" }, button { onclick: move |_| descending.toggle(), "Organization and projects" } } th { scope: "col", "Country" } th { scope: "col", "Coordinates" } th { scope: "col", "References" } } }
            tbody { for marker in visible.iter().take(shown_rows) { {
                let expanded = expanded_projects().as_ref() == Some(&marker.id);
                let titles = marker
                    .project_ids
                    .iter()
                    .take(if expanded { marker.project_ids.len() } else { 5 })
                    .filter_map(|id| catalog.projects.iter().find(|item| &item.id == id).map(|item| (item.id.clone(), item.title.clone())))
                    .collect::<Vec<_>>();
                rsx! { OrganizationRow { marker: marker.clone(), titles, pressed: selection.as_ref() == Some(&marker.id), expanded, catalog: catalog_memo, selected, expanded_projects } }
            } } }
        }
        if filtered.is_empty() && !snapshot.activities().is_empty() { p { "No referenced ROR organizations match this view." } }
    }
}
/// One organization table row.
/// Its props are compared, so a selection re-renders only the two rows whose pressed state changes, and organization or project details are built only when a row is clicked.
#[component]
fn OrganizationRow(
    marker: Marker,
    titles: Vec<(String, String)>,
    pressed: bool,
    expanded: bool,
    catalog: Memo<ResearchIndex>,
    selected: Signal<Option<String>>,
    expanded_projects: Signal<Option<String>>,
) -> Element {
    let drawer = use_context::<Signal<Option<Detail>>>();
    let mut selected = selected;
    let mut expanded_projects = expanded_projects;
    let chosen = marker.clone();
    let expand_id = marker.id.clone();
    rsx! {
        tr { td { button { "aria-pressed": pressed, onclick: move |_| { selected.set(Some(chosen.id.clone())); details::open(drawer, Detail::organization(&chosen)); }, "{marker.name}" } small { a { href: marker.id.clone(), target: "_blank", rel: "noopener noreferrer", "{marker.id}" } }
            if !marker.project_ids.is_empty() { small { "Projects ({marker.project_ids.len()}):" } for (project_id, title) in titles { button { r#type: "button", onclick: move |_| { if let Some(item) = catalog.read().projects.iter().find(|item| item.id == project_id) { details::open(drawer, Detail::from(item)); } }, "{title}" } }
                if marker.project_ids.len() > 5 { button { r#type: "button", onclick: move |_| expanded_projects.set(if expanded { None } else { Some(expand_id.clone()) }), if expanded { "Show fewer projects" } else { "Show all projects" } } }
            }
        }
            if let Some(location) = &marker.location { td { "{location.country}" } td { "{location.latitude:.4}, {location.longitude:.4}" } }
            else { td { "Not available" } td { if marker.resolved { "No coordinates" } else { "Not in local registry" } } }
            td { "{marker.references}" }
        }
    }
}
impl SiteFilter<'_> {
    /// Sites matching the filters, in record and coverage order. Search reads the title, place, aircraft and record path.
    pub(crate) fn sites<'s>(&self, sites: &'s [Site], catalog: &ResearchIndex) -> Vec<&'s Site> {
        sites
            .iter()
            .filter(|site| {
                let text = [
                    Some(site.title.as_str()),
                    site.place.as_deref(),
                    site.aircraft.as_deref(),
                    Some(site.record.as_str()),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
                let in_project = self.project.is_empty()
                    || catalog
                        .activities
                        .iter()
                        .any(|activity| activity.path == site.record && activity.project_id == self.project);
                self.pattern.is_some_and(|pattern| pattern.matches(&text)) && self.country.is_empty() && in_project
            })
            .collect()
    }
}
/// Open a campaign site's record in the details drawer.
fn open_site(drawer: Signal<Option<Detail>>, workspace: &Workspace, site: &Site) {
    if let Some(file) = workspace.files.iter().find(|file| file.path == site.record) {
        details::open(drawer, Detail::file(file, workspace));
    }
}
fn needs_index_load(cache: &LocationIndexCache, identifiers: &BTreeSet<String>, retry: bool) -> bool {
    retry || cache.identifiers != *identifiers || cache.result.is_none()
}
fn reload_index(mut cache: Signal<LocationIndexCache>, identifiers: BTreeSet<String>, retry: bool) {
    let (reload, serial) = {
        let state = cache.peek();
        (needs_index_load(&state, &identifiers, retry), state.request.saturating_add(1))
    };
    if reload {
        {
            let mut state = cache.write();
            state.identifiers = identifiers.clone();
            state.result = None;
            state.request = serial;
        }
        spawn(async move {
            let url = format!("{}/ror-locations.json", asset!("/assets/geospatial"));
            let worker = asset!("/assets/scripts/ror-index-worker.js").to_string();
            let result = script::load_ror_index(&url, &worker, &identifiers).await.map_err(|_| {
                "The bundled ROR location index could not load. Retry to read the local asset again; no online registry was contacted.".into()
            });
            if cache.peek().request == serial {
                let mut state = cache.write();
                state.result = Some(result);
            }
        });
    }
}
#[component]
pub(crate) fn RorMapButton(identifier: String) -> Element {
    let mut pins = use_context::<Signal<MapPins>>();
    let mut drawer = use_context::<Signal<Option<Detail>>>();
    let nav = use_navigator();
    let Some(id) = geospatial::canonical_ror(&identifier) else {
        return rsx! {};
    };
    rsx! {
        button { r#type: "button", class: "ror-map-button", "aria-label": "View on map", title: "Open in Geospatial using the local ROR location index",
            onclick: move |_| {
                let mut next = pins();
                next.identifiers.insert(id.clone());
                next.selected = Some(id.clone());
                pins.set(next);
                drawer.set(None);
                nav.push(Route::Page { page: "geospatial".into() });
            },
            Icon { name: "globe" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeMap;

    #[test]
    fn test_location_index_cache_reuses_matching_subset_and_retries_on_request() {
        let identifiers = BTreeSet::from(["https://ror.org/01qz5mb56".to_string()]);
        let index = LocationIndex {
            version: "test".into(),
            date: "test".into(),
            source: "test".into(),
            source_sha256: "test".into(),
            license: "test".into(),
            organizations: BTreeMap::new(),
        };
        let mut cache = LocationIndexCache {
            identifiers: identifiers.clone(),
            result: Some(Ok(index)),
            ..LocationIndexCache::default()
        };
        assert!(!needs_index_load(&cache, &identifiers, false));
        assert!(needs_index_load(&cache, &BTreeSet::new(), false));
        assert!(needs_index_load(&cache, &identifiers, true));
        cache.result = Some(Err("failed".into()));
        assert!(!needs_index_load(&cache, &identifiers, false));
        assert!(needs_index_load(&cache, &identifiers, true));
        cache.result = None;
        assert!(needs_index_load(&cache, &identifiers, false));
    }
}
