// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { commands, type Device, type Volume } from "../../../api";
import { commandError, resetApi } from "../../../test/api";
import { SetupScreen } from "./SetupScreen";

const GB = 1024 ** 3;

const internal: Volume = {
  root: "/sdcard",
  label: "Internal storage",
  kind: "internal",
  total: 128 * GB,
  free: 32 * GB,
};
const card: Volume = {
  root: "/storage/1A2B-3C4D",
  label: "SD card",
  kind: "sdCard",
  total: 64 * GB,
  free: 60 * GB,
};

vi.mock("../../../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../../api")>()),
  ...(await import("../../../test/api")).apiMock,
}));

const api = vi.mocked(commands);

const phone = (over: Partial<Device> = {}): Device => ({
  serial: "R5CT1234",
  model: "Pixel 8",
  state: "ready",
  usable: true,
  hint: null,
  wireless: false,
  ...over,
});

beforeEach(() => resetApi());
afterEach(cleanup);

describe("SetupScreen", () => {
  it("says why when the host cannot list devices, e.g. adb will not start", async () => {
    api.listDevices.mockRejectedValue(commandError("device", "Could not start adb."));

    render(<SetupScreen onConnect={() => {}} loading={false} />);

    expect((await screen.findByRole("alert")).textContent).toBe("Could not start adb.");
  });

  it("offers to scan the only ready phone", async () => {
    api.listDevices.mockResolvedValue([phone()]);
    const onConnect = vi.fn();

    render(<SetupScreen onConnect={onConnect} loading={false} />);
    fireEvent.click(await screen.findByRole("button", { name: "Scan this phone" }));

    expect(screen.getByText("Pixel 8")).toBeTruthy();
    expect(onConnect).toHaveBeenCalledWith();
  });

  it("makes the choice explicit with several phones", async () => {
    api.listDevices.mockResolvedValue([phone(), phone({ serial: "ZZ99", model: "Moto" })]);
    const onConnect = vi.fn();

    render(<SetupScreen onConnect={onConnect} loading={false} />);
    fireEvent.click(await screen.findByRole("button", { name: /Moto/ }));

    expect(onConnect).toHaveBeenCalledWith("ZZ99");
  });

  it("walks through plugging in when no phone is attached", async () => {
    render(<SetupScreen onConnect={() => {}} loading={false} />);

    expect(await screen.findByText("Connect your phone")).toBeTruthy();
    expect(screen.getByText("Turn on USB debugging.")).toBeTruthy();
    expect(screen.getByText("Looking for a phone…")).toBeTruthy();
  });

  it("asks the person to allow USB debugging while unauthorized", async () => {
    api.listDevices.mockResolvedValue([phone({ state: "unauthorized", usable: false })]);

    render(<SetupScreen onConnect={() => {}} loading={false} />);

    expect(await screen.findByText("Waiting for permission")).toBeTruthy();
    const scan = screen.getByRole("button", { name: "Scan this phone" }) as HTMLButtonElement;
    expect(scan.disabled).toBe(true);
  });

  it("shows the checklist, and announces the status, while connecting", () => {
    render(<SetupScreen onConnect={() => {}} loading status="Starting scan…" />);

    expect(screen.getByText("Phone connected")).toBeTruthy();
    expect(screen.getByText("Starting the scanner on the phone")).toBeTruthy();
    expect(screen.getByText("Reading storage")).toBeTruthy();
    expect(screen.getByRole("status").textContent).toBe("Starting scan…");
  });

  it("says a phone found over Wi-Fi is on Wi-Fi, not USB", async () => {
    api.listDevices.mockResolvedValue([phone({ serial: "192.168.1.20:37099", wireless: true })]);

    render(<SetupScreen onConnect={() => {}} loading={false} />);

    expect(await screen.findByText(/Connected over Wi-Fi/)).toBeTruthy();
    expect(screen.queryByText(/Connected over USB/)).toBeNull();
    expect(screen.getByRole("button", { name: "Scan this phone" })).toBeTruthy();
  });

  it("does not send an offline Wi-Fi phone's owner looking for a cable", async () => {
    api.listDevices.mockResolvedValue([
      phone({
        serial: "192.168.1.20:37099",
        wireless: true,
        state: "offline",
        usable: false,
        hint: "Check that the phone is on the same Wi-Fi, then connect it again.",
      }),
    ]);

    render(<SetupScreen onConnect={() => {}} loading={false} />);

    expect(await screen.findByText(/same Wi-Fi/)).toBeTruthy();
    expect(screen.queryByText(/cable/)).toBeNull();
  });

  it("opens the Wi-Fi panel from a link, and looks for the phone again once connected", async () => {
    api.connectWireless.mockResolvedValue(null);
    const user = userEvent.setup();
    render(<SetupScreen onConnect={() => {}} loading={false} />);
    await screen.findByText("Connect your phone");
    expect(screen.queryByRole("region", { name: "Connect over Wi-Fi" })).toBeNull();

    const link = screen.getByRole("button", { name: "Connect over Wi-Fi" });
    expect(link.getAttribute("aria-expanded")).toBe("false");
    await user.click(link);
    expect(screen.getByRole("region", { name: "Connect over Wi-Fi" })).toBeTruthy();
    expect(link.getAttribute("aria-expanded")).toBe("true");

    api.listDevices.mockResolvedValue([phone({ serial: "192.168.1.20:37099", wireless: true })]);
    await user.click(screen.getByRole("button", { name: /Skip to connect/ }));
    await user.type(screen.getByLabelText("IP address & port"), "192.168.1.20:37099");
    await user.click(screen.getByRole("button", { name: "Connect" }));

    expect(await screen.findByRole("button", { name: "Scan this phone" })).toBeTruthy();
    await user.click(link);
    expect(screen.queryByRole("region", { name: "Connect over Wi-Fi" })).toBeNull();
  });

  it("offers no Wi-Fi setup while connecting", () => {
    render(<SetupScreen onConnect={() => {}} loading />);

    expect(screen.queryByRole("button", { name: "Connect over Wi-Fi" })).toBeNull();
  });
});

