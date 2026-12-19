import { readFileSync } from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import { resolve } from "node:path";
import type { ViteDevServer } from "vite";
import { previewHtml } from "./preview-html.ts";

const FONT_ROUTE = "/__orion/fonts/";
const FONT_URL = new RegExp(`^${FONT_ROUTE}(\\d+)$`);
const PAGE_URLS = new Set(["/", "/index.html"]);
const FONT_TYPE = "font/ttf";
const HTML_TYPE = "text/html";
const CONTENT_TYPE = "Content-Type";

type Next = () => void;

function serveFont(res: ServerResponse, path: string | undefined, root: string, next: Next) {
  if (!path) return next();
  res.setHeader(CONTENT_TYPE, FONT_TYPE);
  res.end(readFileSync(resolve(root, path)));
}

export function previewMiddleware(
  server: ViteDevServer,
  entry: string,
  fonts: string[],
  root: () => string,
) {
  return async (req: IncomingMessage, res: ServerResponse, next: Next): Promise<void> => {
    const url = (req.url ?? "/").split("?")[0];
    const font = FONT_URL.exec(url);
    if (font) return serveFont(res, fonts[Number(font[1])], root(), next);
    if (!PAGE_URLS.has(url)) return next();
    const fontUrls = fonts.map((_, i) => `${FONT_ROUTE}${i}`);
    const html = await server.transformIndexHtml(req.url ?? "/", previewHtml(entry, fontUrls));
    res.setHeader(CONTENT_TYPE, HTML_TYPE);
    res.end(html);
  };
}
