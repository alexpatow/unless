import { basename, resolve } from "node:path";
import { mkdirSync, rmSync } from "node:fs";

function run(...cmd: string[]) {
  const result = Bun.spawnSync(cmd, { stderr: "inherit" });
  if (!result.success) throw new Error(`${cmd.join(" ")} failed\n${result.stdout.toString()}`);
  return result.stdout.toString();
}

// Compile only the dependency-free library. Site builds need neither the
// workspace dependency index nor the storage and transport crates.
export async function buildLibrary(output: string) {
  const { version, edition } = Bun.TOML.parse(await Bun.file("Cargo.toml").text()).workspace.package;
  const dir = resolve("site/.generated/rust");
  mkdirSync(dir, { recursive: true });
  const lib = resolve(dir, "libunless.rlib");
  const source = ["crates/unless/src/lib.rs", "--crate-name", "unless", "--edition", edition];
  run("rustc", ...source, "--crate-type=rlib", "-o", lib);
  run("rustdoc", ...source, "--crate-version", version, "-o", output);
  rmSync(resolve(output, ".lock"), { force: true });
  const flags = ["--edition", edition, "--extern", `unless=${lib}`];
  return {
    version: version as string,
    runExample(path: string) {
      const file = resolve(dir, basename(path, ".rs") + (process.platform === "win32" ? ".exe" : ""));
      run("rustc", path, ...flags, "-o", file);
      return run(file);
    },
    testMarkdown(path: string) {
      run("rustdoc", "--test", path, ...flags);
    },
  };
}
