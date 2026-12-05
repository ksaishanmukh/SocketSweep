// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { commands, type Device } from "../../../api";
import { commandError, resetApi } from "../../../test/api";
import { SetupScreen } from "./SetupScreen";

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
