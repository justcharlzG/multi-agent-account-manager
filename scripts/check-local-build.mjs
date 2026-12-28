// Local self-use build guard.
//
// Fails if any private-overlay path exists or any author-server build
// variable is set, so this tree can only produce a public-source build
// with no author server / relay / signing key injected.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const forbiddenPaths = [
  ".pro-overlay",
  "src/extensions/local",
  "src-tauri/src/extensions_local",
  "src-tauri/capabilities/extensions-local.json",
  "src-tauri/tauri.desktop.pro.conf.json",
];

const forbiddenEnv = [
  "DIEHAO_SERVER_URL",
  "DIEHAO_PRO_PUBLIC_KEY_B64",
  "MAAM_RELAY_URL",
];

const problems = [];

for (const rel of forbiddenPaths) {
  if (fs.existsSync(path.join(root, rel))) {
    problems.push(`private overlay path exists: ${rel}`);
  }
}

for (const key of forbiddenEnv) {
  if ((process.env[key] || "").trim()) {
    problems.push(`author-server build variable is set: ${key}`);
  }
}

const edition = (process.env.DIEHAO_EDITION || "").trim();
if (edition && edition.toLowerCase() !== "community") {
  problems.push(`DIEHAO_EDITION must be unset or "community", got: ${edition}`);
}

// The old build injected these from .env.local; refuse if still present there.
for (const rel of [".env.local", "src-tauri/src/extensions_local/pro.env"]) {
  const file = path.join(root, rel);
  if (!fs.existsSync(file)) continue;
  const text = fs.readFileSync(file, "utf8");
  for (const key of [...forbiddenEnv, "DIEHAO_EDITION"]) {
    const re = new RegExp(`^\\s*(?:export\\s+)?${key}\\s*=\\s*\\S`, "m");
    if (re.test(text)) {
      problems.push(`${rel} defines ${key}`);
    }
  }
}

if (problems.length) {
  console.error("[check-local-build] refusing to build:");
  for (const p of problems) console.error(`  - ${p}`);
  process.exit(1);
}

console.log("[check-local-build] ok: no private overlay, no author-server variables");
