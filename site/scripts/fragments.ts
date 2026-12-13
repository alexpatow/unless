import * as stylex from "@stylexjs/stylex";
import { layout } from "../src/styles/layout.stylex.js";
import { guide } from "../src/styles/guide.stylex.js";
import { overview } from "../src/styles/overview.stylex.js";
import { examples } from "../src/styles/examples.stylex.js";
import { icon } from "../src/icons";

export const s = { ...layout, ...guide };
export const o = { ...overview, ...examples };

function cls(...styles: Parameters<typeof stylex.attrs>) {
  return stylex.attrs(...styles).class ?? "";
}

export function codeBlock(code: string, wrap = false, step = false) {
  return `<pre class="${cls(s.pre, step && o.step)}"><button class="${cls(s.copy)}" aria-label="Copy code">${icon("copy")}</button><code class="${cls(s.sample, wrap && s.wrap)}">${code}</code></pre>`;
}

// Highlight only the Rust source we render directly from the crate.
export function rust(source: string) {
  const tokens =
    /(\/\/[^\n]*|"(?:\\.|[^"\\])*"|\b(?:use|pub|fn|let|mut|if|else|while|return|assert_eq|assert|println|Some|Ok)\b)/g;
  return source
    .split(tokens)
    .map((token, i) => {
      const text = Bun.escapeHTML(token);
      if (i % 2 === 0) return text;
      const style = token.startsWith("//") ? o.note : token.startsWith('"') ? o.string : o.token;
      return `<span class="${cls(style)}">${text}</span>`;
    })
    .join("");
}

export function paragraph(text: string) {
  const html = Bun.markdown
    .html(text)
    .trim()
    .replace(/^<p>|<\/p>$/g, "");
  return `<p class="${cls(o.text)}">${html.replaceAll("<a ", `<a class="${cls(s.docLink)}" `).replaceAll("<code>", `<code class="${cls(s.inlineCode)}">`)}</p>`;
}

export type Chapter = { slug: string; title: string; group: string; html: string };
export function prose(html: string) {
  const rewriter = new HTMLRewriter();
  for (const [selector, style] of [
    ["h1", s.docTitle],
    ["h2", s.docHeading],
    ["h3", s.docSubheading],
    ["p", s.docText],
    ["a", s.docLink],
    ["th,td", s.cell],
    ["table", s.table],
    ["blockquote", s.quote],
    ["code", s.inlineCode],
  ] as const) {
    rewriter.on(selector, {
      element(el) {
        el.setAttribute("class", cls(style));
      },
    });
  }
  rewriter.on("table", {
    element(el) {
      el.before(`<div class="${cls(s.tableWrap)}">`, { html: true });
      el.after("</div>", { html: true });
    },
  });
  let first = true;
  rewriter.on("p", {
    element(el) {
      if (first) el.setAttribute("class", cls(s.docText, s.docLead));
      first = false;
    },
  });
  return rewriter
    .transform(html)
    .replace(/<pre><code[^>]*>([\s\S]*?)<\/code><\/pre>/g, (_, code) => codeBlock(code));
}
