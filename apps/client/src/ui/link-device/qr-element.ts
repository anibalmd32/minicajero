import { qrMatrix } from "../qr";
import { darkPath } from "../qr/svg";

const SVG_NS = "http://www.w3.org/2000/svg";
const QUIET_ZONE = 4;

function svgChild(name: string, attributes: Record<string, string>): SVGElement {
  const element = document.createElementNS(SVG_NS, name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value);
  return element;
}

/** QR de `text` como elemento SVG creado con el DOM, sin `innerHTML` ni estilos en línea. */
export function qrSvgElement(text: string, label: string): SVGElement {
  const modules = qrMatrix(text).modules;
  const side = String(modules.length + QUIET_ZONE * 2);
  const svg = svgChild("svg", {
    viewBox: `0 0 ${side} ${side}`,
    "shape-rendering": "crispEdges",
    role: "img",
    "aria-label": label,
    class: "block h-auto w-full",
  });
  svg.append(
    svgChild("rect", { width: side, height: side, fill: "#fff" }),
    svgChild("path", { fill: "#000", d: darkPath(modules, QUIET_ZONE) }),
  );
  return svg;
}
