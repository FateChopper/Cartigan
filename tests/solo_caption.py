"""Exercise captions in the single-screen and docked preview, including the carousel."""
import os,sys
from pathlib import Path
from playwright.sync_api import sync_playwright,expect

with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page=browser.new_page(offline=True,reduced_motion='reduce',viewport=dict(width=960,height=540))
    page.add_init_script("localStorage.setItem('thorbit-r3',JSON.stringify({tourDone:true,boot:'Off',motion:false}))")
    page.goto(Path(sys.argv[1]).resolve().as_uri())
    title=page.locator('.ld-collection strong')
    count=page.locator('.ld-collection b')
    for docked in (False,True):
        page.evaluate("d=>receive('dock',String(d))",docked)
        for carousel in (False,True):
            def load(**options):
                profile=dict(tourDone=True,boot='Off',motion=False,transition='Off',music=False,
                    layout=dict(tvCarousel=carousel,handCarousel=carousel), **options)
                page.evaluate("p=>receive('profile',JSON.stringify(p))",profile)
            load()
            expect(title).to_have_text('Game Library')
            expect(count).to_have_text('12')
            expect(count).to_have_attribute('aria-label','12 titles')
            assert 'url(' in count.evaluate("e=>getComputedStyle(e,':before').webkitMaskImage")
            if not carousel:
                expect(page.locator('.ld-hero-action')).to_have_attribute('aria-label','Open All games')
            page.evaluate("receive('input','right')")
            expect(title).to_have_text('Favorites')
            expect(count).to_have_text('0')
            load(folderCaption='Name only')
            expect(title).to_be_visible()
            expect(count).to_be_hidden()
            load(folderCaption='Art only')
            expect(title).to_be_hidden()
            if carousel:
                active=page.locator('.ld-reel .chosen .ld-caption')
                expect(active).to_be_visible()
                load(folderCaption='Art only',folderNames='Focused')
                expect(active).to_be_visible()
                expect(page.locator('.ld-reel .ld-folder:not(.chosen) .ld-caption').first).to_be_hidden()
                load(folderCaption='Art only',folderNames='Off')
                expect(active).to_be_hidden()
                load(folderCaption='Name + count')
                expect(active).to_be_hidden()
                expect(title).to_be_visible()
            load(homeCounts=False)
            expect(count).to_be_hidden()
            name='A long custom shelf name & <tag>'
            load(theme='Moonlit Glass',folders={'all':dict(label=name)})
            expect(title).to_have_text(name)
            assert not title.locator('tag').count()
            expect(count).to_be_visible()
            for w,h in [(960,540),(1920,1080),(1280,720),(800,600)]:
                page.set_viewport_size(dict(width=w,height=h))
                rects=page.evaluate("""()=>['.ld-collection','.ld-collection strong','.ld-collection b'].map(s=>document.querySelector(s).getBoundingClientRect().toJSON())""")
                box,text,amount=rects
                if not box['width']:continue
                separated=text['right']<=amount['left']+1 or text['bottom']<=amount['top']+1
                assert separated and amount['right']<=box['right']+1,(w,h,rects)
                assert 0<=amount['top']<amount['bottom']<=h+1,(w,h,amount)
            load()
            page.evaluate("receive('input','a')")
            expect(page.locator('.ld-collection')).to_have_count(0)
            page.evaluate("receive('input','b')")
            expect(title).to_have_text('Game Library')
    # Stress the actual 4:3 TV tile with a large library without importing data.
    page.evaluate("receive('profile',JSON.stringify({tourDone:true,boot:'Off',motion:false}))")
    page.set_viewport_size(dict(width=640,height=480))
    expect(page.locator('.ld-tv .ld-info .ld-collection')).to_be_visible()
    fits=page.evaluate("""()=>{
        const label=document.querySelector('.ld-info .ld-collection strong');
        const badge=label.nextElementSibling;
        badge.textContent='20,000';
        const top=label.getBoundingClientRect(),bottom=badge.getBoundingClientRect();
        const hero=label.closest('.ld-hero').getBoundingClientRect();
        return label.scrollHeight <= label.clientHeight*1.2 && top.bottom <= bottom.top+1 &&
            top.top >= hero.top && bottom.bottom <= hero.bottom;
    }""")
    assert fits
    browser.close()
    print('PASS paired-style captions in handheld and TV grids and carousels')
