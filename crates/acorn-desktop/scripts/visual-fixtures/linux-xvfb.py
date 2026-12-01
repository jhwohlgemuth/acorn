"""Run the real packaged webview probe on an isolated local software display."""
import json
import subprocess
import sys
import time
from pathlib import Path


def run(configuration, xvfb):
    config = json.loads(Path(configuration).read_text())
    output = Path(config['output']).resolve()
    if output.exists():
        raise FileExistsError('Native evidence is immutable: ' + str(output))
    launcher = output.with_name(output.name + '-display')
    launcher.mkdir(parents=True, exist_ok=False)
    with (launcher / 'number').open('w+') as display, (launcher / 'xvfb.log').open('w') as log:
        process = subprocess.Popen([str(Path(xvfb).resolve(strict=True)), '-displayfd', str(display.fileno()), '-nolisten', 'tcp', '-screen', '0', '1600x1200x24'], pass_fds=[display.fileno()], stdout=log, stderr=subprocess.STDOUT)
        try:
            number = ''
            deadline = time.monotonic() + 10
            while not number and process.poll() is None and time.monotonic() < deadline:
                display.seek(0)
                number = display.read().strip()
                if not number:
                    time.sleep(.1)
            if not number.isdecimal():
                raise RuntimeError('Xvfb did not report a display; inspect ' + str(launcher / 'xvfb.log'))
            config['display'] = ':' + number
            prepared = launcher / 'configuration.json'
            prepared.write_text(json.dumps(config, indent=2) + '\n')
            entry = 'linux-census.py' if config.get('mode') == 'census' else 'linux-probe.py'
            subprocess.run([sys.executable, str(Path(__file__).with_name(entry)), str(prepared)], check=True)
        finally:
            process.terminate()
            process.wait(timeout=10)


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: linux-xvfb.py configuration.json /path/to/Xvfb')
    run(*sys.argv[1:])
