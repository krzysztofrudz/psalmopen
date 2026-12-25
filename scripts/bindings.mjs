import { execFileSync } from "node:child_process";
import { cpSync, existsSync, lstatSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";

const target = "src/types/generated";
const output = mkdtempSync(join(tmpdir(), "psalmopen-bindings-"));

function files(dir) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter(entry => !entry.isDirectory())
    .map(entry => relative(dir, join(entry.parentPath, entry.name)));
}

try {
  execFileSync("cargo", [
    "test", "--locked", "--manifest-path", "src-tauri/Cargo.toml",
    "contracts::tests::app_info_binding", "--", "--exact",
  ], { env: { ...process.env, PSALMOPEN_BINDINGS_OUT: output }, stdio: "inherit" });

  if (!existsSync(join(output, "AppInfo.ts"))) throw new Error("Missing Rust export");
  if (process.argv[2] === "generate") {
    rmSync(target, { recursive: true, force: true });
    cpSync(output, target, { recursive: true });
  } else {
    const paths = new Set([...files(output), ...files(target)]);
    for (const path of [...paths].sort()) {
      const expected = join(output, path);
      const actual = join(target, path);
      if (!existsSync(expected) || !lstatSync(actual, { throwIfNoEntry: false })?.isFile() ||
          !readFileSync(expected).equals(readFileSync(actual))) {
        console.error(`IPC binding mismatch: ${actual}`);
        process.exitCode = 1;
      }
    }
    if (process.exitCode) console.error("Run pnpm bindings:generate and review the changes.");
  }
} finally {
  rmSync(output, { recursive: true, force: true });
}
