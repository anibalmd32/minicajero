import { expect, test } from "bun:test";
import { MAX_WAITING_SCANS, type ScanOutcome, ScanQueue } from "./scan-queue";

type Step = { code: string; resolve: (outcome: ScanOutcome) => void };

function setup() {
  const pending: Step[] = [];
  const reports: [string, string][] = [];
  let counter = 0;
  const handle = (code: string) => new Promise<ScanOutcome>((resolve) => pending.push({ code, resolve }));
  const queue = new ScanQueue(
    handle,
    (id, outcome) => reports.push([id, outcome.message]),
    () => String(++counter),
  );
  return { queue, pending, reports };
}

const done = (message: string): ScanOutcome => ({ status: "added", message });
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test("aplica los códigos de uno en uno y en orden", async () => {
  const { queue, pending, reports } = setup();
  queue.push("A");
  queue.push("B");
  expect(pending.map((step) => step.code)).toEqual(["A"]);
  pending[0]?.resolve(done("a"));
  await tick();
  expect(pending.map((step) => step.code)).toEqual(["A", "B"]);
  pending[1]?.resolve(done("b"));
  await tick();
  expect(reports).toEqual([
    ["1", "a"],
    ["2", "b"],
  ]);
});

test("no encola un código que ya se está aplicando o espera turno", () => {
  const { queue } = setup();
  expect(queue.push("A")).toBe("1");
  expect(queue.push("A")).toBeNull();
  expect(queue.push("B")).toBe("2");
  expect(queue.push("B")).toBeNull();
});

test("descarta lo que pasa del tope de espera", () => {
  const { queue } = setup();
  queue.push("0");
  for (let index = 1; index <= MAX_WAITING_SCANS; index++) expect(queue.push(`C${index}`)).not.toBeNull();
  expect(queue.push("sobra")).toBeNull();
});

test("clear descarta lo que espera, no lo que se está aplicando", async () => {
  const { queue, pending, reports } = setup();
  queue.push("A");
  queue.push("B");
  queue.clear();
  pending[0]?.resolve(done("a"));
  await tick();
  expect(reports).toEqual([["1", "a"]]);
  expect(pending).toHaveLength(1);
});

test("un fallo del manejador se informa como error y la cola sigue", async () => {
  const reports: string[] = [];
  let counter = 0;
  const handle = (code: string) => (code === "malo" ? Promise.reject(new Error("x")) : Promise.resolve(done("ok")));
  const queue = new ScanQueue(
    handle,
    (_id, outcome) => reports.push(outcome.status),
    () => String(++counter),
  );
  queue.push("malo");
  queue.push("bueno");
  await tick();
  await tick();
  expect(reports).toEqual(["error", "added"]);
});
