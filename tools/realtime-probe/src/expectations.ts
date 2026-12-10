import { type ProbeSocket, receivedEvent } from "./socket";

/** Lo que la sonda debió ver: falla con la lista de lo que faltó. */
export interface Expectation {
  label: string;
  met: (owner: ProbeSocket, phone: ProbeSocket) => boolean;
}

const SESSION_CLOSE_CODE = 4001;

export const EXPECTATIONS: Expectation[] = [
  { label: "el dueño recibe device.linked", met: (owner) => receivedEvent(owner, "device.linked") },
  { label: "el dueño recibe device.revoked", met: (owner) => receivedEvent(owner, "device.revoked") },
  { label: "el dueño recibe stock.moved", met: (owner) => receivedEvent(owner, "stock.moved") },
  { label: "la sonda recibe stock.moved", met: (_, phone) => receivedEvent(phone, "stock.moved") },
  { label: "la sonda recibe device.revoked", met: (_, phone) => receivedEvent(phone, "device.revoked") },
  { label: "la sonda se cierra con 4001", met: (_, phone) => phone.closeCodes.includes(SESSION_CLOSE_CODE) },
];

/** Lanza un error si falta algún evento esperado. */
export function assertExpectations(owner: ProbeSocket, phone: ProbeSocket): void {
  const missing = EXPECTATIONS.filter((expectation) => !expectation.met(owner, phone));
  if (missing.length > 0) {
    throw new Error(`Faltaron eventos: ${missing.map((expectation) => expectation.label).join("; ")}`);
  }
  console.log("Todos los eventos esperados llegaron");
}
