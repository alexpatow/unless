const data = document.querySelector("#trial-data");
if (data) {
  const moments = JSON.parse(data.textContent);
  const evidence = document.getElementById("evidence");
  const next = document.querySelector("[data-next]");
  const prev = document.querySelector("[data-prev]");
  const preview = document.querySelector("[data-preview]");
  const scenes = [...document.querySelectorAll("[data-scene]")];
  const last = moments.length - 2;
  const hypothetical = last + 1;
  let index = 0;
  function show(i) {
    scenes[index].hidden = true;
    index = i;
    const scene = scenes[index];
    scene.hidden = false;
    const moment = moments[index];
    next.firstElementChild.textContent = moment.next;
    preview.hidden = index !== 2;
    prev.disabled = !index;
    document.querySelector("[data-position]").textContent =
      index === hypothetical ? "What if" : `0${index + 1} / 0${last + 1}`;
    document.querySelector("[data-announcement]").textContent = scene.querySelector("div").textContent;
    if (document.activeElement === document.body || (!index && document.activeElement === prev))
      next.focus({ preventScroll: true });
    const story = document.getElementById("discovery");
    if (story.getBoundingClientRect().top < 0 || next.getBoundingClientRect().bottom > innerHeight)
      story.scrollIntoView({ block: "start" });
  }

  next.onclick = () => show(index === hypothetical ? 2 : index === last ? 0 : index + 1);
  prev.onclick = () => show(index === hypothetical ? 2 : index - 1);
  preview.onclick = () => show(hypothetical);

  for (const button of document.querySelectorAll("[data-inspect]")) {
    button.onclick = () => {
      const project = moments[index].projects[button.dataset.inspect];
      evidence.querySelector("h2").textContent = project.name;
      const count = project.requirements.filter((r) => r.sources.length).length;
      evidence.querySelector("[data-result]").textContent =
        `${count}/3 requirements supported. ${project.ready ? "Ready for field trial review." : "Further evidence needed."}`;
      const items = project.requirements.map(({ text, sources }) => {
        const item = document.createElement("li");
        const detail = document.createElement("small");
        item.textContent = text;
        if (!sources.length) item.setAttribute("data-missing", "");
        detail.textContent = sources.join(" or ") || "Waiting for a qualifying result";
        item.append(detail);
        return item;
      });
      evidence.querySelector("ul").replaceChildren(...items);
      evidence.showModal();
    };
  }
  evidence.querySelector("button").onclick = () => evidence.close();
  evidence.onclick = (e) => {
    if (e.target === evidence) evidence.close();
  };
}
