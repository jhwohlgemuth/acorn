"""Build the monthly review automation packages from the accepted instant flows.

Each package embeds the accepted action graphs (create, materialize, prepare,
finalize) under a Recurrence trigger.  The graphs keep every guard; only the
trigger plumbing changes:

* connector authentication -> ``@parameters('$authentication')``
* caller e-mail -> the connection owner, read from ``_api/web/currentuser``
* ``triggerBody()?['text'|'text_1']`` -> a stage input Compose
* ``Response`` -> ``Compose`` (a scheduled flow has no caller to answer)
"""
import json
import re
from pathlib import Path
from uuid import NAMESPACE_URL, uuid5
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parent
APPROVAL = ROOT.parent
SHAREPOINT = APPROVAL.parent
SOURCES = {
    'create': ROOT / 'sources' / 'create-batch-pa40-pa31.zip',
    'finalize': APPROVAL / 'acceptance' / 'finalize-pa40-unchanged-guard.zip',
    'materialize': APPROVAL / 'acceptance' / 'materializer-pa40-pa31-verified.zip',
    'prepare': APPROVAL / 'acceptance' / 'prepare-pa40-pa31.zip',
}
TEMPLATE = APPROVAL / 'exporter' / 'ApprovalGatedCombinedLogbookExportTESTONLY.zip'
TEAMS_TEMPLATE = SHAREPOINT / 'backup' / 'SponsorHighlightsSharePointNativeBackup20261027_20261027131412.zip'

SITE = 'https://ornl.sharepoint.com/sites/ResearchEnablement'
BATCHES = '2f405310-4681-40db-99ff-1bafd4b90676'
ITEMS = '47c8f476-1a5e-4658-9380-39bec3671a24'
RECEIPTS = '31a7f178-6729-4252-a2bc-e06a07838f5c'
REVIEWERS = 42
FINALIZERS = 43
EPOCH = '2026-11-13T16:00:00Z'
ZONE = 'Eastern Standard Time'
AUTH = "@parameters('$authentication')"
Q = "decodeUriComponent('%27')"
LOCAL = 'yyyy-MM-ddTHH:mm:ss'
UTC = 'yyyy-MM-ddTHH:mm:ssZ'
UNRESOLVED = (
    "@or(not(equals(item()?['ValidationState']?['Value'],'Valid')),"
    "not(or(equals(item()?['Decision']?['Value'],'Approve'),"
    "and(equals(item()?['Decision']?['Value'],'Exclude'),"
    "not(empty(trim(coalesce(item()?['DecisionReason'],''))))))))"
)
SP_HOST = {'apiId': '/providers/Microsoft.PowerApps/apis/shared_sharepointonline',
           'connectionName': 'shared_sharepointonline'}
TEAMS_HOST = {'apiId': '/providers/Microsoft.PowerApps/apis/shared_teams',
              'connectionName': 'shared_teams'}
SECURE = {'secureData': {'properties': ['inputs', 'outputs']}}
FLOWS = {
    'batch': '[BETA] ACORN Review - Create Monthly Batch',
    'finalize': '[BETA] ACORN Review - Finalize Monthly Batch',
    'reminder': '[BETA] ACORN Review - Send Review Reminder',
}


def after(*names):
    """Return a runAfter map that waits for each named action to succeed."""
    return {name: ['Succeeded'] for name in names}


def compose(value, run_after):
    """Return a Compose action."""
    return {'type': 'Compose', 'inputs': value, 'runAfter': run_after}


def sharepoint(operation, parameters, run_after):
    """Return a SharePoint connector action using the owner connection."""
    return {
        'type': 'OpenApiConnection',
        'inputs': {'host': {**SP_HOST, 'operationId': operation},
                   'parameters': {'dataset': SITE, **parameters},
                   'authentication': AUTH, 'retryPolicy': {'type': 'none'}},
        'runAfter': run_after,
        'runtimeConfiguration': SECURE,
    }


def rest(uri, run_after):
    """Return a SharePoint REST GET action."""
    return sharepoint('HttpRequest', {'parameters/method': 'GET', 'parameters/uri': uri,
                                      'parameters/headers': {'Accept': 'application/json;odata=nometadata'}},
                      run_after)


def items(table, query, run_after, top=5000):
    """Return a paged SharePoint GetItems action."""
    action = sharepoint('GetItems', {'table': table, **query, '$top': top}, run_after)
    action['runtimeConfiguration'] = {**SECURE, 'paginationPolicy': {'minimumItemCount': top}}
    return action


