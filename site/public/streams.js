// Each instance is a strand from the underlying SVG. Sample it with a
// fine grain of points and give the strands depth near the pointer.
const vertex = `#version 300 es
layout(location=0) in vec4 start;
layout(location=1) in vec4 end;
layout(location=2) in float flow;
uniform float previous[7];
uniform float current[7];
uniform float progress;
uniform float scale;
uniform vec2 pointer;
out vec4 color;

float hash(uint x) {
  x ^= x >> 16;
  x *= 0x7feb352du;
  x ^= x >> 15;
  x *= 0x846ca68bu;
  x ^= x >> 16;
  return float(x) / 4294967296.;
}

void main() {
  uint strand = uint(gl_InstanceID);
  uint seed = uint(gl_VertexID) + strand * 1024u;
  float t = hash(seed + 1u);
  float q = 1. - t;
  vec2 p = q*q*q * start.xy + 3.*q*t*(q*start.zw + t*end.xy) + t*t*t*end.zw;
  float depth = hash(strand) - .5;
  float focus = exp(-dot(p-pointer,p-pointer)/18000.);
  float spread = 4.*t*q;
  float scatter = hash(seed + 800001u);
  p.y += spread * (depth*focus*85. + (hash(seed + 400001u)-.5) * (4.+92.*pow(scatter,6.)));
  float edge = smoothstep(0.,175.,min(p.x,1200.-p.x));
  // Carry each edit downstream along the diagram. A lost path leaves a
  // faint trace so its destination is still legible.
  int branch = int(flow);
  float sweep = smoothstep(0., .35, progress - .65*clamp(p.x/1200.,0.,1.));
  float strength = mix(previous[branch],current[branch],sweep);
  float highlight = step(4., flow) * mix(previous[6],current[6],sweep);
  vec3 ink = mix(vec3(.05), vec3(.99,.25,.045),highlight);
  color = vec4(ink, (.40 + .3*depth + highlight*.18)*edge*mix(.055,1.,strength));
  gl_PointSize = max(1.,scale*(1.15+depth*.7));
  gl_Position = vec4(p.x/600.-1.,1.-p.y/200.,0.,1.);
}`;
const fragment = `#version 300 es
precision mediump float;
in vec4 color;
out vec4 pixel;
void main(){
  float d = length(gl_PointCoord-.5);
  pixel = vec4(color.rgb, color.a*(1.-smoothstep(.2,.5,d)));
}`;

function render(plot, flows, motion) {
  const canvas = plot.querySelector("canvas");
  const gl = canvas.getContext("webgl2", { antialias: false, powerPreference: "low-power" });
  if (!gl) return;
  const paths = plot.querySelector("[data-bundles]");
  const program = gl.createProgram();
  for (const [type, src] of [
    [gl.VERTEX_SHADER, vertex],
    [gl.FRAGMENT_SHADER, fragment],
  ]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, src);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) console.warn(gl.getShaderInfoLog(shader));
    gl.attachShader(program, shader);
    gl.deleteShader(shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    console.warn(gl.getProgramInfoLog(program));
    return;
  }
  gl.useProgram(program);
  const data = [];
  for (const [index, group] of flows.entries()) {
    for (const path of group.children) {
      data.push(...path.getAttribute("d").match(/-?\d+/g).map(Number), index);
    }
  }
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data), gl.STATIC_DRAW);
  for (const i of [0, 1, 2]) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, i === 2 ? 1 : 4, gl.FLOAT, false, 36, 16 * i);
    gl.vertexAttribDivisor(i, 1);
  }
  const pointer = gl.getUniformLocation(program, "pointer"),
    scale = gl.getUniformLocation(program, "scale");
  gl.enable(gl.BLEND);
  gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  let frame = 0,
    samples = 0,
    x = -500,
    y = -500;
  const previous = gl.getUniformLocation(program, "previous[0]");
  const current = gl.getUniformLocation(program, "current[0]");
  const progress = gl.getUniformLocation(program, "progress");
  let values = flows.map(() => 1),
    started = -Infinity;
  gl.uniform1fv(previous, values);
  gl.uniform1fv(current, values);
  function draw() {
    frame = 0;
    const fraction = motion.matches ? 1 : Math.min(1, (performance.now() - started) / 560);
    gl.uniform1f(progress, fraction);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(pointer, x, y);
    gl.drawArraysInstanced(gl.POINTS, 0, samples, data.length / 9);
    if (fraction < 1) frame = requestAnimationFrame(draw);
  }
  const resize = new ResizeObserver(() => {
    const dpr = Math.min(devicePixelRatio, 2);
    canvas.width = Math.round(plot.clientWidth * dpr);
    canvas.height = Math.round(plot.clientHeight * dpr);
    gl.viewport(0, 0, canvas.width, canvas.height);
    // Keep density similar on a small screen, where a pixel covers
    // more of each curve. A strand must fit within its 1024 seeds.
    const size = Math.max(0.85, plot.clientWidth / 1152);
    samples = Math.min(1024, Math.round((plot.clientWidth * plot.clientHeight) / (720 * size * size)));
    gl.uniform1f(scale, size * dpr);
    cancelAnimationFrame(frame);
    draw();
  });
  function move(event) {
    const rect = plot.getBoundingClientRect();
    const track = event.type === "pointermove" && !motion.matches && event.pointerType === "mouse";
    if (!track && x === -500) return;
    x = track ? ((event.clientX - rect.left) / rect.width) * 1200 : -500;
    y = track ? ((event.clientY - rect.top) / rect.height) * 400 : -500;
    if (!frame) frame = requestAnimationFrame(draw);
  }
  canvas.addEventListener("webglcontextlost", () => {
    resize.disconnect();
    cancelAnimationFrame(frame);
    motion.removeEventListener("change", move);
    plot.removeEventListener("pointermove", move);
    plot.removeEventListener("pointerleave", move);
    canvas.hidden = true;
    paths.removeAttribute("opacity");
  });
  canvas.hidden = false;
  paths.setAttribute("opacity", ".46");
  resize.observe(plot);
  plot.addEventListener("pointermove", move);
  plot.addEventListener("pointerleave", move);
  motion.addEventListener("change", move);
  return (visible, restart) => {
    if (canvas.hidden) return;
    gl.uniform1fv(previous, restart ? values.map(() => 0) : values);
    values = visible.map(Number);
    gl.uniform1fv(current, values);
    started = performance.now();
    if (!frame) frame = requestAnimationFrame(draw);
  };
}

