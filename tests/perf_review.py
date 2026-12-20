"""Non-mutating, offline dual-preview performance check for fresh reduced-motion Home.

The time trace includes machine scheduling. Only catastrophic loading failures
are gated by time. Counts and sizes compare against generous R238 budgets.
"""
def review(page, grid, rev):
    assert grid and grid.name == 'cartigan-preview', 'Missing lower display'
    report = page.evaluate("""() => {
        const windows = [window, ...Array.from(document.querySelectorAll('iframe'), f=>f.contentWindow)];
        const out = {nodes:{},load_ms:{},remote:0,bytes:0,motion:[],images_failed:0};
        for (const w of windows) {
            const d=w.document, role=w===window?'case':w.name.replace('cartigan-', '');
            if (d.readyState === 'loading' || !d.body) throw Error('Incomplete '+role);
            if (!w.matchMedia('(prefers-reduced-motion: reduce)').matches) throw Error('Expected reduced motion');
            const nav=w.performance.getEntriesByType('navigation')[0];
            out.nodes[role]=d.getElementsByTagName('*').length;
            out.load_ms[role]=Math.round(nav?.loadEventEnd||nav?.domComplete||nav?.domInteractive||0);
            if (w===window) out.bytes=nav?.decodedBodySize||0;
            out.remote+=w.performance.getEntriesByType('resource').filter(r=>/^https?:/i.test(r.name)).length;
            out.images_failed+=Array.from(d.images).filter(i=>i.currentSrc && i.complete && !i.naturalWidth).length;
            for(const a of d.getAnimations()) {
                if(a.playState!=='running') continue;
                const t=a.effect?.getComputedTiming();
                if (t && t.activeDuration>250 && a.playbackRate!==0)
                    out.motion.push([role,a.animationName||a.transitionProperty||'WAAPI']);
            }
            if(role==='preview'){
                const s=w.Sound;
                out.scores=s?.tracks.filter(k=>k!=='Auto').length;
                out.selection=s?.nowPlaying();
                out.scoreValid=!!s && s.tracks.includes(out.selection) && out.selection!=='Auto';
                out.home=d.querySelectorAll('#home button').length;
            }
        }
        return out;
    }""")
    def check(ok, why):
        assert ok, f'R{rev} {why}: {report}'
    check(set(report['nodes'])=={'case','stage','preview'} and report.get('home',0)>0,'Incomplete Home')
    check(report['remote']==0,'Unexpected network resource')
    check(report['images_failed']==0,'Broken image')
    check(not report['motion'],'Long animation with reduced motion enabled')
    check(report['scoreValid'] and report['scores']>=21,'Missing score or invalid selection')
    check(sum(report['nodes'].values())<=1600,'Home DOM near twice R238 baseline')
    check(report['bytes']<=3_000_000,'Offline payload grew over 50%')
    check(max(report['load_ms'].values())<10_000,'Home load stalled')
    return report
