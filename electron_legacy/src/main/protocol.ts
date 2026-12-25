import path from "node:path";
import { pathToFileURL } from "node:url";

import { net, protocol } from "electron";

import { LEGACY_APP_PROTOCOL, PRODUCTION_APP_HOST, RENDERER_PROTOCOL_HOST } from "../types/appUrls";

const RENDERER_ROOT = path.join(__dirname, "..", RENDERER_PROTOCOL_HOST);

export function registerAppProtocolScheme(): void {
  protocol.registerSchemesAsPrivileged([
    {
      scheme: LEGACY_APP_PROTOCOL,
      privileges: {
        standard: true,
        secure: true,
        supportFetchAPI: true,
      },
    },
  ]);
}

export function registerAppProtocolHandler(): void {
  protocol.handle(LEGACY_APP_PROTOCOL, (request) => {
    const { host, pathname } = new URL(request.url);

    if (host !== RENDERER_PROTOCOL_HOST) {
      return new Response("Not found", { status: 404 });
    }

    return serveRendererFile(pathname);
  });

  if (process.env.NODE_ENV !== "development") {
    protocol.handle("http", (request) => {
      const url = new URL(request.url);

      if (url.hostname === PRODUCTION_APP_HOST) {
        return serveRendererFile(url.pathname);
      }

      return net.fetch(request, { bypassCustomProtocolHandlers: true });
    });
  }
}

function serveRendererFile(pathname: string): Promise<Response> | Response {
  const filePath = getSafeRendererFilePath(pathname);

  if (!filePath) {
    return new Response("Bad request", { status: 400 });
  }

  return net.fetch(pathToFileURL(filePath).toString());
}

function getSafeRendererFilePath(pathname: string): string | null {
  let decodedPathname: string;

  try {
    decodedPathname = decodeURIComponent(pathname);
  } catch {
    return null;
  }

  const relativeFilePath = decodedPathname.replace(/^\/+/, "") || "index.html";
  const resolvedFilePath = path.resolve(RENDERER_ROOT, relativeFilePath);
  const relativeToRendererRoot = path.relative(RENDERER_ROOT, resolvedFilePath);
  const isSafePath =
    !relativeToRendererRoot.startsWith("..") && !path.isAbsolute(relativeToRendererRoot);

  return isSafePath ? resolvedFilePath : null;
}