// The three low bits indicate withdrawn sources. The build evaluates all
// eight combinations in Rust. Playback reveals the first edit in two beats.
const story = [
  { mask: 6, text: "A piece of evidence arrives." },
  { mask: 6, text: "It supports the first claim. One requirement remains." },
  { mask: 2, text: "The other claim gains support. The decision becomes possible." },
  { mask: 0, text: "A second, independent source supports the first claim." },
  { mask: 1, text: "The original source is withdrawn." },
  { mask: 1, text: "The decision holds. The second source is now essential." },
];

function interactiveGraph(plot) {
  const states = JSON.parse(plot.dataset.states);
  const sources = [...plot.querySelectorAll("[data-source]")];
  const results = [...plot.querySelectorAll("[data-result]")];
  const flows = [...plot.querySelectorAll("[data-flow]")];
  const controls = plot.parentElement.querySelector("[data-transport]");
  const play = controls.querySelector("[data-play]");
  const back = controls.querySelector("[data-prev-step]");
  const next = controls.querySelector("[data-next-step]");
  const reset = controls.querySelector("[data-reset]");
  const counter = controls.querySelector("[data-step]");
  const status = controls.querySelector("[role=status]");
  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  let mask = 0,
    step = -1,
    timer,
    animate;

  function explain() {
    const [first, second, decision] = states[mask];
    if (decision)
      return mask === 0
        ? "Which source can you remove without changing the decision?"
        : `The decision holds. The ${mask & 1 ? "second" : "first"} source is now essential.`;
    if (!first && !second) return "Neither claim has support. Restore a source for each.";
    if (!first) return "The first claim lost both sources. Restore either one.";
    return "The second claim lost its only source. The decision needs both claims.";
  }

  function update(restart = false) {
    const visible = sources.map((button, i) => {
      const present = !(mask & (1 << i));
      button.setAttribute("aria-pressed", String(present));
      return present;
    });
    results.forEach((node, i) => {
      const supported = states[mask][i] && step !== 0;
      visible.push(supported);
      node.toggleAttribute("data-off", !supported);
      node.toggleAttribute(
        "data-trace",
        step === story.length - 1 || (step === 1 && i === 0) || (step === 3 && i === 2),
      );
      const standing = step === 0 && i === 0 ? "pending" : supported ? "supported" : "unsupported";
      node.setAttribute("aria-label", node.dataset.result + " " + standing);
    });
    // Keep the first incoming strand separate while revealing its effect.
    const [a, b, c, first, second, decision] = visible;
    const paths = [a, a && step !== 0, b, c, first, second, decision];
    flows.forEach((group, i) => group.toggleAttribute("data-off", !paths[i]));
    plot.toggleAttribute("data-waiting", !decision);
    animate?.(paths, restart);
    status.textContent = story[step]?.text ?? explain();
    counter.textContent = step < 0 ? "– / " + story.length : step + 1 + " / " + story.length;
    back.disabled = step < 0;
    next.disabled = step === story.length - 1;
    reset.disabled = step < 0 && mask === 0;
  }
  function pause() {
    clearTimeout(timer);
    play.removeAttribute("data-playing");
    play.setAttribute("aria-label", step === story.length - 1 ? "Replay sequence" : "Play sequence");
  }
  function show(index, playing = false) {
    step = index;
    mask = story[step]?.mask ?? 0;
    pause();
    update(playing && index === 0);
    if (!playing || step === story.length - 1) return;
    play.setAttribute("data-playing", "");
    play.setAttribute("aria-label", "Pause sequence");
    timer = setTimeout(() => show(step + 1, true), step === 2 || step === 3 ? 3400 : 2400);
  }
  sources.forEach((button, i) => {
    button.disabled = false;
    button.onclick = () => {
      step = -1;
      pause();
      mask ^= 1 << i;
      update();
    };
  });
  back.onclick = () => show(step - 1);
  next.onclick = () => show(step + 1);
  reset.onclick = () => show(-1);
  play.onclick = () => {
    if (play.hasAttribute("data-playing")) pause();
    else show((step + 1) % story.length, true);
  };
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) pause();
  });
  controls.hidden = false;
  update();
  animate = render(plot, flows, motion);
}
interactiveGraph(document.querySelector("[data-graph]"));
