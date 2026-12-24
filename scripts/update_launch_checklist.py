#!/usr/bin/env python3
import argparse, datetime as dt, pathlib, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
CHECKLIST = ROOT / 'docs/governance/LAUNCH_CHECKLIST.md'
PROTOTIPO = ROOT / 'prototipo'

def run(cmd, cwd):
    p = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    out = (p.stdout or '') + (p.stderr or '')
    return p.returncode == 0, out

def set_line(text, needle, checked, evidence):
    lines = text.splitlines()
    for i,l in enumerate(lines):
        if needle in l:
            mark = '[x]' if checked else '[ ]'
            # replace first checkbox
            if l.lstrip().startswith('- ['):
                prefix = l[:l.find('- [')]
                rest = l[l.find('- [')+5:]
                # drop old evidence after 'Evidencia:' if present
                base = rest
                if 'Evidencia:' in base:
                    base = base.split('Evidencia:')[0] + 'Evidencia: ' + evidence
                else:
                    base = base.rstrip() + f' Evidencia: {evidence}'
                lines[i] = f'{prefix}- {mark}{base}'
            return '\n'.join(lines) + ('\n' if text.endswith('\n') else '')
    return text

def sync_issues(text, ts):
    issues = ROOT / 'docs/governance/ISSUES.md'
    if not issues.exists():
        return text
    s = issues.read_text()
    for issue in ['ISS-001','ISS-002','ISS-003','ISS-004','ISS-005','ISS-006']:
        # take line containing issue
        line = next((l for l in s.splitlines() if l.startswith(f'| {issue} ')), '')
        verified = '| VERIFIED |' in line or '| CLOSED |' in line
        fixed = verified or '| FIXED_UNVERIFIED |' in line
        if issue in s:
            text = set_line(text, issue, verified or fixed, f'{issue} {"VERIFIED" if verified else "FIXED_UNVERIFIED" if fixed else "PENDING"} {ts}')
    return text

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--all', action='store_true', help='run fmt+clippy+tests')
    ap.add_argument('--quick', action='store_true', help='run fmt+clippy only')
    ap.add_argument('--tests', action='store_true', help='include tests')
    ap.add_argument('--sync-issues', action='store_true', help='sync checklist from docs/governance/ISSUES.md')
    ap.add_argument('--no-run', action='store_true', help='do not run commands, only sync issues')
    args = ap.parse_args()
    ts = dt.datetime.now().strftime('%Y-%m-%d %H:%M')
    text = CHECKLIST.read_text()
    fmt_ok = clippy_ok = True
    tests_ok = None
    if not args.no_run:
        fmt_ok, _ = run(['cargo','fmt','--check'], PROTOTIPO)
        clippy_ok, _ = run(['cargo','clippy','--all-targets','--all-features','--','-D','warnings'], PROTOTIPO)
        if args.all or args.tests:
            tests_ok, _ = run(['cargo','test','--workspace','--no-fail-fast'], PROTOTIPO)
        text = set_line(text, '`cargo fmt --check` en verde', fmt_ok, f'local {ts} ({"OK" if fmt_ok else "FAIL"})')
        text = set_line(text, '`cargo clippy --all-targets --all-features -- -D warnings` en verde', clippy_ok, f'local {ts} ({"OK" if clippy_ok else "FAIL"})')
        if tests_ok is not None:
            text = set_line(text, '`cargo test --workspace --no-fail-fast` en verde', bool(tests_ok), f'local {ts} ({"OK" if tests_ok else "FAIL"})')
    if args.sync_issues or args.no_run:
        text = sync_issues(text, ts)
    CHECKLIST.write_text(text)
    print(f'fmt={fmt_ok} clippy={clippy_ok} tests={tests_ok}')
    return 0 if (fmt_ok and clippy_ok and (tests_ok is None or tests_ok)) else 1

if __name__ == '__main__':
    sys.exit(main())
