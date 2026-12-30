import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";

const distDir = path.resolve(process.argv[2] || "dist");
const indexPath = path.join(distDir, "index.html");

if (!fs.existsSync(indexPath)) {
  console.error(`Missing ${indexPath}`);
  process.exit(1);
}

const html = fs.readFileSync(indexPath, "utf8");
const scriptPattern = /<script\s+type="module">([\s\S]*?)<\/script>/gi;
let replaced = 0;

const updated = html.replace(scriptPattern, (_match, body) => {
  const code = body.trim() + "\n";
  const shortHash = crypto.createHash("sha256").update(code).digest("hex").slice(0, 16);
  const sriHash = crypto.createHash("sha384").update(code).digest("base64");
  const filename = `bootstrap-${shortHash}.js`;
  fs.writeFileSync(path.join(distDir, filename), code, { mode: 0o644 });
  replaced += 1;
  return `<script type="module" src="/${filename}" crossorigin="anonymous" integrity="sha384-${sriHash}"></script>`;
});

if (replaced === 0) {
  console.error("No Trunk inline module bootstrap script found in dist/index.html.");
  process.exit(1);
}

// Fail the build if any executable inline <script> remains (JSON-LD data blocks are excluded).
const leftover = updated.match(
  /<script\b(?![^>]*\bsrc=)(?![^>]*\btype=["']application\/ld\+json["'])[^>]*>/gi
);
if (leftover) {
  console.error(`Unexpected inline script tag(s) remain: ${leftover.join(", ")}`);
  process.exit(1);
}

fs.writeFileSync(indexPath, updated, { mode: 0o644 });
console.log(`Externalized ${replaced} inline bootstrap script(s) with SRI sha384.`);
