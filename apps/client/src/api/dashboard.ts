import { api } from "./api";
import type { Dashboard } from "./generated/Dashboard";

export type { DailySales } from "./generated/DailySales";
export type { Dashboard } from "./generated/Dashboard";
export type { DashboardDebtor } from "./generated/DashboardDebtor";

/** Panel de inicio: ventas, deudas, stock y lo que falta configurar. */
export function getDashboard(): Promise<Dashboard> {
  return api.get<Dashboard>("/dashboard");
}
