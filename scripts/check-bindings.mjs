import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const bindingsRelativePath = "src/integrations/tauri/bindings.ts";
const bindingsPath = join(repositoryRoot, bindingsRelativePath);

function run(command, args, options = {}) {
  return spawnSync(command, args, {
    cwd: repositoryRoot,
    encoding: "utf8",
    ...options,
  });
}

if (!existsSync(bindingsPath)) {
  console.error(`Generated bindings are missing: ${bindingsRelativePath}`);
  process.exit(1);
}

const trackedCheck = run("git", ["ls-files", "--error-unmatch", "--", bindingsRelativePath]);
if (trackedCheck.status !== 0) {
  console.error(`Generated bindings are not tracked by Git: ${bindingsRelativePath}`);
  process.exit(1);
}

const indexedBindings = run("git", ["show", `:${bindingsRelativePath}`], { encoding: null });
if (indexedBindings.status !== 0) {
  console.error("Could not read the tracked bindings file from the Git index.");
  process.exit(1);
}

const tempDirectory = mkdtempSync(join(tmpdir(), "gamevault-bindings-"));
const generatedPath = join(tempDirectory, "bindings.ts");

try {
  const generation = run(
    "cargo",
    ["test", "--manifest-path", "src-tauri/Cargo.toml", "--lib", "export_typescript_bindings"],
    {
      env: { ...process.env, GAMEVAULT_BINDINGS_OUT: generatedPath },
      stdio: "inherit",
    },
  );

  if (generation.error || generation.status !== 0) {
    console.error(generation.error ?? "Binding generation failed.");
    process.exitCode = generation.status ?? 1;
  } else if (!existsSync(generatedPath)) {
    console.error("Tauri Specta did not create the temporary bindings file.");
    process.exitCode = 1;
  } else {
    const generatedBindings = readFileSync(generatedPath);
    const workingBindings = readFileSync(bindingsPath);
    if (!generatedBindings.equals(indexedBindings.stdout)) {
      console.error("Generated bindings differ from the tracked Git version.");
      console.error("Run `npm.cmd run bindings:generate`, review, then stage the generated file.");
      process.exitCode = 1;
    }
    if (!generatedBindings.equals(workingBindings)) {
      console.error("The working bindings file differs from the generated output.");
      process.exitCode = 1;
    }
  }
} finally {
  rmSync(tempDirectory, { recursive: true, force: true });
}
