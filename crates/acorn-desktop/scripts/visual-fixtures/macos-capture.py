"""Capture only the isolated native fixture window after arranging it through CUA or the isolated fixture driver."""
import hashlib
import json
import plistlib
import struct
import subprocess
import sys
from pathlib import Path


def capture(bundle, destination, window_list=None):
    bundle = Path(bundle).resolve(strict=True)
    info = plistlib.loads((bundle / 'Contents/Info.plist').read_bytes())
    if info['CFBundleIdentifier'] != 'gov.ornl.acorn.visual-fixtures':
        raise ValueError('Only the isolated ACORN Visual Fixtures application may be captured')
    executable = bundle / 'Contents/MacOS' / info['CFBundleExecutable']
    processes = subprocess.check_output(['ps', '-axo', 'pid=,comm='], text=True)
    matching = [int(row.strip().split(None, 1)[0]) for row in processes.splitlines() if row.strip().split(None, 1)[-1] == str(executable)]
    if len(matching) != 1:
        raise ValueError('Expected exactly one running isolated fixture process')
    script = '''import CoreGraphics
import Foundation
let windows = CGWindowListCopyWindowInfo([.excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
let selected = windows.filter { ($0[kCGWindowOwnerPID as String] as? Int) == FIXTURE_PROCESS_ID && ($0[kCGWindowName as String] as? String) == "ACORN Research Intelligence" }
let data = try JSONSerialization.data(withJSONObject: selected, options: [.sortedKeys])
FileHandle.standardOutput.write(data)
'''.replace('FIXTURE_PROCESS_ID', str(matching[0]))
    windows = json.loads(subprocess.check_output([str(window_list), str(matching[0])], text=True) if window_list else subprocess.check_output(['swift', '-'], input=script, text=True))
    if len(windows) != 1:
        raise ValueError('Expected exactly one isolated research window')
    window = windows[0]
    destination = Path(destination)
    if destination.exists() or Path(str(destination) + '.json').exists():
        raise FileExistsError('Capture evidence is immutable: ' + str(destination))
    destination.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(['screencapture', '-x', '-o', '-t', 'png', '-l' + str(window['kCGWindowNumber']), str(destination)], check=True)
    image = destination.read_bytes()
    if not image.startswith(b'\x89PNG\r\n\x1a\n'):
        raise ValueError('Capture is not an original PNG')
    width, height = struct.unpack('>II', image[16:24])
    metadata = {'status': 'native-probe-not-accepted-baseline', 'application': str(bundle), 'applicationSha256': hashlib.sha256(executable.read_bytes()).hexdigest(), 'capture': 'screencapture -x -o -t png -l<verified-isolated-window>', 'imageSha256': hashlib.sha256(image).hexdigest(), 'pixels': {'width': width, 'height': height}, 'protocolSha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), 'window': window, 'windowListSha256': hashlib.sha256(Path(window_list).read_bytes()).hexdigest() if window_list else None}
    Path(str(destination) + '.json').write_text(json.dumps(metadata, indent=2) + '\n')
    print(json.dumps({'capture': str(destination), 'pixels': metadata['pixels']}))


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('Usage: macos-capture.py isolated-fixture.app new-output.png')
    capture(*sys.argv[1:])
