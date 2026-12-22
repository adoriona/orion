import { readFileSync } from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import { resolve } from "node:path";
import type { ViteDevServer } from "vite";
import type { BundleFont } from "./fonts.ts";
import { type PreviewPage, previewHtml } from "./preview-html.ts";

const FONT_ROUTE = "/__orion/fonts/";
const FONT_URL = new RegExp(`^${FONT_ROUTE}(\\d+)$`);
const PAGE_URLS = new Set(["/", "/index.html"]);
const FONT_TYPE = "font/ttf";
const HTML_TYPE = "text/html";
const CONTENT_TYPE = "Content-Type";

type Next = () => void;
type ServedPage = Omit<PreviewPage, "fonts"> & { fonts: () => BundleFont[] };

function serveFont(res: ServerResponse, path: string | undefined, root: string, next: Next) {
  if (!path) return next();
  res.setHeader(CONTENT_TYPE, FONT_TYPE);
  res.end(readFileSync(resolve(root, path)));
}

export function previewMiddleware(server: ViteDevServer, page: ServedPage, root: () => string) {
  return async (req: IncomingMessage, res: ServerResponse, next: Next): Promise<void> => {
    const url = (req.url ?? "/").split("?")[0];
    const font = FONT_URL.exec(url);
    if (font) return serveFont(res, page.fonts()[Number(font[1])]?.file, root(), next);
    if (!PAGE_URLS.has(url)) return next();
    const fonts = page.fonts().map(({ family, weight }, i) => ({
      url: `${FONT_ROUTE}${i}`,
      family,
      weight,
    }));
    const html = await server.transformIndexHtml(req.url ?? "/", previewHtml({ ...page, fonts }));
    res.setHeader(CONTENT_TYPE, HTML_TYPE);
    res.end(html);
  };
}
