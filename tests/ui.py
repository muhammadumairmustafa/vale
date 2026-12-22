"""Run after cargo build --example bridge. Requires Python Playwright and Chromium."""
import json, subprocess, shutil, sys, os
from pathlib import Path
from playwright.sync_api import sync_playwright

exe = Path(os.getenv("CARGO_TARGET_DIR","target")) / "debug/examples/bridge"
if os.name=="nt": exe=exe.with_suffix(".exe")
html = subprocess.check_output([exe,"--html"]).decode()
proc = subprocess.Popen([exe],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def action(msg):
    if msg["cmd"]=="preparePage":
        assert msg["text"]==""
        return None
    if msg["cmd"] in ("layout","toolbarReady"): return None
    if msg["cmd"]=="memory":
        return {"memory":263000000,"host":16000000,"processes":7,"expected":7}
    if msg["cmd"]=="blockCount":return {"blocked":0}
    if msg["cmd"]=="extensions":return {"extensions":[]}
    if msg["cmd"]=="pickExtension":return {"review":{"access":["storage","<all_urls>"],"version":"1","name":"<b>Test</b>","path":"test"}}
    if msg["cmd"]=="installExtension":return {"extensions":[{"id":"test","name":"Fixture","enabled":True}]}
    if msg["cmd"]=="toggleExtension":return {"extensions":[{"id":"test","name":"Fixture","enabled":msg["enabled"]}]}
    if msg["cmd"]=="removeExtension":return {"extensions":[]}
    if msg["cmd"]=="cookieList":return {"cookieDomains":{"test.example":2,"other.example":1}}
    if msg["cmd"]=="forgetCookies":
        assert msg["text"]=="test.example"
        return {"cookieDomains":{"other.example":1}}
    if msg["cmd"]=="siteList":return {"sites":[]}
    proc.stdin.write(json.dumps(msg)+"\n")
    proc.stdin.flush()
    return json.loads(proc.stdout.readline())["state"]

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"),args=["--disable-dev-shm-usage"])
    page = browser.new_page(viewport={"width":1440,"height":900})
    errors=[]
    page.on("pageerror",lambda error: errors.append(str(error)))
    page.on("request",lambda req: errors.append(req.url[:80]) if req.url.startswith("http") else None)
    page.set_default_timeout(30000)
    page.expose_function("dispatch",action)
    page.evaluate("""() => {
      window.chrome ??= {};
      window.chrome.webview = {
        addEventListener(_,cb){this.cb=cb},
        async postMessage(msg){if(msg.cmd==="toolbarReady")window.readyCount=(window.readyCount||0)+1;let data=await dispatch(msg);if(data)this.cb({data})}
      }
    }""")
    page.set_content(html)
    page.wait_for_selector(".tile")
    page.wait_for_function("window.readyCount===1")
    page.wait_for_timeout(350)
    def capture(name):
        if len(sys.argv)>1:page.screenshot(timeout=60000,animations="disabled",path=str(Path(sys.argv[1])/(name+".png")))
    page.wait_for_function("document.images.length>4 && Array.from(document.images).every(x=>x.naturalWidth>0)")
    for w,h in [(720,520),(900,680),(1280,720),(1920,1080),(1440,900)]:
        page.set_viewport_size({"width":w,"height":h})
        for name in ["#clock","#query","#scenery","#customize",".tile:last-child"]:
            rect=page.locator(name).bounding_box()
            assert 0 <= rect["x"] and rect["x"]+rect["width"] <= w and 0<=rect["y"] and rect["y"]+rect["height"] <=h, (w,h,name,rect)
        assert page.evaluate("""() => {
            const rect=id=>document.querySelector(id).getBoundingClientRect();
            return rect('#dock').left>rect('#scenery').right && rect('#dock').right<rect('#customize').left
              && rect('#ram').left>rect('nav [data-do=extensions]').left && rect('#ram').right<=rect('nav [data-do=downloads]').left
        }""")
        if w==720: capture("Small")
        if w==1920: capture("Wide")
        assert page.evaluate("document.body.scrollWidth === innerWidth && document.querySelector('#omni').clientWidth>200")
    capture("Vale")
    page.wait_for_selector('#ram strong:text("263 MB")')
    page.click("#ram")
    assert "247 MB" in page.inner_text("#memory")
    page.evaluate('()=>updateMemory({memory:null})')
    assert page.inner_text("#ram")=="—"
    page.click("[data-do=statsRefresh]")
    page.wait_for_selector('#ram strong:text("263 MB")')
    page.keyboard.press("Escape")
    page.click("#dock [data-do=commands]")
    assert page.locator("#quick").bounding_box()["width"]>350
    page.fill("#quick","github")
    page.wait_for_selector('#matches [data-url]')
    page.keyboard.press("ArrowDown")
    assert page.locator("#matches .chosen").get_attribute("id")=="match-1"
    page.keyboard.press("ArrowUp")
    page.keyboard.press("Escape")
    assert page.inner_text("#clock") and page.inner_text("#today")
    page.click("#scenery")
    page.wait_for_selector('#home[data-scene=dusk]')
    capture("Rose")
    for scene in ["night","plain","dawn"]:
        page.click("#scenery")
        page.wait_for_selector(f'#home[data-scene={scene}]')
    page.click('nav [data-do=extensions]')
    page.wait_for_selector("text=No extensions in this profile.")
    capture("Extensions")
    page.click('[data-do=pickExtension]')
    page.wait_for_selector('[data-do=installExtension]')
    assert not page.query_selector("#panel h2 b")
    page.click('[data-do=installExtension]')
    page.uncheck("[data-extension]")
    page.wait_for_selector("[data-extension]:not(:checked):enabled")
    page.click("[data-uninstall]")
    page.click("[data-confirmext]")
    page.wait_for_selector("text=No extensions in this profile.")
    page.keyboard.press("Escape")
    page.click('nav [data-do=shield]')
    page.wait_for_selector('[data-setting=adblock]')
    page.fill("#rule input","ads.example.org")
    page.click("#rule button")
    page.wait_for_selector('[data-deleterule="ads.example.org"]')
    capture("Ad-blocking")
    page.click('[data-deleterule="ads.example.org"]')
    page.wait_for_selector("[data-deleterule]",state="detached")
    page.uncheck('[data-setting=adblock]')
    page.wait_for_selector("nav [data-do=shield]:not(.filtering)")
    page.check('[data-setting=adblock]')
    page.wait_for_selector("nav [data-do=shield].filtering")
    page.keyboard.press("Escape")
    page.click('[data-do=menu]')
    capture("Menu")
    page.click('#panel [data-do=customize]')
    capture("Settings")
    page.check('[data-setting=dense]')
    page.uncheck('[data-setting=clock]')
    page.wait_for_selector("body.dense #clock[hidden]",state="attached")
    assert page.locator("nav").bounding_box()["height"] < 40
    page.keyboard.press("Escape")
    capture("Compact")
    page.click("#customize")
    page.check('[data-setting=clock]')
    page.uncheck('[data-setting=dense]')
    page.click("[data-do=cookieList]")
    page.fill("#cookieSearch","test")
    assert page.locator("[data-cookiedomain]").count()==1
    page.click("[data-cookiedomain]")
    page.click("[data-forgetdomain]")
    page.wait_for_selector('[data-cookiedomain="other.example"]')
    assert page.locator("[data-cookiedomain]").count()==1
    page.keyboard.press("Escape")
    page.click('[data-do=menu]')
    page.click('#panel [data-do=customize]')
    page.fill("#filter","accent")
    page.select_option('[data-choice=accent]','green')
    page.wait_for_selector('body[data-accent=green]')
    page.fill("#filter","")
    page.click('[data-theme=night]')
    page.click('[data-setting=dark]')
    page.keyboard.press("Escape")
    page.wait_for_selector("body.dark")
    page.set_viewport_size({"width":900,"height":680})
    capture("Dark")
    page.click('[data-do=add]')
    page.fill('[aria-label=Name]','<b>Example</b>')
    page.fill('[aria-label=URL]','example.org')
    page.click("form button")
    page.wait_for_selector('.tile [title="https://example.org/"]')
    assert not page.query_selector(".caption b")
    page.click('#strip [data-do=new]')
    page.wait_for_selector('.tab:nth-child(2)')
    page.fill("#query","rust language")
    page.press("#query","Enter")
    page.wait_for_selector('#home[hidden]',state="attached")
    assert page.input_value("#address")=="https://www.google.com/search?q=rust+language"
    page.click('[data-do=bookmark]')
    page.wait_for_selector(".saved")
    page.click(".tab.active button")
    page.wait_for_selector("#home")
    page.click('[data-do=menu]')
    page.click('[data-do=reopen]')
    page.wait_for_selector(".tab:nth-child(2)")
    page.click('#strip [data-do=tabs]')
    page.fill("#panel input","rust")
    assert page.locator("#items button").count()==1
    page.keyboard.press("Escape")
    page.click(".tab.active",button="right")
    page.click("[data-group=purple]")
    page.wait_for_selector(".tab[data-color=purple]")
    page.click(".tab:not([data-color=purple])")
    page.click("[data-fold=purple]")
    page.wait_for_selector(".tab[data-color=purple]",state="hidden")
    page.click("[data-fold=purple]")
    page.click(".tab[data-color=purple]")
    page.wait_for_selector(".tab.active[data-color=purple]")
    page.click(".tab.active",button="right")
    page.click("[data-do=pin]")
    page.wait_for_selector(".tab.pinned:first-child")
    page.click(".tab:not(.pinned)")
    page.click('[data-do=profile]')
    page.wait_for_selector('[data-persona=Work]')
    page.keyboard.press("Escape")
    page.fill("#address","github")
    page.wait_for_selector("#panel .item")
    page.press("#address","ArrowDown")
    page.keyboard.press("Enter")
    page.wait_for_function("document.querySelector('#address').value === 'https://github.com/'")
    page.click("nav [data-do=shield]")
    page.check("[data-setting=allowAds]")
    page.wait_for_selector("[data-unallow]")
    page.click("[data-unallow]")
    page.wait_for_selector("nav [data-do=shield].filtering")
    page.keyboard.press("Escape")
    page.evaluate("()=>{const copy=structuredClone(state); copy.tabs.find(t=>t.id===copy.active).crashed=true; render(copy)}")
    page.click("#recovery button")
    page.wait_for_selector("#recovery",state="hidden")
    page.set_viewport_size({"width":1280,"height":800})
    page.keyboard.press("Control+k")
    page.fill("#quick","spaces")
    page.press("#quick","Enter")
    page.click("[data-do=saveSpace]")
    page.fill("#saveSpace input","<b>Project</b>")
    page.press("#saveSpace input","Enter")
    page.wait_for_selector("[data-inspect]")
    assert not page.query_selector(".spaceCard b")
    page.click("[data-inspect]")
    assert page.locator("#panel [data-url]").count()==2
    page.keyboard.press("Escape")
    page.click('#strip [data-do=new]')
    page.wait_for_selector("#home")
    page.click("#dock [data-do=spaces]")
    page.click("[data-space]")
    page.wait_for_selector(".tab.pinned.active")
    assert page.locator(".tab").count()==3
    page.click(".tab.active",button="middle")
    page.wait_for_function("state.tabs.length===2")
    page.click(".tab:last-child")
    page.wait_for_selector("#home")
    page.click("#dock [data-do=spaces]")
    page.wait_for_selector("[data-recent]")
    page.click("[data-recent]")
    page.wait_for_selector(".tab:nth-child(3)")
    page.click("#strip [data-do=new]")
    page.wait_for_selector("#home")
    page.click("#dock [data-do=spaces]")
    page.click("[data-inspect]")
    page.click("[data-erase]")
    page.click("[data-confirmspace]")
    page.wait_for_selector(".emptySpace")
    page.click("[data-do=saveSpace]")
    page.fill("#saveSpace input","Reading list")
    page.press("#saveSpace input","Enter")
    page.wait_for_selector("[data-inspect]")
    capture("Spaces")
    page.keyboard.press("Escape")
    page.keyboard.press("Control+k")
    capture("Quick-find")
    page.fill("#quick","ram")
    page.press("#quick","Enter")
    page.wait_for_selector("#activity")
    page.wait_for_selector("#memory svg")
    assert page.locator("#activity button").count()==4
    capture("Performance")
    page.click("#activity button:first-child")
    page.wait_for_selector(".tab.active:first-child")
    assert not errors,errors
    assert page.evaluate("window.readyCount") == 1
    print("UI checks passed")
    browser.close()
proc.terminate()
