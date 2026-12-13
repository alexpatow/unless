// SVG and the point renderer share the same cubic curves. Each edge fans
// into a bundle of strands, pinched at the evidence, claims and decision.
export function reasoningPlate(className: string) {
  type Point = [number, number];
  const a: Point = [200, 58],
    b: Point = [200, 200],
    c: Point = [200, 342];
  const first: Point = [600, 110],
    second: Point = [600, 290],
    decision: Point = [1000, 200];
  function bundle(from: Point, to: Point, bend: number, twist: number, strength: number) {
    const [x, y] = from,
      [u, v] = to;
    return Array.from({ length: 42 }, (_, i) => {
      const s = (i / 41) * 2 - 1;
      const bow = Math.sin(s * 3.1) * 0.52;
      const x1 = x + (u - x) * (0.38 + s * 0.15);
      const x2 = u - (u - x) * (0.36 - s * 0.14);
      const y1 = y + bend + strength * (s + bow);
      const y2 = v + twist + strength * (0.9 * s - bow);
      return `<path d="M${x} ${y}C${Math.round(x1)} ${Math.round(y1)} ${Math.round(x2)} ${Math.round(y2)} ${u} ${v}"/>`;
    }).join("");
  }
  function node([x, y]: Point, label: string, source = false) {
    const position = `left:${x / 12}%;top:${y / 4}%`;
    if (source)
      return `<button type="button" style="${position}" aria-label="${label}" aria-pressed="true" data-source disabled></button>`;
    return `<span style="${position}" data-result="${label}" role="img" aria-label="${label} supported"></span>`;
  }
  return `<svg class="${className}" viewBox="0 0 1200 400" preserveAspectRatio="none" role="img" aria-labelledby="graph-title graph-desc">
    <title id="graph-title">How evidence supports a decision</title>
    <desc id="graph-desc">Either of the first two sources supports the first claim. The third source supports the second claim. The decision requires both claims.</desc>
    <defs>
      <linearGradient id="fade"><stop stop-color="#fff" stop-opacity="0"/><stop offset=".14" stop-color="#fff"/><stop offset=".86" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
      <mask id="edges"><rect width="1200" height="400" fill="url(#fade)"/></mask>
    </defs>
    <path d="M200 6V396 M600 6V396 M1000 6V396" stroke="#babbb8" stroke-dasharray="2 5"/>
    <g mask="url(#edges)" fill="none" stroke-width=".8" data-bundles>
      <g stroke="#191919" stroke-opacity=".23">
        <g data-flow>${bundle([-30, 104], a, -38, 0, 66)}</g>
        <g data-flow>${bundle(a, first, -16, 14, 64)}</g>
        <g data-flow>${bundle([-30, 154], b, 38, 10, 72)}${bundle(b, first, 36, -9, 80)}</g>
        <g data-flow>${bundle([-30, 328], c, -9, -5, 67)}${bundle(c, second, 12, -54, 78)}</g>
      </g>
      <g stroke="#f45320" stroke-opacity=".38">
        <g data-flow>${bundle(first, decision, 13, 16, 104)}</g>
        <g data-flow>${bundle(second, decision, 34, -47, 94)}</g>
        <g data-flow>${bundle(decision, [1240, 185], -22, 5, 183)}</g>
      </g>
    </g>
  </svg>
  <canvas aria-hidden="true" class="${className}" hidden></canvas>
  ${node(a, "First source", true)}${node(b, "Second source", true)}${node(c, "Third source", true)}
  ${node(first, "First claim")}${node(second, "Second claim")}${node(decision, "Decision")}`;
}
