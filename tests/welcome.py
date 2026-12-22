"""Exercise the exact UI source and both WebView2 message contracts."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import shutil,sys
root=Path(__file__).resolve().parents[1]
html=(root/"ui/welcome.html").read_text(encoding="utf8")
for marker,name in [("VALLEY","valley"),("ICON","vale")]:
    html=html.replace("<!--"+marker+"-->",(root/f"assets/{name}.svg").read_text())
with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=shutil.which("chromium"))
    page=browser.new_page(viewport={"width":920,"height":582})
    errors=[]
    page.on("pageerror",lambda error:errors.append(str(error)))
    page.on("request",lambda req:errors.append(req.url))
    page.evaluate("""()=>{window.chrome??={};window.sent=[];window.chrome.webview={
      addEventListener(_,cb){window.dispatch=data=>cb({data})},postMessage(msg){sent.push(msg)}}}""")
    page.set_content(html)
    def capture(name):
        if len(sys.argv)>1:page.screenshot(path=str(Path(sys.argv[1])/(name+".png")),animations="disabled",timeout=60000)
    def last():return page.evaluate("sent.at(-1)")
    assert last()=={"cmd":"welcomeReady"}
    page.evaluate("data=>dispatch(data)",{"setup":True,"path":r"C:\Users\Alex\AppData\Local\Programs\Vale"})
    capture("Setup")
    page.check("#shortcut")
    page.uncheck("#launch")
    page.click("#next")
    assert last()=={"cmd":"install","shortcut":True,"launch":False}
    page.evaluate("data=>dispatch(data)",{"setup":True,"update":True,"path":"C:/Users/Alex/AppData/Local/Programs/Vale"})
    assert page.locator("h1").inner_text()=="Update Vale"
    page.click("#next")
    assert last()=={"cmd":"install","shortcut":False,"launch":True}
    page.evaluate("dispatch({welcome:true})")
    capture("Welcome")
    page.click("#back")
    assert last()=={"cmd":"finishWelcome","skip":True}
    page.click('[data-value=DuckDuckGo]')
    page.click("#next")
    page.click('[data-value=Dark]')
    capture("Theme")
    page.click("#next")
    page.check("#restore")
    page.click("#back")
    page.wait_for_selector('[data-value=Dark][aria-pressed=true]')
    page.click("#next")
    capture("Privacy")
    for w,h in [(720,520),(920,582),(1400,850)]:
        page.set_viewport_size({"width":w,"height":h})
        assert page.evaluate("document.querySelector('#next').getBoundingClientRect().bottom <= innerHeight")
    page.click("#next")
    assert last()==dict(cmd="finishWelcome",engine="DuckDuckGo",appearance="Dark",block=True,saver=True,restore=True)
    assert not errors,errors
    print("Setup and onboarding checks passed")
    browser.close()