def equals_filter(column, expression):
    """Return an OData equality filter expression for a text column."""
    return f"@concat('{column} eq ',{Q},{expression},{Q})"


def query(source, where, run_after):
    """Return a Filter array action."""
    return {'type': 'Query', 'inputs': {'from': source, 'where': where}, 'runAfter': run_after}


def teams_message(recipient, html, run_after):
    """Return a Teams Flow bot chat message action."""
    return {
        'type': 'OpenApiConnection',
        'inputs': {'host': {**TEAMS_HOST, 'operationId': 'PostMessageToConversation'},
                   'parameters': {'poster': 'Flow bot', 'location': 'Chat with Flow bot',
                                  'body/recipient': recipient, 'body/messageBody': html},
                   'authentication': AUTH, 'retryPolicy': {'type': 'none'}},
        'runAfter': run_after,
    }


def notify(prefix, groups, html, run_after):
    """Return actions that message every member of the given SharePoint groups."""
    reads = {f'Read_group_{group}_{prefix}': rest(f'_api/web/sitegroups/getbyid({group})/users', run_after)
             for group in groups}
    union = 'union(' + ','.join(f"body('{name}')?['value']" for name in reads) + ')' if len(reads) > 1 \
        else f"body('{next(iter(reads))}')?['value']"
    members = f'Members_{prefix}'
    recipients = f'Recipients_{prefix}'
    return {
        **reads,
        members: query('@' + union, "@not(empty(item()?['Email']))", after(*reads)),
        recipients: {'type': 'Select', 'inputs': {'from': f"@body('{members}')", 'select': "@toLower(item()?['Email'])"},
                     'runAfter': after(members)},
        f'Message_each_{prefix}': {
            'type': 'Foreach', 'foreach': f"@union(body('{recipients}'),body('{recipients}'))",
            'actions': {f'Message_{prefix}': teams_message('@item()', html, {})},
            'runAfter': after(recipients),
        },
    }


def identity(run_after):
    """Return actions that resolve the connection owner as the stage caller."""
    return {
        'Read_automation_user': rest('_api/web/currentuser', run_after),
        'Automation_identity': compose("@toLower(last(split(body('Read_automation_user')?['LoginName'],'|')))",
                                       after('Read_automation_user')),
    }


def clock(run_after):
    """Return actions that compute the Eastern month boundaries in UTC."""
    month = f"startOfMonth(outputs('Local_now'),'{LOCAL}')"
    return {
        'Local_now': compose(f"@convertFromUtc(utcNow(),'{ZONE}','{LOCAL}')", run_after),
        'Month_start_utc': compose(f"@convertToUtc({month},'{ZONE}','{UTC}')", after('Local_now')),
        'Previous_month_start_utc': compose(
            f"@convertToUtc(subtractFromTime({month},1,'Month','{LOCAL}'),'{ZONE}','{UTC}')",
            after('Month_start_utc')),
    }


def load(name):
    """Return the flow definition inside an accepted package."""
    with ZipFile(SOURCES[name]) as package:
        path = next(item for item in package.namelist() if item.endswith('/definition.json'))
        return json.loads(package.read(path))['properties']['definition']['actions']


def rewrite(node, inputs):
    """Return a copy of an action graph with trigger plumbing replaced."""
    if isinstance(node, dict):
        kind = node.get('type')
        result = {key: rewrite(value, inputs) for key, value in node.items()}
        auth = node.get('authentication')
        if isinstance(auth, dict) and 'X-MS-APIM-Tokens' in json.dumps(auth):
            result['authentication'] = AUTH
        if kind == 'Response':
            result = {key: value for key, value in result.items() if key not in ('inputs', 'kind')}
            result.update(type='Compose', inputs=rewrite(node['inputs'].get('body'), inputs))
        return result
    if isinstance(node, list):
        return [rewrite(value, inputs) for value in node]
    if isinstance(node, str):
        text = node
        for field, action in sorted(inputs.items(), key=lambda pair: -len(pair[0])):
            text = text.replace(f"triggerBody()?['{field}']", f"outputs('{action}')")
        return text
    return node


def callers(node):
    """Point every Caller_email Compose at the automation identity, in place."""
    for key, value in node.items():
        if key.startswith('Caller_email') and value.get('type') == 'Compose':
            value['inputs'] = "@outputs('Automation_identity')"
        for child in ('actions',):
            if child in value:
                callers(value[child])
        if 'else' in value:
            callers(value['else'].get('actions', {}))
    return node


