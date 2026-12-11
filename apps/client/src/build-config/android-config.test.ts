import { expect, test } from "bun:test";
import { androidBuildConfig, appLinkHost } from "./android-config";

test("el dominio de los enlaces sale de PUBLIC_APP_LINK_HOST o de la API", () => {
  expect(appLinkHost({ PUBLIC_APP_LINK_HOST: "minicajero.app", PUBLIC_API_URL: "https://api.x.com" })).toBe(
    "minicajero.app",
  );
  expect(appLinkHost({ PUBLIC_API_URL: "https://minicajero.app" })).toBe("minicajero.app");
  expect(appLinkHost({})).toBeNull();
});

test("el parche abre la CSP a la API y registra /vincular del dominio", () => {
  const config = androidBuildConfig({ PUBLIC_API_URL: "https://minicajero.app" });
  expect(config.app.security.csp["connect-src"]).toContain("wss://minicajero.app");
  expect(config.plugins["deep-link"].mobile).toEqual([
    { scheme: ["https"], host: "minicajero.app", pathPrefix: ["/vincular"], appLink: true },
  ]);
});
