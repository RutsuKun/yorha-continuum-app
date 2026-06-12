import { PRODUCTION_APP_ORIGIN } from "../../types/appUrls";

export function getRendererUrl(windowLabel: string, route?: string | null): string {
  const baseUrl = process.env.NODE_ENV === "development"
    ? "http://localhost:5173"
    : PRODUCTION_APP_ORIGIN;
  const url = new URL(baseUrl);

  url.searchParams.set("windowLabel", windowLabel);

  if (route) {
    url.searchParams.set("route", route);
  }

  return url.toString();
}

export function getRendererDocumentUrl(documentName: string, windowLabel: string): string {
  const baseUrl = process.env.NODE_ENV === "development"
    ? `http://localhost:5173/${documentName}`
    : `${PRODUCTION_APP_ORIGIN}/${documentName}`;
  const url = new URL(baseUrl);

  url.searchParams.set("windowLabel", windowLabel);

  return url.toString();
}
