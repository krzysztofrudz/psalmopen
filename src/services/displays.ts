import { invoke } from "./ipc";
import type { Screen } from "../types/generated/Screen";
import type { Routing } from "../types/generated/Routing";

export const screens = () => invoke<Screen[]>("screens");
export const route = (command: Exclude<Routing, { kind: "preview" }>) => invoke<null>("route", { command });
