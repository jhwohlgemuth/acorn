"""Replay fixture state in the isolated debug Mac app and capture its real window."""
import hashlib
import json
import os
import plistlib
import runpy
import signal
import subprocess
import sys
import time
from pathlib import Path

SCRIPTS = Path(__file__).parent
capture = runpy.run_path(str(SCRIPTS / 'macos-capture.py'))['capture']
wait_ready = runpy.run_path(str(SCRIPTS / 'linux-probe.py'))['wait_ready']


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


class Fixture:
    def __init__(self, bundle, directory):
        self.directory = directory
        self.sequence = 0
        directory.mkdir(mode=0o700)
        info = plistlib.loads((bundle / 'Contents/Info.plist').read_bytes())
        if info['CFBundleIdentifier'] != 'gov.ornl.acorn.visual-fixtures':
            raise ValueError('Only the isolated fixture identity is allowed')
        self.log = (directory / 'application.log').open('w')
        self.executable = str(bundle / 'Contents/MacOS' / info['CFBundleExecutable'])
        self.process = subprocess.Popen(['open', '-n', '-W', '-a', str(bundle), '--env', 'ACORN_VISUAL_FIXTURE_DIRECTORY=' + str(directory), '--stdout', str(directory / 'native.stdout.log'), '--stderr', str(directory / 'native.stderr.log')], stdout=self.log, stderr=subprocess.STDOUT)

    def read(self, path):
        if self.process.poll() is not None:
            raise RuntimeError('Fixture application exited: ' + (self.directory / 'application.log').read_text())
        if (self.directory / 'failure.json').exists():
            raise RuntimeError((self.directory / 'failure.json').read_text())
        try:
            return json.loads(path.read_text()) if path.exists() else None
        except json.JSONDecodeError:
            return None

    def execute(self, script, args=None, size=None, position=None, focus=False):
        self.sequence += 1
        identifier = self.sequence
        wrapped = '(() => { const arguments=' + json.dumps(args or []) + ';try{return {ok:true,value:(()=>{' + script + '})()}}catch(error){return {ok:false,error:String(error)}}})()'
        request = {'id': identifier, 'script': wrapped, 'size': size, 'position': position, 'focus': focus}
        temporary = self.directory / 'request.tmp'
        temporary.write_text(json.dumps(request))
        temporary.rename(self.directory / 'request.json')
        destination = self.directory / ('response-' + str(identifier) + '.json')
        wait_ready(lambda: self.read(destination), 'native eval callback')
        response = self.read(destination)
        if response['id'] != identifier:
            raise RuntimeError('Fixture response ID differs')
        result = json.loads(response['result'])
        if not result or not result.get('ok'):
            raise RuntimeError('Native script failed: ' + json.dumps(result))
        return result.get('value')

    def asynchronous(self, script):
        self.execute('window.__mth_async={done:false};(async()=>{' + script + '})().then(value=>window.__mth_async={done:true,value},error=>window.__mth_async={done:true,error:String(error)});return true;')
        wait_ready(lambda: self.execute('return window.__mth_async?.done', focus=True), 'native async fixture')
        result = self.execute('const value=window.__mth_async;delete window.__mth_async;return value')
        if 'error' in result:
            raise RuntimeError(result['error'])
        return result.get('value')

    def close(self):
        if self.process.poll() is None:
            processes = subprocess.check_output(['ps', '-axo', 'pid=,comm='], text=True)
            matching = [int(row.strip().split(None, 1)[0]) for row in processes.splitlines() if row.strip().split(None, 1)[-1] == self.executable]
            for pid in matching:
                os.kill(pid, signal.SIGTERM)
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        self.log.close()


