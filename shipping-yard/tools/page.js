// Shared by the checks: serves the built page from dist/ and opens it in headless Chromium.
// ROOT=<folder> checks a build that lies elsewhere.
const { chromium } = require("playwright");
const fs = require("fs"), http = require("http"), path = require("path");

const root = path.resolve(process.env.ROOT || path.join(__dirname, "../dist"));
const shots = path.join(__dirname, "shots");
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".jpg": "image/jpeg", ".json": "application/json" };
// WebGPU without a graphics card, on a canvas that still shows up in screenshots.
const flags = [
  "--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-webgpu-adapter=swiftshader", "--ignore-gpu-blocklist",
  "--use-angle=swiftshader", "--use-vulkan=swiftshader", "--disable-vulkan-surface",
];

async function start() {
  if (!fs.existsSync(path.join(root, "yard_bg.wasm"))) throw new Error(`There is no built page in ${root}. Run build.sh first.`);
  fs.mkdirSync(shots, { recursive: true });
  const server = http.createServer((ask, answer) => {
    const name = decodeURIComponent(ask.url.split(/[?#]/)[0]);
    const file = path.join(root, name === "/" ? "index.html" : name);
    fs.readFile(file, (error, data) => {
      answer.writeHead(error ? 404 : 200, { "content-type": types[path.extname(file)] || "application/octet-stream" });
      answer.end(data);
    });
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  const browser = await chromium.launch({ args: flags });
  return {
    browser,
    url: `http://127.0.0.1:${server.address().port}/`,
    stop: async () => { await browser.close(); server.close(); },
  };
}

// The loading picture is gone, or it says why the scene cannot run.
const settled = (page, options = {}) => page.waitForFunction(
  () => !document.body.classList.contains("loading") || !document.getElementById("more").hidden, null, { timeout: 60000, ...options });

// How often the page has fetched the program. It asks early, and once must be enough.
const fetched = (page) => page.evaluate(() => performance.getEntriesByType("resource").filter((e) => e.name.endsWith(".wasm")).length);

// One line per check; the run ends with 1 when any of them fails.
function tally(label) {
  let bad = 0;
  return {
    check(name, ok, info = "") {
      if (!ok) { bad++; process.exitCode = 1; }
      console.log(`${ok ? "ok  " : "FAIL"} ${label}: ${name}${info === "" ? "" : `  [${info}]`}`);
    },
    end: () => console.log(`${label}: ${bad ? bad + " failed" : "all passed"}`),
  };
}

module.exports = { start, settled, fetched, tally, shots };
