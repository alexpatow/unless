import { transformFileSync } from "@babel/core";
import stylex, { type Rule } from "@stylexjs/babel-plugin";
import { plugin } from "bun";

// Compile the server templates' styles before rendering. Only CSS goes to the browser.
const rules: Rule[] = [];
plugin({
  name: "stylex",
  setup(builder) {
    builder.onLoad({ filter: /\.stylex\.js$/ }, ({ path }) => {
      const result = transformFileSync(path, {
        babelrc: false,
        configFile: false,
        plugins: [[stylex, { dev: false, runtimeInjection: false }]],
      });
      if (!result?.code) throw new Error(`Could not compile ${path}`);
      rules.push(...(result.metadata as { stylex: Rule[] }).stylex);
      return { contents: result.code, loader: "js" };
    });
  },
});

export function stylesheet() {
  if (!rules.length) throw new Error("StyleX did not produce any CSS");
  return stylex.processStylexRules(rules);
}
