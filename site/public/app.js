const dialog = document.querySelector("#search");
const input = dialog.querySelector("input");
const results = dialog.querySelector(".results");
const menuButton = document.querySelector(".menu-trigger");
const menu = document.getElementById("mobile-menu");

let index;

function toggleMenu(open) {
  menu.hidden = !open;
  menuButton.setAttribute("aria-expanded", String(open));
}
menuButton.onclick = () => toggleMenu(menu.hidden);
menu.onclick = () => toggleMenu(false);

async function search() {
  toggleMenu(false);
  if (document.querySelector("#evidence[open]")) return;
  if (!dialog.open) dialog.showModal();
  input.value = "";
  input.focus();
  try {
    index ??= await fetch("/search.json").then((response) => response.json());
    renderResults();
  } catch {
    results.textContent = "Couldn’t load the search index. Close search and try again.";
  }
}

function renderResults() {
  const query = input.value.toLowerCase().trim();
  const matches = index.filter((entry) => {
    if (!query) return !entry.section;
    const text = [entry.title, entry.section, entry.body].join(" ").toLowerCase();
    return query.split(/\s+/).every((word) => text.includes(word));
  });
  if (query) {
    // Prefer a chapter or section by name, then examples that call a method.
    const rank = ({ title, section, body }) => {
      if (!section && title.toLowerCase().includes(query)) return 3;
      if (section.toLowerCase().includes(query)) return 2;
      return body.toLowerCase().includes(`.${query}(`) ? 1 : 0;
    };
    matches.sort((a, b) => rank(b) - rank(a));
  }
  results.replaceChildren();
  if (!matches.length) results.textContent = "No matching sections. Try “evidence” or “watch”.";
  for (const match of matches) {
    const link = document.getElementById("result").content.firstElementChild.cloneNode(true);
    link.href = match.url;
    link.querySelector("span").textContent = match.section || match.title;
    if (match.section) link.querySelector("small").textContent = match.title;
    link.onclick = () => dialog.close();
    results.append(link);
  }
  results.scrollTop = 0;
}
document.querySelector(".search-trigger").onclick = search;
if (!/Mac|iPhone|iPad/.test(navigator.platform)) document.querySelector("kbd").textContent = "Ctrl K";
dialog.querySelector("button").onclick = () => dialog.close();
dialog.onclick = (e) => {
  if (e.target === dialog) dialog.close();
};
input.oninput = () => {
  if (index) renderResults();
};
document.addEventListener("keydown", (event) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
    event.preventDefault();
    search();
  }
  if (event.key === "Escape") toggleMenu(false);
  if (!dialog.open) return;
  if (event.key === "Enter" && event.target === input) {
    results.querySelector("a")?.click();
  }
  if (["ArrowDown", "ArrowUp"].includes(event.key)) {
    event.preventDefault();
    const items = [input, ...results.querySelectorAll("a")];
    const current = items.indexOf(document.activeElement);
    items[(current + (event.key === "ArrowDown" ? 1 : -1) + items.length) % items.length].focus();
  }
});

for (const button of document.querySelectorAll("pre button")) {
  const original = button.innerHTML;
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(button.nextElementSibling.textContent);
      button.textContent = "Copied";
    } catch {
      const range = document.createRange();
      range.selectNodeContents(button.nextElementSibling);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      button.textContent = "Selected";
    }
    setTimeout(() => {
      button.innerHTML = original;
    }, 1600);
  };
}
