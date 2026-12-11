import { errorMessage } from "../api/api-error";
import { type ListPage, type Noun, nextOffset, pageCountLabel, previousOffset } from "./list-pages";
import { createListLoads } from "./list-requests";

/** Estado visible de un listado. */
export type ListState = "loading" | "empty" | "error" | "ready";

/** Configuración de un listado montado sobre la plantilla `ListView.astro`. */
export type ListOptions<T> = {
  root: HTMLElement;
  noun: Noun;
  load: (offset: number) => Promise<ListPage<T>>;
  render: (items: T[]) => void;
};

/**
 * Control de un listado: recargar (sin vaciar lo que se ve), ir a una página y saber si hay una carga en curso.
 * Con una carga en curso, un cambio en vivo aplicado a una fila puede quedar pisado por la respuesta: llama a
 * `reload` además de aplicarlo.
 */
export type ListController = {
  reload: () => Promise<void>;
  goTo: (offset: number) => Promise<void>;
  isLoading: () => boolean;
};

function part<T extends Element>(root: HTMLElement, selector: string): T | null {
  return root.querySelector<T>(selector);
}

/** Muestra solo el bloque del estado dado. */
export function setListState(root: HTMLElement, state: ListState, message = ""): void {
  root.dataset.state = state;
  root.setAttribute("aria-busy", String(state === "loading"));
  for (const block of root.querySelectorAll<HTMLElement>("[data-list-state]")) {
    block.classList.toggle("hidden", block.dataset.listState !== state);
  }
  const error = part<HTMLElement>(root, "[data-list-error]");
  if (error) error.textContent = message;
}

function renderPager<T>(root: HTMLElement, page: ListPage<T>, noun: Noun): void {
  const count = part<HTMLElement>(root, "[data-list-count]");
  if (count) count.textContent = pageCountLabel(page, noun);
  const previous = part<HTMLButtonElement>(root, "[data-list-previous]");
  const next = part<HTMLButtonElement>(root, "[data-list-next]");
  if (previous) previous.disabled = previousOffset(page) === null;
  if (next) next.disabled = nextOffset(page) === null;
  part<HTMLElement>(root, "[data-list-buttons]")?.classList.toggle("hidden", page.total <= page.items.length);
}

/**
 * Monta un listado con carga, vacío con mensaje útil, error con reintento y paginación. Solo se muestra la
 * respuesta de la última petición. `reload` no pisa la búsqueda ni el cambio de página en curso: recarga una vez
 * cuando terminan. Si una recarga silenciosa falla, lo que ya se ve se queda en pantalla.
 */
export function createList<T>(options: ListOptions<T>): ListController {
  const { root } = options;
  let current: ListPage<T> | null = null;
  const show = (page: ListPage<T>) => {
    current = page;
    options.render(page.items);
    renderPager(root, page, options.noun);
    setListState(root, page.total === 0 ? "empty" : "ready");
  };
  const loads = createListLoads<T>({
    load: options.load,
    shown: () => current?.offset ?? null,
    onStart: (quiet) => {
      if (!quiet) setListState(root, "loading");
    },
    onOutcome: (outcome, quiet) => {
      if ("page" in outcome) show(outcome.page);
      else if (!quiet || current === null) setListState(root, "error", errorMessage(outcome.error));
    },
  });
  const goTo = (offset: number) => loads.go(offset, false);
  const move = (pick: (page: ListPage<T>) => number | null) => {
    const offset = current ? pick(current) : null;
    if (offset !== null) void goTo(offset);
  };
  part(root, "[data-list-retry]")?.addEventListener("click", () => void goTo(loads.wanted()));
  part(root, "[data-list-previous]")?.addEventListener("click", () => move(previousOffset));
  part(root, "[data-list-next]")?.addEventListener("click", () => move(nextOffset));
  return { reload: loads.refresh, goTo, isLoading: loads.busy };
}