def probe(configuration):
    output = Path(configuration['output']).resolve()
    output.mkdir(parents=True, exist_ok=False)
    bundle = Path(configuration['bundle']).resolve(strict=True)
    processes = subprocess.check_output(['ps', '-axo', 'pid=,comm='], text=True)
    for sibling in bundle.parent.glob('ACORN Visual Fixtures*.app'):
        executable = str(sibling / 'Contents/MacOS/acorn-desktop')
        if any(row.strip().split(None, 1)[-1] == executable for row in processes.splitlines()):
            raise RuntimeError('Close the existing isolated fixture application before capturing: ' + str(sibling))
    for name in ['macos-probe.py', 'macos-capture.py', 'macos-window-list.swift', 'native-responses.js', 'compare-macos-probes.mjs']:
        (output / name).write_bytes((SCRIPTS / name).read_bytes())
    (output / 'configuration.json').write_text(json.dumps(configuration, indent=2) + '\n')
    for name in ['Cargo.toml', 'src/main.rs', 'src/visual_fixtures/mod.rs']:
        destination = output / 'native-fixture-source' / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes((SCRIPTS.parents[1] / name).read_bytes())
    window_list = output / 'macos-window-list'
    subprocess.run(['swiftc', str(SCRIPTS / 'macos-window-list.swift'), '-o', str(window_list)], check=True)
    profiles = []
    for scene in configuration['scenes']:
        for repetition in range(3):
            directory = output / scene['id'] / str(repetition)
            directory.mkdir(parents=True)
            fixture = Fixture(bundle, directory / 'control')
            try:
                wait_ready(lambda: fixture.read(fixture.directory / 'ready.json'), 'isolated native startup')
                ready = fixture.read(fixture.directory / 'ready.json')
                if ready['profile'] in profiles:
                    raise RuntimeError('Native profile was reused')
                profiles.append(ready['profile'])
                actual = fixture.execute('return {width:innerWidth,height:innerHeight};', size=[scene['width'], scene['height']], position=[100, 50], focus=True)
                if actual != {'width': scene['width'], 'height': scene['height']}:
                    fixture.execute('return true;', size=[2 * scene['width'] - actual['width'], 2 * scene['height'] - actual['height']], position=[100, 50], focus=True)
                wait_ready(lambda: fixture.execute('return innerWidth===arguments[0]&&innerHeight===arguments[1]', [scene['width'], scene['height']]), 'exact native viewport')
                wait_ready(lambda: fixture.execute("return Boolean(document.querySelector('.workspace')&&window.acornWorkspace)"), 'native production application')
                fixture.asynchronous("await document.fonts.ready;await Promise.all([...document.images].map(image=>image.decode()));return true;")
                fixture.execute("localStorage.setItem('acorn.theme.v1',arguments[0]);localStorage.setItem('acorn.grid.accent.v1',arguments[3]);localStorage.setItem('acorn.syntax.theme.v1','auto');localStorage.setItem('acorn.tour.completed.v1','true');localStorage.setItem('acorn.workspace.fallback.v1',JSON.stringify({schema:1,workspace:arguments[1]}));window.__mth_navigation_pending=true;setTimeout(()=>location.href=arguments[2],0);return true;", [scene['theme'], configuration['workspace'], scene['route'], scene.get('accent', 'tron')])
                wait_ready(lambda: fixture.execute("return !window.__mth_navigation_pending&&location.pathname===arguments[0]&&document.querySelector('.workspace')?.dataset.theme===arguments[1]&&Boolean(window.acornWorkspace)", [scene['route'], scene['theme']]), 'requested native scene')
                for label in scene.get('summaries', []):
                    fixture.execute("const matches=[...document.querySelectorAll('summary')].filter(e=>e.textContent.trim().toLowerCase()===arguments[0].toLowerCase());if(matches.length!==1)throw Error('Ambiguous disclosure');matches[0].click();", [label])
                if scene.get('responses'):
                    fixture.execute((SCRIPTS / 'native-responses.js').read_text() + '\nreturn window.installNativeResponses(arguments[0]);', [{'responses': scene['responses']}])
                    if fixture.asynchronous("return await window.__TAURI__.core.invoke('__mth_fixture_probe');") != {'intercepted': True}:
                        raise RuntimeError('Native interception not verified')
                for command in scene.get('waitForCalls', []):
                    wait_ready(lambda: fixture.execute('return window.acornVisualFixture.calls.some(call=>call.command===arguments[0])', [command]), 'configured background native call')
                if scene.get('steps') and not scene.get('responses'):
                    raise ValueError('Operation steps require synthetic responses')
                for step in scene.get('steps', []):
                    if step['action'] == 'wait':
                        wait_ready(lambda: fixture.execute("return arguments[0].selector?Boolean(document.querySelector(arguments[0].selector)):document.body.textContent.includes(arguments[0].text)", [step]), 'fixture state')
                    else:
                        fixture.execute("const s=arguments[0],root=s.group?document.querySelector('[role=group][aria-label='+JSON.stringify(s.group)+']'):document;if(!root)throw Error('Missing group');const matches=s.selector?[...root.querySelectorAll(s.selector)]:[...root.querySelectorAll(s.action==='summary'?'summary':'button')].filter(e=>e.textContent.trim()===s.name);if(matches.length!==1||matches[0].disabled)throw Error('Missing, ambiguous or disabled target');const e=matches[0];if(s.action==='click'||s.action==='summary')e.click();else if(s.action==='fill'){e.value=s.value;e.dispatchEvent(new Event('input',{bubbles:true}));}else if(s.action==='select'){e.value=s.value;e.dispatchEvent(new Event('change',{bubbles:true}));}else throw Error('Unknown fixture action');", [step])
                if scene.get('responses'):
                    calls = fixture.execute('return {calls:window.acornVisualFixture.calls,blocked:window.acornVisualFixture.blocked}')
                    if calls['blocked'] or [c['command'] for c in calls['calls']] != scene['expectedCalls']:
                        raise RuntimeError('Unexpected native command sequence: ' + json.dumps(calls))
                    (directory / 'native-responses.json').write_text(json.dumps(calls, indent=2) + '\n')
                if scene.get('scrollTo'):
                    fixture.execute("const e=document.querySelector(arguments[0]);if(!e)throw Error('Missing scroll target');e.scrollIntoView({block:'start'});", [scene['scrollTo']])
                fixture.execute('return true;', focus=True)
                wait_ready(lambda: fixture.execute("return document.visibilityState==='visible'&&document.hasFocus()", focus=True), 'visible focused native window')
                settled = fixture.asynchronous("await Promise.all([...document.images].map(image=>image.decode()));await document.fonts.ready;await new Promise(requestAnimationFrame);for(const animation of document.getAnimations()){if(animation instanceof CSSTransition)animation.finish();else{animation.pause();animation.currentTime=0;}}await new Promise(requestAnimationFrame);const geometry=()=>JSON.stringify([...document.images].filter(e=>e.getClientRects().length).map(e=>e.getBoundingClientRect().toJSON()));let previous=geometry(),quietSince=performance.now();await new Promise(resolve=>{const frame=now=>{const current=geometry();if(current!==previous){previous=current;quietSince=now;}if(now-quietSince>=750)resolve();else requestAnimationFrame(frame);};requestAnimationFrame(frame);});return {fonts:document.fonts.status,imageGeometryQuietMs:750};")
                observed = fixture.execute("return {native:Boolean(window.__TAURI_INTERNALS__),url:location.href,theme:document.querySelector('.workspace').dataset.theme,viewport:{width:innerWidth,height:innerHeight,dpr:devicePixelRatio},focus:document.activeElement?.outerHTML,visibility:document.visibilityState,images:[...document.images].map(e=>({src:e.currentSrc,bounds:e.getBoundingClientRect().toJSON(),transform:getComputedStyle(e).transform,filter:getComputedStyle(e).filter})),html:document.documentElement.outerHTML}")
                if not observed['native']:
                    raise RuntimeError('Expected actual native bridge')
                (directory / 'rendered.html').write_text(observed.pop('html'))
                (directory / 'observed.json').write_text(json.dumps({'ready': ready, 'settled': settled, 'observed': observed, 'sourceSha256': configuration['sourceSha256'], 'protocolSha256': digest(__file__)}, indent=2) + '\n')
                settling = directory / 'settling'
                settling.mkdir()
                frames = []
                consecutive = 0
                for frame in range(12):
                    image_path = settling / (str(frame) + '.png')
                    fixture.execute('return true;', focus=True)
                    wait_ready(lambda: fixture.execute("return document.visibilityState==='visible'&&document.hasFocus()", focus=True), 'visible capture window')
                    capture(bundle, image_path, window_list)
                    image_hash = digest(image_path)
                    consecutive = consecutive + 1 if frames and frames[-1]['sha256'] == image_hash else 1
                    frames.append({'path': str(image_path.relative_to(directory)), 'sha256': image_hash})
                    if consecutive >= 3:
                        break
                else:
                    raise RuntimeError('Native window pixels did not settle in twelve captures')
                (directory / 'capture.png').write_bytes(image_path.read_bytes())
                metadata = json.loads(Path(str(image_path) + '.json').read_text())
                metadata['settlingCaptures'] = frames
                metadata['readiness'] = 'three consecutive original-window PNG byte matches'
                (directory / 'capture.png.json').write_text(json.dumps(metadata, indent=2) + '\n')
                if scene.get('responses'):
                    final_calls = fixture.execute('return {calls:window.acornVisualFixture.calls,blocked:window.acornVisualFixture.blocked}')
                    if final_calls != calls:
                        raise RuntimeError('Native calls changed during capture: ' + json.dumps(final_calls))
            except Exception:
                try:
                    state = fixture.execute("return {url:location.href,ready:document.readyState,visibility:document.visibilityState,fonts:document.fonts.status,focus:document.hasFocus(),pending:window.__mth_async,images:[...document.images].map(i=>({complete:i.complete,width:i.naturalWidth}))}")
                    (directory / 'failure-state.json').write_text(json.dumps(state, indent=2) + '\n')
                except Exception as diagnostic_error:
                    (directory / 'diagnostic-error.txt').write_text(str(diagnostic_error))
                raise
            finally:
                fixture.close()


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('Usage: macos-probe.py configuration.json')
    probe(json.loads(Path(sys.argv[1]).read_text()))