def stage(name, inputs, run_after):
    """Return (initializers, actions, sinks) for one accepted graph inlined at the flow's top level.

    The graph is not wrapped in a Scope: the accepted graphs already reach the
    designer's nesting limit, so any extra container breaks the import.
    """
    graph = callers(rewrite(load(name), inputs))
    graph.pop('Compose', None)
    initializers = {key: value for key, value in graph.items() if value['type'] == 'InitializeVariable'}
    body = {key: value for key, value in graph.items() if key not in initializers}
    for value in body.values():
        kept = {key: state for key, state in value.get('runAfter', {}).items() if key in body}
        value['runAfter'] = kept or dict(run_after)
    chained = list(initializers)
    for previous, key in zip([None] + chained, chained):
        initializers[key]['runAfter'] = after(previous) if previous else {}
    upstream = {key for value in body.values() for key in value['runAfter']}
    sinks = [key for key in body if key not in upstream]
    return initializers, body, sinks


def guard(name, expression, reason, run_after, otherwise=None):
    """Return an If that ends the run as Succeeded when its expression is false."""
    otherwise = otherwise or {}
    last = list(otherwise)[-1] if otherwise else None
    skip = f'Skip_{name}'
    return {name: {
        'type': 'If', 'runAfter': run_after, 'expression': expression, 'actions': {},
        'else': {'actions': {
            **otherwise,
            skip: compose(reason, after(last) if last else {}),
            f'Stop_{name}': {'type': 'Terminate', 'inputs': {'runStatus': 'Succeeded'}, 'runAfter': after(skip)},
        }},
    }}


def chain(initializers):
    """Return the last initializer name, or None."""
    return list(initializers)[-1] if initializers else None


def batch_flow():
    """Return the Monthly Batch actions: create and fill last month's batch, then notify reviewers."""
    create_init, create, create_sinks = stage('create', {'text': 'Window_start', 'text_1': 'Window_end'},
                                              after('Has_new_month'))
    fill_init, fill, fill_sinks = stage('materialize', {'text': 'Created_batch_id'}, after('Created_batch_id'))
    assert not create_init and not fill_init
    latest = "first(body('Latest_batch')?['value'])?['PeriodEndUtc']"
    period_key = "concat('review-v1|',outputs('Window_start'),'|',outputs('Window_end'))"
    html = ("<p>ACORN // Sponsor Highlights review</p><h2>Monthly review batch is ready</h2>"
            "<p><strong>Period (UTC)</strong><br>@{outputs('Window_start')} to @{outputs('Window_end')}</p>"
            "<p><strong>Items</strong><br>@{first(body('Read_ready_batch')?['value'])?['ItemCount']}</p>"
            "<p>Open the ACORN reviewer app and decide every item before the 15th. "
            "Finalize runs automatically once every item is resolved.</p>")
    return {
        **identity({}),
        **clock(after('Automation_identity')),
        'Latest_batch': items(BATCHES, {'$filter': f"@concat('PeriodStartUtc lt ',{Q},outputs('Month_start_utc'),{Q})",
                                        '$orderby': 'PeriodEndUtc desc'}, after('Previous_month_start_utc'), top=1),
        'Window_start': compose(
            f"@if(and(greater(length(body('Latest_batch')?['value']),0),"
            f"greater(ticks({latest}),ticks(outputs('Previous_month_start_utc')))),"
            f"formatDateTime({latest},'{UTC}'),outputs('Previous_month_start_utc'))", after('Latest_batch')),
        'Window_end': compose("@outputs('Month_start_utc')", after('Window_start')),
        'Window_receipts': items(RECEIPTS, {
            '$filter': f"@concat('Created ge ',{Q},outputs('Window_start'),{Q},' and Created lt ',{Q},"
                       f"outputs('Window_end'),{Q})"}, after('Window_end'), top=1),
        **guard('Has_new_month', {'and': [
            {'less': ["@ticks(outputs('Window_start'))", "@ticks(outputs('Window_end'))"]},
            {'greater': ["@length(body('Window_receipts')?['value'])", 0]}]},
            'No new receipts in the closed month window.', after('Window_receipts')),
        **create,
        'Find_created_batch': items(BATCHES, {'$filter': equals_filter('PeriodKey', period_key)},
                                    after(*create_sinks), top=2),
        'Created_batch_id': compose("@first(body('Find_created_batch')?['value'])?['BatchId']",
                                    after('Find_created_batch')),
        **fill,
        'Read_ready_batch': items(BATCHES, {'$filter': equals_filter('BatchId', "outputs('Created_batch_id')")},
                                  after(*fill_sinks), top=2),
        **notify('batch', [REVIEWERS], html, after('Read_ready_batch')),
    }


