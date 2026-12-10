from pathlib import Path
import re
from playwright.sync_api import sync_playwright
root=Path.cwd()
out=root/'docs/verification/installa-vuoto-266'
with sync_playwright() as p:
 for engine in ('chromium','webkit'):
  browser=getattr(p,engine).launch(headless=True)
  for scheme in ('light','dark'):
   page=browser.new_page(viewport={'width':1440,'height':1000},color_scheme=scheme,device_scale_factor=1)
   page.goto((root/'apps/shiftanything-tauri-proof/frontend/it.html').as_uri(),wait_until='load')
   page.evaluate('''() => {document.documentElement.dataset.nativeStarted='true'; for(const cell of document.querySelectorAll('.catalog-grid .cell')) {cell.hidden=!['meetily','rizzo-pii'].includes(cell.dataset.app); if(!cell.hidden) {let b=cell.querySelector('[data-native-app]'); b.disabled=false; b.classList.add('solid'); b.textContent='Installa';}}}''')
   for app in ('meetily','rizzo-pii'):
    b=page.locator(f'.catalog-grid .cell[data-app="{app}"] [data-native-app]')
    colors=b.evaluate('e=>{let s=getComputedStyle(e); return [s.color,s.backgroundColor,s.webkitTextFillColor,s.opacity]}')
    def luminance(color):
     rgb=[int(v) for v in re.findall(r'\d+',color)[:3]]
     assert len(rgb)==3
     def linear(v):
      v/=255
      return v/12.92 if v<=0.04045 else ((v+0.055)/1.055)**2.4
     return sum(w*linear(v) for w,v in zip((0.2126,0.7152,0.0722),rgb))
    assert colors[0]==colors[2] and colors[3]=='1', colors
    fg,bg=map(luminance,colors[:2])
    ratio=(max(fg,bg)+0.05)/(min(fg,bg)+0.05)
    print(engine,scheme,app,colors,round(ratio,2))
    assert ratio>=4.5, ratio
   page.screenshot(path=str(out/f'{engine}-{scheme}.png'))
  browser.close()
