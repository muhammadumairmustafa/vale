"""Unit test the example manifest and reading-time DOM code, without loading an
extension. See src/desktop/windows_tests.rs for the native extension test."""
from pathlib import Path
import json
import shutil
from playwright.sync_api import sync_playwright

folder = Path(__file__).resolve().parents[1] / "examples" / "reading-time"
m = json.loads((folder / "manifest.json").read_text())
assert m["manifest_version"] == 3
assert len(m["content_scripts"]) == 1
assert not m.get("permissions") and not m.get("host_permissions")
script = m["content_scripts"][0]
assert set(script["matches"]) == {"https://en.wikipedia.org/wiki/*", "https://developer.mozilla.org/en-US/docs/*"}
assert script["js"] == ["reading-time.js"]
code = (folder / script["js"][0]).read_text(encoding="utf-8")
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
    page = browser.new_page()
    page.set_default_timeout(10000)
    events = []
    page.on("request", lambda req: events.append(req.url))
    page.on("pageerror", lambda err: events.append(str(err)))
    chip = page.locator("#vale-reading-time")
    for html,expected in [
        ("<h1>Example</h1><main><article>"+("word "*440)+"</article></main>", "2 min read · 440 words ×"),
        ("<div class='vector-page-titlebar'><h1>Title</h1></div><div id='mw-content-text'>Example text.</div>", "1 min read · 2 words ×"),
        ("<h1>Empty</h1><main></main>", None), ("<main>Missing heading</main>", None),
    ]:
        page.set_content(html)
        page.add_script_tag(content=code)
        page.add_script_tag(content=code)
        if expected:
            assert chip.count() == 1 and chip.inner_text() == expected
            chip.click()
        assert chip.count() == 0
    assert not events, events
    browser.close()
    print("Sample manifest and reading-time DOM checks passed")
