import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Diagnostics } from "./diagnostics.svelte";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

const info = { name: "PsalmOpen", version: "1.0", platform: "linux", architecture: "x86_64" };
const unsubscribe = vi.fn();
let receive: () => void;

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(listen).mockImplementation(async (name, handler) => {
    receive = () => handler({ event: name, id: 1, payload: null as never });
    return unsubscribe;
  });
  vi.mocked(invoke).mockResolvedValue(info);
});

afterEach(() => vi.restoreAllMocks());

test("a failed request can be retried without inferring an event", async () => {
  const ui = new Diagnostics();
  await ui.connect();
  vi.mocked(invoke).mockRejectedValueOnce(new Error("unavailable"));
  await ui.request();
  expect(ui.error).toContain("Try again");
  await ui.request();
  expect(invoke).toHaveBeenCalledWith("get_app_info");
  expect(ui.info).toEqual(info);
  expect(ui.error).toBe("");
  expect(ui.events).toBe(0);
});

test.each(["before", "after"])("event arrives %s the response", async (order) => {
  const ui = new Diagnostics();
  await ui.connect();
  expect(listen).toHaveBeenCalledWith("app-info-requested", expect.any(Function));
  const request = ui.request();
  if (order === "before") receive();
  await request;
  if (order === "after") receive();
  expect(ui.info).toEqual(info);
  expect(ui.events).toBe(1);
});

test("retry connects once and releases the subscription on remount", async () => {
  const first = new Diagnostics();
  vi.mocked(listen).mockRejectedValueOnce(new Error("unavailable"));
  await first.connect();
  expect(first.error).toContain("connecting");
  await first.request();
  expect(invoke).not.toHaveBeenCalled();
  await Promise.all([first.connect(), first.connect()]);
  expect(listen).toHaveBeenCalledTimes(2);
  expect(first.ready).toBe(true);
  const old = receive;
  first.dispose();
  expect(unsubscribe).toHaveBeenCalledOnce();
  const next = new Diagnostics();
  await next.connect();
  old();
  receive();
  expect(first.events).toBe(0);
  expect(next.events).toBe(1);
});

test("unmount during registration releases the late listener", async () => {
  const ui = new Diagnostics();
  const connecting = ui.connect();
  ui.dispose();
  await connecting;
  expect(unsubscribe).toHaveBeenCalledOnce();
  expect(ui.ready).toBe(false);
});

test("unmount handles a rejected asynchronous unlisten", async () => {
  const warning = vi.spyOn(console, "warn").mockImplementation(() => {});
  const failure = new Error("unlisten failed");
  unsubscribe.mockRejectedValueOnce(failure);
  const ui = new Diagnostics();
  await ui.connect();

  ui.dispose();
  receive();

  await vi.waitFor(() => expect(warning).toHaveBeenCalledWith(
    "Could not stop listening for desktop events.", failure,
  ));
  expect(unsubscribe).toHaveBeenCalledOnce();
  expect(ui.events).toBe(0);
});

test("unmount during registration handles a rejected late unlisten", async () => {
  const warning = vi.spyOn(console, "warn").mockImplementation(() => {});
  const failure = new Error("unlisten failed");
  unsubscribe.mockRejectedValueOnce(failure);
  const ui = new Diagnostics();
  const connecting = ui.connect();

  ui.dispose();
  await connecting;

  expect(warning).toHaveBeenCalledWith("Could not stop listening for desktop events.", failure);
  expect(unsubscribe).toHaveBeenCalledOnce();
  expect(ui.ready).toBe(false);
});
