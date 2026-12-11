import { expect, test } from "bun:test";
import { linkTargetFromUrl } from "./link-target";

test("un enlace de vínculo abre /vincular con su código", () => {
  expect(linkTargetFromUrl("https://minicajero.app/vincular#c=ABCD2345")).toBe("/vincular#c=ABCD2345");
  expect(linkTargetFromUrl("https://minicajero.app/vincular/#c=abcd-2345")).toBe("/vincular#c=ABCD2345");
});

test("rechaza otras rutas, http y códigos que no son de vínculo", () => {
  expect(linkTargetFromUrl("https://minicajero.app/ventas#c=ABCD2345")).toBeNull();
  expect(linkTargetFromUrl("http://minicajero.app/vincular#c=ABCD2345")).toBeNull();
  expect(linkTargetFromUrl("https://minicajero.app/vincular#c=ABCDE")).toBeNull();
  expect(linkTargetFromUrl("https://minicajero.app/vincular#c=ABCDIL01")).toBeNull();
  expect(linkTargetFromUrl("https://minicajero.app/vincular#c=<script>")).toBeNull();
  expect(linkTargetFromUrl("no es un enlace")).toBeNull();
});
