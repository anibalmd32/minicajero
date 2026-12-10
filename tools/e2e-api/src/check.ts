import type { ReceivedEvent } from "./socket";

/** Falla si los tipos no llegaron exactamente en ese orden o si `seq` no es correlativo. */
export function expectSequence(step: string, events: ReceivedEvent[], expected: string[]): void {
  const types = events.map((event) => event.type);
  if (JSON.stringify(types) !== JSON.stringify(expected)) {
    throw new Error(`${step}: se esperaba ${expected.join(", ")} y llegó ${types.join(", ")}`);
  }
  events.forEach((event, index) => {
    const previous = events[index - 1];
    if (previous && event.seq !== previous.seq + 1) throw new Error(`${step}: hueco en seq tras ${previous.seq}`);
  });
  console.log(`✓ ${step}: ${types.join(" → ")}`);
}

/** Falla si el valor no es el esperado. */
export function expectEqual(step: string, actual: unknown, expected: unknown): void {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${step}: se esperaba ${JSON.stringify(expected)} y se obtuvo ${JSON.stringify(actual)}`);
  }
  console.log(`✓ ${step}: ${JSON.stringify(actual)}`);
}
