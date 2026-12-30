"""Run only the self-contained fictional supervisor example on a POSIX host."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile


def main():
    if os.name != 'posix' or not __debug__:
        raise SystemExit('POSIX + Python 3 sans -O / without -O')
    node = shutil.which('node')
    if not node:
        raise SystemExit('Node.js avec / with node:sqlite')
    here = Path(__file__).resolve().parent
    tests = here / 'temoins'
    os.umask(0o077)
    # This directory and its disposable identities belong to this invocation.
    with tempfile.TemporaryDirectory(prefix='cap-recovery-151-') as name:
        work = Path(name).resolve()
        run = work / 'trial'

        def check(command, expected=None):
            result = subprocess.run(command, cwd=work, check=True, timeout=120,
                                    text=True, stdout=subprocess.PIPE)
            if expected:
                assert result.stdout.splitlines()[-1] == expected, result.stdout
                print(expected)

        python = [sys.executable, '-B', '-E', '-s']
        check([*python, tests/'parcours151.py', run])
        check([node, '--no-warnings', tests/'constats151.mjs', run/'mac'],
              'TOTAL SUPERVISION 44')
        check([*python, tests/'contre151.py', work/'comparison'],
              'TOTAL CONTRE-ÉPREUVE 2')
    print('J, L · confirmées / confirmed')
    print('K, M · bloquées sans renvoi / blocked without resending')


if __name__ == '__main__':
    main()
