"""Runs polyfills/events/claude-code/tools/pty-drive.py with pyte 0.8.2's report_device_status taking
the `private` keyword Copilot's terminal queries send (without it pyte raises a TypeError).

    python3 pty-run.py <pty-drive.py> <scenario.json> <out-dir>
"""
import runpy, sys, pyte
_orig = pyte.Screen.report_device_status
def _rds(self, *a, **k):
    k.pop('private', None)
    return _orig(self, *a, **k)
pyte.Screen.report_device_status = _rds
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name='__main__')