def reminder_flow():
    """Return the Review Reminder actions: message reviewers when Ready batches have open items."""
    line = ("@concat('<li>',coalesce(items('For_each_ready_batch')?['Title'],items('For_each_ready_batch')?['BatchId']),"
            "': ',string(length(body('Unresolved_items'))),' of ',string(length(body('Read_batch_items')?['value'])),"
            "' items still need a decision</li>')")
    html = ("<p>ACORN // Sponsor Highlights review</p><h2>Review reminder</h2>"
            "<ul>@{join(variables('ReminderLines'),'')}</ul>"
            "<p>Finalize runs on the 15th (03:00 ET) and retries daily until every item is resolved.</p>")
    return {
        'Initialize_reminder_lines': {'type': 'InitializeVariable', 'runAfter': {},
                                      'inputs': {'variables': [{'name': 'ReminderLines', 'type': 'array', 'value': []}]}},
        'Read_batches': items(BATCHES, {'$orderby': 'PeriodEndUtc asc'}, after('Initialize_reminder_lines'), top=500),
        'Ready_batches': query("@body('Read_batches')?['value']",
                               f"@and(equals(item()?['State']?['Value'],'Ready'),"
                               f"greaterOrEquals(ticks(item()?['PeriodStartUtc']),ticks('{EPOCH}')))",
                               after('Read_batches')),
        'For_each_ready_batch': {
            'type': 'Foreach', 'foreach': "@body('Ready_batches')", 'runAfter': after('Ready_batches'),
            'runtimeConfiguration': {'concurrency': {'repetitions': 1}},
            'actions': {
                'Read_batch_items': items(ITEMS, {'$filter': equals_filter('BatchId', "items('For_each_ready_batch')?['BatchId']")}, {}),
                'Unresolved_items': query("@body('Read_batch_items')?['value']", UNRESOLVED, after('Read_batch_items')),
                'Has_unresolved': {
                    'type': 'If', 'runAfter': after('Unresolved_items'),
                    'expression': {'greater': ["@length(body('Unresolved_items'))", 0]},
                    'actions': {'Add_reminder_line': {'type': 'AppendToArrayVariable', 'runAfter': {},
                                                      'inputs': {'name': 'ReminderLines', 'value': line}}},
                    'else': {'actions': {}},
                },
            },
        },
        'Needs_reminder': {
            'type': 'If', 'runAfter': after('For_each_ready_batch'),
            'expression': {'greater': ["@length(variables('ReminderLines'))", 0]},
            'actions': notify('reminder', [REVIEWERS], html, {}),
            'else': {'actions': {'Skip_no_open_items': compose('Every Ready batch is fully decided.', {})}},
        },
    }


