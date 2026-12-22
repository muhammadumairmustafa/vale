const one = (selector) => document.querySelector(selector);
const all = (selector) => [...document.querySelectorAll(selector)];
const more = one("#more"),
  menu = one(".hamburger");
function toggle(button, open) {
  button.setAttribute("aria-expanded", String(open));
  if (button === more) one("#choices").hidden = !open;
  else one("#nav").classList.toggle("shown", open);
}
for (const btn of [more, menu]) {
  btn.onclick = () => toggle(btn, btn.getAttribute("aria-expanded") !== "true");
  for (const event of ["click", "focusin"])
    document.addEventListener(event, (e) => {
      if (
        !btn.contains(e.target) &&
        (event === "click" ||
          !one("#" + btn.getAttribute("aria-controls")).contains(e.target))
      )
        toggle(btn, false);
    });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && btn.getAttribute("aria-expanded") === "true") {
      toggle(btn, false);
      btn.focus();
    }
  });
}
menu.addEventListener("click", () => {
  if (menu.getAttribute("aria-expanded") === "true") one("#nav a").focus();
});
const themes = all("[data-theme]");
themes.forEach(
  (button) =>
    (button.onclick = () => {
      themes.forEach((b) =>
        b.setAttribute("aria-pressed", String(b === button)),
      );
      one("#browser").src = "assets/" + button.dataset.theme + ".png";
      one("#browser").alt =
        "Vale new tab page with the " + button.textContent.trim() + " theme";
    }),
);
const features = all("[data-feature]");
features.forEach(
  (button) =>
    (button.onclick = () => {
      features.forEach((b) => {
        b.setAttribute("aria-expanded", String(button === b));
        document.getElementById(b.getAttribute("aria-controls")).hidden =
          b !== button;
      });
      const view = button.dataset.feature;
      one(".featureArt").dataset.view = view;
      one(".featureArt img").src = "assets/" + view + ".png";
      one(".featureArt img").alt =
        button.textContent.trim() +
        " in Vale" +
        (view === "Performance" ? " with sample readings" : "");
    }),
);