describe("SetupScreen storage choice", () => {
  beforeEach(() => api.listDevices.mockResolvedValue([phone()]));

  it("offers nothing new when the phone has one storage", async () => {
    api.listVolumes.mockResolvedValue([internal]);
    const onConnect = vi.fn();

    render(<SetupScreen onConnect={onConnect} loading={false} />);
    const scan = await screen.findByRole("button", { name: "Scan this phone" });
    await waitFor(() => expect(api.listVolumes).toHaveBeenCalledWith("R5CT1234"));
    fireEvent.click(scan);

    expect(screen.queryByRole("radio")).toBeNull();
    expect(onConnect).toHaveBeenCalledWith();
  });

  it("does not hold up scanning when the phone will not list its storage", async () => {
    api.listVolumes.mockRejectedValue(commandError("device", "no"));
    const onConnect = vi.fn();

    render(<SetupScreen onConnect={onConnect} loading={false} />);
    fireEvent.click(await screen.findByRole("button", { name: "Scan this phone" }));

    expect(screen.queryByRole("radio")).toBeNull();
    expect(onConnect).toHaveBeenCalledWith();
  });

  it("lets the person pick between several, internal first, with how full each is", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);

    render(<SetupScreen onConnect={() => {}} loading={false} />);
    const group = await screen.findByRole("group", { name: "Storage to scan" });

    const radios = within(group).getAllByRole("radio") as HTMLInputElement[];
    expect(radios.map((r) => r.checked)).toEqual([true, false]);
    expect(within(group).getByLabelText(/Internal storage/)).toBe(radios[0]);
    expect(within(group).getByText("32.0 GB free of 128.0 GB")).toBeTruthy();
    expect(within(group).getByLabelText(/SD card/)).toBe(radios[1]);
    expect(within(group).getByText("60.0 GB free of 64.0 GB")).toBeTruthy();
  });

  it("connects to the volume that is chosen", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);
    const onConnect = vi.fn();

    render(<SetupScreen onConnect={onConnect} loading={false} />);
    fireEvent.click(await screen.findByLabelText(/SD card/));
    fireEvent.click(screen.getByRole("button", { name: "Scan this phone" }));

    expect(onConnect).toHaveBeenCalledWith("R5CT1234", card);
  });

  it("connects to the internal storage when nothing was chosen", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);
    const onConnect = vi.fn();

    render(<SetupScreen onConnect={onConnect} loading={false} />);
    await screen.findByRole("group", { name: "Storage to scan" });
    fireEvent.click(screen.getByRole("button", { name: "Scan this phone" }));

    expect(onConnect).toHaveBeenCalledWith("R5CT1234", internal);
  });

  it("remembers the choice for this phone, and only this phone", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);
    const first = render(<SetupScreen onConnect={() => {}} loading={false} />);
    fireEvent.click(await screen.findByLabelText(/SD card/));
    first.unmount();

    render(<SetupScreen onConnect={() => {}} loading={false} />);
    expect(((await screen.findByLabelText(/SD card/)) as HTMLInputElement).checked).toBe(true);
    cleanup();

    api.listDevices.mockResolvedValue([phone({ serial: "OTHER" })]);
    render(<SetupScreen onConnect={() => {}} loading={false} />);
    expect(((await screen.findByLabelText(/Internal storage/)) as HTMLInputElement).checked).toBe(
      true,
    );
  });

  it("goes back to the internal storage when the remembered card is gone", async () => {
    window.localStorage.setItem(
      "socketsweep.volumes.v1",
      JSON.stringify({ R5CT1234: "/storage/GONE-0000" }),
    );
    api.listVolumes.mockResolvedValue([internal, card]);

    render(<SetupScreen onConnect={() => {}} loading={false} />);

    expect(((await screen.findByLabelText(/Internal storage/)) as HTMLInputElement).checked).toBe(
      true,
    );
  });

  it("can be used from the keyboard like any radio group", async () => {
    api.listVolumes.mockResolvedValue([internal, card]);
    render(<SetupScreen onConnect={() => {}} loading={false} />);

    const first = (await screen.findByLabelText(/Internal storage/)) as HTMLInputElement;
    first.focus();
    await userEvent.keyboard("{ArrowDown}");

    expect(((await screen.findByLabelText(/SD card/)) as HTMLInputElement).checked).toBe(true);
  });
});
