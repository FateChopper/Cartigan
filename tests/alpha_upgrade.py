"""Fail closed on absent credentials, incompatible channels and downgrades."""
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
build = runpy.run_path(str(ROOT / 'tools/build-preview.py'))
ALPHA = 'dev.thor.cartiganpreview316'
BEFORE = (ALPHA, 373, '0.0.3-alpha')
AFTER = (ALPHA, 376, '0.0.4-alpha')


class InPlaceUpdate(unittest.TestCase):
    def test_update(self):
        build['check_upgrade'](BEFORE, AFTER)
        build['check_upgrade'](AFTER, (ALPHA, 377, '0.0.5-alpha'))

    def test_reject_unrelated_packages_and_versions(self):
        for candidate in [('dev.thor.cartigantest', 376, AFTER[2]),
                          ('dev.thor.cartiganreview353', 376, AFTER[2]),
                          (ALPHA, 376, '0.0.4-test'), (ALPHA, 376, '0.0.5-alpha'),
                          (ALPHA, 372, AFTER[2]), BEFORE]:
            with self.subTest(candidate=candidate), self.assertRaises(ValueError):
                build['check_upgrade'](BEFORE, candidate)

    def test_certificate(self):
        build['require_alpha'](build['CERT'])
        with self.assertRaises(ValueError):
            build['require_alpha']('00' * 32)

    def test_missing_key(self):
        with tempfile.TemporaryDirectory() as folder:
            key = Path(folder) / 'absent.keystore'
            for tool in ['release.sh', 'build-debug.sh']:
                result = subprocess.run(['bash', ROOT / 'tools' / tool],
                                        env=dict(os.environ, CARTIGAN_ALPHA_KEY=str(key)),
                                        capture_output=True, text=True, timeout=10)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('Missing original Alpha keystore', result.stderr)
                self.assertFalse(key.exists())


if __name__ == '__main__':
    unittest.main()