def finalize_flow():
    """Return the Monthly Finalize actions: prepare and finalize the oldest due batch once fully decided."""
    prepare_init, prepare, prepare_sinks = stage('prepare', {'text': 'Target_batch_id'}, after('All_resolved'))
    commit_init, commit, commit_sinks = stage('finalize', {'text': 'Finalize_request'}, after('Finalize_request'))
    initializers = {**prepare_init, **commit_init}
    names = list(initializers)
    for previous, key in zip([None] + names, names):
        initializers[key]['runAfter'] = after(previous) if previous else {}
    target = "first(body('Due_batches'))"
    done_html = ("<p>ACORN // Sponsor Highlights review</p><h2>Monthly batch finalized</h2>"
                 f"<p><strong>Batch</strong><br>@{{coalesce({target}?['Title'],{target}?['BatchId'])}}</p>"
                 "<p>The approved manifest is frozen. The gated logbook export publishes it on its next run.</p>")
    nag_html = ("<p>ACORN // Sponsor Highlights review</p><h2>Finalize is waiting on review</h2>"
                f"<p><strong>Batch</strong><br>@{{coalesce({target}?['Title'],{target}?['BatchId'])}}</p>"
                "<p><strong>Still undecided</strong><br>@{length(body('Unresolved_target'))} of "
                "@{length(body('Read_target_items')?['value'])} items</p>"
                "<p>Finalize retries every day at 03:00 ET until every item is approved or excluded with a reason.</p>")
    last = chain(initializers)
    first = after(last) if last else {}
    return {
        **initializers,
        **identity(first),
        **clock(after('Automation_identity')),
        'Cutoff_utc': compose("@if(greaterOrEquals(dayOfMonth(outputs('Local_now')),15),"
                              f"utcNow('{UTC}'),outputs('Month_start_utc'))", after('Previous_month_start_utc')),
        'Read_batches': items(BATCHES, {'$orderby': 'PeriodEndUtc asc'}, after('Cutoff_utc'), top=500),
        'Due_batches': query("@body('Read_batches')?['value']",
                             f"@and(equals(item()?['State']?['Value'],'Ready'),"
                             f"greaterOrEquals(ticks(item()?['PeriodStartUtc']),ticks('{EPOCH}')),"
                             "less(ticks(item()?['Created']),ticks(outputs('Cutoff_utc'))),"
                             "lessOrEquals(ticks(item()?['PeriodEndUtc']),ticks(utcNow())))",
                             after('Read_batches')),
        **guard('Has_due_batch', {'greater': ["@length(body('Due_batches'))", 0]},
                'No Ready batch is due for finalize.', after('Due_batches')),
        'Target_batch_id': compose(f"@{target}?['BatchId']", after('Has_due_batch')),
        'Read_target_items': items(ITEMS, {'$filter': equals_filter('BatchId', "outputs('Target_batch_id')")},
                                   after('Target_batch_id'), top=5000),
        'Unresolved_target': query("@body('Read_target_items')?['value']", UNRESOLVED, after('Read_target_items')),
        **guard('All_resolved', {'equals': ["@length(body('Unresolved_target'))", 0]},
                'Batch still has undecided items; reviewers were reminded.', after('Unresolved_target'),
                notify('waiting', [REVIEWERS], nag_html, {})),
        **prepare,
        'Finalize_request': compose("@concat(outputs('Target_batch_id'),'|',outputs('Candidate_run_id_PA37A'))",
                                    after(*prepare_sinks)),
        **commit,
        **notify('finalized', [REVIEWERS, FINALIZERS], done_html, after(*commit_sinks)),
    }


RECURRENCE = {
    'batch': {'frequency': 'Month', 'interval': 1, 'startTime': '2027-01-01T02:00:00', 'timeZone': ZONE},
    'finalize': {'frequency': 'Day', 'interval': 1, 'startTime': '2026-12-08T03:00:00', 'timeZone': ZONE},
    'reminder': {'frequency': 'Month', 'interval': 1, 'startTime': '2026-12-10T09:00:00', 'timeZone': ZONE},
}
FILES = {'batch': 'review-monthly-batch.zip', 'finalize': 'review-monthly-finalize.zip',
         'reminder': 'review-reminder.zip'}
BUILDERS = {'batch': batch_flow, 'finalize': finalize_flow, 'reminder': reminder_flow}


def siblings(actions, key):
    """Fail when a runAfter names an action outside its own container."""
    for name, action in actions.items():
        stray = set(action.get('runAfter', {})) - set(actions)
        assert not stray, (key, name, stray)
        siblings(action.get('actions', {}), key)
        siblings(action.get('else', {}).get('actions', {}), key)


# Power Automate counts top-level actions as level 0 and rejects level 9; the accepted
# materializer reaches level 8 there, which is 9 on this 1-based count.
MAX_DEPTH = 9


def depth(actions, level=1):
    """Return the deepest action level, counting a top-level action as level 1."""
    deepest = level if actions else level - 1
    for action in actions.values():
        deepest = max(deepest, depth(action.get('actions', {}), level + 1),
                      depth(action.get('else', {}).get('actions', {}), level + 1))
    return deepest


def walk(actions):
    """Yield (name, action) for every action in a graph."""
    for name, action in actions.items():
        yield name, action
        yield from walk(action.get('actions', {}))
        yield from walk(action.get('else', {}).get('actions', {}))


