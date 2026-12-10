import { errorMessage } from "../api/api-error";
import { type ListPage, type Noun, nextOffset, pageCountLabel, previousOffset } from "./list-pages";

/** Estado visible de un listado. */
export type ListState = "loading" | "empty" | "error" | "ready";

/** Configuración de un listado montado sobre la plantilla `ListView.astro`. */
export type ListOptions<T> = {
  root: HTMLElement;
  noun: Noun;
  load: (offset: number) => Promise<ListPage<T>>;
  render: (items: T[]) => void;
};

/** Control de un listado: recargar (sin vaciar lo que se ve) o ir a una página. */
export type ListController = { reload: () => Promise<void>; goTo: (offset: number) => Promise<void> };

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

/** Monta un listado con carga, vacío con mensaje útil, error con reintento y paginación. */
export function createList<T>(options: ListOptions<T>): ListController {
  let current: ListPage<T> | null = null;
  const goTo = async (offset: number, quiet = false) => {
    if (!quiet) setListState(options.root, "loading");
    try {
      current = await options.load(offset);
      options.render(current.items);
      renderPager(options.root, current, options.noun);
      setListState(options.root, current.total === 0 ? "empty" : "ready");
    } catch (error) {
      setListState(options.root, "error", errorMessage(error));
    }
  };
  const move = (pick: (page: ListPage<T>) => number | null) => {
    const offset = current ? pick(current) : null;
    if (offset !== null) void goTo(offset);
  };
  part(options.root, "[data-list-retry]")?.addEventListener("click", () => void goTo(current?.offset ?? 0));
  part(options.root, "[data-list-previous]")?.addEventListener("click", () => move(previousOffset));
  part(options.root, "[data-list-next]")?.addEventListener("click", () => move(nextOffset));
  return { reload: () => goTo(current?.offset ?? 0, current !== null), goTo };
}
