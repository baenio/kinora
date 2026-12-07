// Rasterise the vendored Lucide SVGs in `assets/icons/lucide` to 64px white
// PNGs in `assets/icons/png`, which are embedded by `crates/kinora-ui`.
//
// Requires `puppeteer-core` and a local Chromium/Edge. From a checkout:
//
//     npm install --no-save puppeteer-core
//     node scripts/icons.js
//
// Then regenerate the Rust table with `python scripts/icons.py`.
const fs = require("fs");
const path = require("path");

const repo = path.resolve(__dirname, "..");
const src = path.join(repo, "assets", "icons", "lucide");
const out = path.join(repo, "assets", "icons", "png");

let puppeteer;
try {
  puppeteer = require("puppeteer-core");
} catch {
  puppeteer = require(path.join(repo, "node_modules", "puppeteer-core"));
}

const candidates = [
  process.env.CHROME_PATH,
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "C:/Program Files/Microsoft/Edge/Application/msedge.exe",
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "/usr/bin/chromium",
  "/usr/bin/google-chrome",
].filter(Boolean);
const executablePath = candidates.find((p) => fs.existsSync(p));
if (!executablePath) {
  console.error("No Chromium/Edge binary found; set CHROME_PATH.");
  process.exit(1);
}

const files = fs.readdirSync(src).filter((f) => f.endsWith(".svg"));
let body = "";
for (const f of files) {
  const name = f.replace(".svg", "");
  const svg = fs.readFileSync(path.join(src, f), "utf8").replace(/<!--[\s\S]*?-->/g, "");
  body += `<div class="icon" data-name="${name}">${svg}</div>`;
}

const html = `<!doctype html><html><head><style>
html,body{margin:0;padding:0;background:transparent}
.icon{width:64px;height:64px;display:grid;place-items:center;background:transparent}
.icon svg{width:64px;height:64px;color:#fff;stroke:#fff;fill:none}
</style></head><body>${body}</body></html>`;

(async () => {
  const browser = await puppeteer.launch({
    executablePath,
    headless: "new",
    args: ["--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1"],
    defaultViewport: { width: 200, height: 200, deviceScaleFactor: 1 },
  });
  const page = await browser.newPage();
  await page.setContent(html, { waitUntil: "load" });
  fs.mkdirSync(out, { recursive: true });
  for (const f of files) {
    const name = f.replace(".svg", "");
    const el = await page.$(`[data-name="${name}"]`);
    if (!el) {
      console.log("no element", name);
      continue;
    }
    await el.screenshot({ path: path.join(out, name + ".png"), omitBackground: true });
  }
  await browser.close();
  console.log("wrote", files.length, "icons");
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
