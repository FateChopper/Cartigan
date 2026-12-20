"""Repeat the offline scraping checks. Never require credentials or contact providers."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory
from sys import executable
import os

ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / 'tests'

# These read the Java production methods and run small controlled JVM fixtures.
JVM = (
    'scrape', 'scrape_prepare', 'scrape_publish', 'scrape_titles',
    'catalogue_job', 'catalogue_cache', 'ra_catalogue', 'rom_fingerprint',
    'adjacent_covers', 'cover_import_index', 'cover_fallback', 'cover_index_cost',
    'online_compare', 'service_keys', 'service_focus', 'service_input',
    'cartridge_grid', 'steam_search', 'steam_capsule',
)
# Browser fixtures either open the local assets with a recording bridge
# or exercise both of the freshly exported standalone documents.
UI = (
    'scrape_bridge', 'scrape_session', 'scrape_resume', 'scrape_systems',
    'scrape_counts', 'scrape_layout', 'scrape_cover_cost', 'scrape_paging_benchmark',
    'library_scan',
)


def main():
    os.environ['PYTHONDONTWRITEBYTECODE'] = '1'
    with TemporaryDirectory() as folder:
        out = Path(folder)
        run([executable, ROOT / 'tools/export.py', out], cwd=ROOT, check=True)
        single, = out.glob('Cartigan-R*-Preview.html')
        dual, = out.glob('Cartigan-R*-Dual.html')
        cases = {name: () for name in JVM + UI}
        cases.update(offline_assets=(out,), scrape_settings=(single, dual), cover_compare=(dual,))
        for name, args in cases.items():
            print(f'Running {name}', flush=True)
            run([executable, TESTS / f'{name}.py', *args], cwd=out, check=True)
        print(f'Passed all {len(cases)} offline scrape checks.')


if __name__ == '__main__':
    main()
