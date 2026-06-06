import { net, protocol } from "electron";
import path from "node:path";

export function registerAppProtocolScheme(): void {
  protocol.registerSchemesAsPrivileged([
    {
      scheme: "app",
      privileges: {
        standard: true,
        secure: true,
        supportFetchAPI: true
      }
    }
  ]);
}

export function registerAppProtocolHandler(): void {
  protocol.handle("app", (request) => {
    const url = request.url.replace("app://", "");
    const filePath = path.join(__dirname, "..", url);

    return net.fetch(`file://${filePath}`);
  });
}
