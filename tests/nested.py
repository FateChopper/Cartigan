"""No Android role granted. Test a nested onboarding workflow in offline Chromium."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.getenv('CHROME'))
    results=[]
    for width,height,swapped in [(864,1080,False),(390,844,True),(1366,768,False)]:
        page=b.new_page(viewport={'width':width,'height':height},reduced_motion='reduce',offline=True)
        page.set_default_timeout(5000)
        page.goto(Path(sys.argv[1]).resolve().as_uri()+'#setup')
        grid=page.frame(name='cartigan-preview')
        swap=page.locator('#swap')
        grid.get_by_text('Get started',exact=True).wait_for()
        if swapped:swap.click()
        for label in ['Get started','Continue','Continue','Emulator defaults']:
            grid.get_by_text(label,exact=True).click()
        grid.evaluate("receive('input','down')")
        def state():
            return grid.evaluate("() => [sheet.hidden,sheet.querySelector('h2')?.textContent,sheet.querySelector('button.current span')?.textContent]")
        before=state()
        swap.click()
        after=state()
        grid.evaluate("receive('input','b')")
        back=state()
        print(width,height,swapped,'before',before,'after',after,'back',back,flush=True)
        results.append(before==after and not back[0] and back[1]=='Ready to play')
        page.close()
    b.close()
    assert all(results), results
