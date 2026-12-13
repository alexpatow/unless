(() => {
  const notebook = document.getElementById("notebook");
  const entries = Array.from(notebook.querySelectorAll("[data-entry]"));
  function show(index, moveFocus) {
    entries.forEach((section, i) => {
      section.hidden = i !== index;
      if (section.hidden) section.querySelector("details").open = false;
    });
    if (moveFocus) {
      entries[index].querySelector("h2").focus({ preventScroll: true });
      if (notebook.getBoundingClientRect().top < 0 || matchMedia("(max-width:760px)").matches)
        notebook.scrollIntoView({ block: "start" });
    }
  }
  entries.forEach((section, i) => {
    section.querySelector("[data-pager]").hidden = false;
    section.querySelector("[data-forward]").onclick = () => show((i + 1) % entries.length, true);
    const prev = section.querySelector("[data-back]");
    if (prev) prev.onclick = () => show(i - 1, true);
  });
  show(0, false);
})();
