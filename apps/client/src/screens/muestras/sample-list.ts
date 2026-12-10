import { ApiError } from "../../api/api-error";
import { createList, type ListController } from "../../ui/list";
import type { ListPage } from "../../ui/list-pages";
import { renderMoney } from "../../ui/money-render";
import { type SampleProduct, sampleCatalog } from "./sample-products";

type Mode = "ready" | "empty" | "error";

const PAGE_SIZE = 10;
const LOAD_DELAY_MS = 500;
const CATALOG = sampleCatalog(45);

async function loadPage(mode: Mode, offset: number): Promise<ListPage<SampleProduct>> {
  await new Promise((resolve) => window.setTimeout(resolve, LOAD_DELAY_MS));
  if (mode === "error") throw new ApiError(500, "No pudimos cargar los productos. Inténtalo de nuevo");
  const items = mode === "empty" ? [] : CATALOG.slice(offset, offset + PAGE_SIZE);
  return { items, total: mode === "empty" ? 0 : CATALOG.length, limit: PAGE_SIZE, offset };
}

function productRow(template: HTMLTemplateElement, product: SampleProduct): DocumentFragment {
  const row = template.content.cloneNode(true) as DocumentFragment;
  const set = (selector: string, text: string) => {
    const element = row.querySelector(selector);
    if (element) element.textContent = text;
  };
  set("[data-nombre]", product.name);
  set("[data-codigo]", product.code);
  set("[data-stock]", String(product.stock));
  row.querySelector<HTMLElement>("[data-money]")?.setAttribute("data-usd-cents", String(product.priceUsdCents));
  return row;
}

/** Listado de muestra con carga, vacío, error y paginación sobre un catálogo de 45 productos. */
export function bindSampleList(root: HTMLElement, template: HTMLTemplateElement): ListController {
  let mode: Mode = "ready";
  const body = root.querySelector<HTMLElement>("[data-filas]");
  const list = createList<SampleProduct>({
    root,
    noun: { one: "producto", other: "productos" },
    load: (offset) => loadPage(mode, offset),
    render: (items) => {
      body?.replaceChildren(...items.map((product) => productRow(template, product)));
      if (body) renderMoney(body);
    },
  });
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-lista-modo]")) {
    button.addEventListener("click", () => {
      mode = (button.dataset.listaModo ?? "ready") as Mode;
      void list.goTo(0);
    });
  }
  void list.goTo(0);
  return list;
}
