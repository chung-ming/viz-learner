import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const distDir = path.resolve(__dirname, "../dist");
const basePrefix = "/viz-learner";
const port = Number(process.env.PORT || 4173);

const mimeTypes = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".json": "application/json; charset=utf-8",
  ".webmanifest": "application/manifest+json; charset=utf-8",
};

const server = http.createServer((req, res) => {
  const url = new URL(req.url || "/", `http://127.0.0.1:${port}`);
  if (!url.pathname.startsWith(basePrefix)) {
    res.writeHead(404, { "Content-Type": "text/plain" });
    res.end("Not Found (outside /viz-learner/)");
    return;
  }

  let rel = url.pathname.slice(basePrefix.length);
  if (rel === "" || rel === "/") {
    rel = "/index.html";
  }

  const candidate = path.join(distDir, rel);
  const safePath = path.normalize(candidate);
  if (!safePath.startsWith(distDir)) {
    res.writeHead(403);
    res.end("Forbidden");
    return;
  }

  if (fs.existsSync(safePath) && fs.statSync(safePath).isFile()) {
    const ext = path.extname(safePath);
    res.writeHead(200, {
      "Content-Type": mimeTypes[ext] || "application/octet-stream",
    });
    fs.createReadStream(safePath).pipe(res);
    return;
  }

  const fallback = path.join(distDir, "404.html");
  if (fs.existsSync(fallback)) {
    res.writeHead(404, { "Content-Type": "text/html; charset=utf-8" });
    fs.createReadStream(fallback).pipe(res);
    return;
  }

  res.writeHead(404);
  res.end("Missing dist/404.html");
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Static SPA server ready at http://127.0.0.1:${port}${basePrefix}/`);
});
