(() => {
  const article = document.querySelector("#mw-content-text,main article,main");
  const heading = document.querySelector("h1");
  if (!article || !heading || document.getElementById("vale-reading-time")) return;
  const words = article.textContent.match(/\S+/g)?.length || 0;
  if (!words) return;

  const chip = document.createElement("button");
  chip.type = "button";
  chip.id = "vale-reading-time";
  const minutes = Math.ceil(words / 220);
  chip.textContent = minutes + " min read  ·  " + words.toLocaleString("en") + " words   ×";
  chip.title = "Dismiss reading time";
  chip.setAttribute("aria-label", minutes + " minute read. Dismiss reading time");
  chip.style.cssText = [
    "display:block", "width:fit-content", "margin:10px 0 16px", "padding:6px 12px",
    "border-radius:20px", "border:1px solid #c4dafb", "color:#12477f",
    "background:#eaf3ff", "font:500 13px/1.4 system-ui,sans-serif", "cursor:pointer"
  ].join(";");
  chip.addEventListener("click", () => chip.remove(), {once:true});
  // Place outside headings that are rendered as flex rows on Wikipedia.
  (heading.closest(".vector-page-titlebar") || heading).after(chip);
})();
