// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, screen, waitFor } from "@testing-library/react";
import { commands, type Volume } from "../../api";
import { renderBrowsing, stubLayout } from "../../test/app";
import { connected, resetApi, started } from "../../test/api";

vi.mock("../../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../api")>()),
  ...(await import("../../test/api")).apiMock,
}));

const api = vi.mocked(commands);

const internal: Volume = {
  root: "/sdcard",
  label: "Internal storage",
  kind: "internal",
  total: 1000,
  free: 400,
};
const card: Volume = {
  root: "/storage/1A2B-3C4D",
  label: "SD card",
  kind: "sdCard",
  total: 500,
  free: 100,
};

beforeEach(() => {
  resetApi();
  stubLayout();
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("AppHeader storage", () => {
  it("names the storage being scanned when the phone has several", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);

    await renderBrowsing();

    await waitFor(() =>
      expect(screen.getByRole("banner").textContent).toContain(
        "Connected over USB · Internal storage",
      ),
    );
    const select = (await screen.findByRole("combobox", { name: "Storage" })) as HTMLSelectElement;
    expect(select.value).toBe(internal.root);
  });

  it("keeps showing the path when the phone has one storage", async () => {
    api.listVolumes.mockResolvedValue([internal]);

    await renderBrowsing();

    await waitFor(() => expect(api.listVolumes).toHaveBeenCalledWith("s"));
    expect(screen.getByRole("banner").textContent).toContain("Connected over USB · /sdcard");
    expect(screen.queryByRole("combobox", { name: "Storage" })).toBeNull();
  });

  it("switching storage connects again to the other root and remembers it", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);
    const user = await renderBrowsing();
    const select = await screen.findByRole("combobox", { name: "Storage" });
    api.connect.mockClear();
    api.connect.mockResolvedValue(connected({ root: card.root }));
    api.startScan.mockResolvedValue({ ...started(), path: card.root });

    await user.selectOptions(select, "SD card");

    await waitFor(() => expect(api.connect).toHaveBeenCalledWith("s", card.root));
    expect(window.localStorage.getItem("socketsweep.volumes.v1")).toContain(card.root);
    await waitFor(() => expect(api.startScan).toHaveBeenCalledTimes(2));
  });
});
