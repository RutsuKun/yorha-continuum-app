export function getRendererUrl(windowLabel: string, route?: string | null): string {
  const baseUrl = process.env.NODE_ENV === "development"
    ? "http://localhost:5173"
    : "app://renderer/index.html";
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
    : `app://renderer/${documentName}`;
  const url = new URL(baseUrl);

  url.searchParams.set("windowLabel", windowLabel);

  return url.toString();
}