def validate(key, actions):
    """Fail when a rewritten graph still depends on an instant trigger or breaks references."""
    text = json.dumps(actions)
    leftovers = [token for token in ('triggerBody', 'triggerOutputs', 'X-MS-APIM-Tokens', 'x-ms-user-email')
                 if token in text]
    assert not leftovers, (key, leftovers)
    siblings(actions, key)
    assert depth(actions) <= MAX_DEPTH, (key, depth(actions))
    names = [name for name, _ in walk(actions)]
    duplicates = sorted({name for name in names if names.count(name) > 1})
    assert not duplicates, (key, duplicates)
    known = set(names)
    referenced = set(re.findall(r"(?:outputs|body|actions|items)\('([^']+)'\)", text))
    missing = sorted(referenced - known)
    assert not missing, (key, missing)
    for name, action in walk(actions):
        assert action['type'] not in ('Response',), (key, name)
        if action['type'] == 'InitializeVariable':
            assert name in actions, (key, name, 'initializer must be top level')
    variables = set(re.findall(r"variables\('([^']+)'\)", text))
    declared = {variable['name'] for _, action in walk(actions) if action['type'] == 'InitializeVariable'
                for variable in action['inputs']['variables']}
    assert variables <= declared, (key, variables - declared)
    return len(names)


def teams_resources():
    """Return the Teams api and connection manifest resources from the sanitized backup."""
    with ZipFile(TEAMS_TEMPLATE) as package:
        manifest = json.loads(package.read('manifest.json'))
    return {key: value for key, value in manifest['resources'].items()
            if 'teams' in json.dumps(value.get('details', {})) or value.get('name') == 'shared_teams'}


def package(key, actions):
    """Write one native import package and return its path."""
    with ZipFile(TEMPLATE) as source:
        files = {name: source.read(name) for name in source.namelist()}
    definition_path = next(path for path in files if path.endswith('/definition.json'))
    old_id = definition_path.split('/')[2]
    new_id = str(uuid5(NAMESPACE_URL, 'ACORN-review-automation/' + key))
    flow = json.loads(files[definition_path])
    flow['name'] = new_id
    flow['id'] = '/providers/Microsoft.Flow/flows/' + new_id
    flow['properties']['displayName'] = FLOWS[key]
    flow['properties']['flowFailureAlertSubscribed'] = True
    flow['properties']['connectionReferences']['shared_teams'] = {
        'connectionName': 'shared-teams-owner', 'source': 'Embedded',
        'id': '/providers/Microsoft.PowerApps/apis/shared_teams', 'tier': 'NotSpecified', 'apiName': 'teams',
        'isProcessSimpleApiReferenceConversionAlreadyDone': False}
    definition = flow['properties']['definition']
    definition['actions'] = actions
    definition['triggers'] = {'Recurrence': {
        'type': 'Recurrence', 'recurrence': RECURRENCE[key], 'evaluatedRecurrence': RECURRENCE[key],
        'runtimeConfiguration': {'concurrency': {'runs': 1}}}}
    teams = teams_resources()
    api_id = next(k for k, v in teams.items() if v['type'] == 'Microsoft.PowerApps/apis')
    connection_id = next(k for k, v in teams.items() if v['type'] == 'Microsoft.PowerApps/apis/connections')
    manifest = json.loads(files['manifest.json'])
    resource = manifest['resources'].pop(old_id)
    resource['details']['displayName'] = FLOWS[key]
    resource['suggestedCreationType'] = 'New'
    resource['dependsOn'] = resource['dependsOn'] + [api_id, connection_id]
    manifest['resources'] = {new_id: resource, **manifest['resources'], **teams}
    manifest['details']['displayName'] = FLOWS[key]
    folder = f'Microsoft.Flow/flows/{new_id}/'
    maps = {
        'apisMap.json': {'shared_sharepointonline': '9335480b-cee5-4c2d-8f55-1fdfe97b2d75', 'shared_teams': api_id},
        'connectionsMap.json': {'shared_sharepointonline': '98119414-82af-4ae7-9bdc-2aeb47eb2305',
                                'shared_teams': connection_id},
    }
    output = {
        'manifest.json': manifest,
        'Microsoft.Flow/flows/manifest.json': {'packageSchemaVersion': '1.0', 'flowAssets': {'assetPaths': [new_id]}},
        folder + 'definition.json': flow,
        **{folder + name: value for name, value in maps.items()},
    }
    path = ROOT / FILES[key]
    with ZipFile(path, 'w', ZIP_DEFLATED) as target:
        for name in sorted(output):
            target.writestr(name, json.dumps(output[name], indent=2) + '\n')
    (ROOT / path.with_suffix('.definition.json').name).write_text(json.dumps(definition, indent=2) + '\n')
    return path


def main():
    """Build, validate and package all three scheduled flows."""
    for key, builder in sorted(BUILDERS.items()):
        actions = builder()
        count = validate(key, actions)
        print(f'{package(key, actions).name}: {count} actions')


if __name__ == '__main__':
    main()
