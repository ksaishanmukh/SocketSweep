// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "../../../api";
import { commandError, deferred, resetApi } from "../../../test/api";
import { WifiPanel } from "./WifiPanel";

vi.mock("../../../api", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../../api")>()),
  ...(await import("../../../test/api")).apiMock,
}));

const api = vi.mocked(commands);

const PAIRING = "192.168.1.20:41234";
const CONNECT = "192.168.1.20:37099";
const CODE = "482915";

beforeEach(() => resetApi());
afterEach(cleanup);

function setup() {
  const onConnected = vi.fn();
  const user = userEvent.setup();
  render(<WifiPanel id="wifi" onConnected={onConnected} />);
  return { user, onConnected };
}

async function fillPairing(user: ReturnType<typeof userEvent.setup>, code = CODE) {
  await user.type(screen.getByLabelText("IP address & port"), PAIRING);
  await user.type(screen.getByLabelText("Wi-Fi pairing code"), code);
}

describe("WifiPanel, pairing", () => {
  it("tells the person what to open on the phone, and keeps Pair off until both fields fit", async () => {
    const { user } = setup();
    const pair = screen.getByRole("button", { name: "Pair" }) as HTMLButtonElement;

    expect(screen.getByText(/Pair device with pairing code/)).toBeTruthy();
    expect(pair.disabled).toBe(true);

    await user.type(screen.getByLabelText("IP address & port"), PAIRING);
    await user.type(screen.getByLabelText("Wi-Fi pairing code"), "4829");
    expect(pair.disabled).toBe(true);

    await user.type(screen.getByLabelText("Wi-Fi pairing code"), "15");
    expect(pair.disabled).toBe(false);
  });

  it("asks for a numeric code and never offers to remember it", () => {
    setup();
    const code = screen.getByLabelText("Wi-Fi pairing code") as HTMLInputElement;

    expect(code.inputMode).toBe("numeric");
    expect(code.autocomplete).toBe("off");
    expect(code.getAttribute("autocorrect")).toBe("off");
    expect(code.getAttribute("spellcheck")).toBe("false");
  });

  it("pairs with the typed address and code, then moves on to connecting", async () => {
    api.pairDevice.mockResolvedValue(null);
    const { user } = setup();

    await fillPairing(user);
    await user.click(screen.getByRole("button", { name: "Pair" }));

    expect(api.pairDevice).toHaveBeenCalledWith({ address: PAIRING, code: CODE });
    expect(await screen.findByText(`Paired with ${PAIRING}.`)).toBeTruthy();
    expect(screen.getByText(/Step 2/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Connect" })).toBeTruthy();
  });

  it("shows why pairing failed, in a live region, and keeps the person on step 1", async () => {
    api.pairDevice.mockRejectedValue(
      commandError("device", "The pairing code was not accepted, or the connection dropped."),
    );
    const { user } = setup();

    await fillPairing(user);
    await user.click(screen.getByRole("button", { name: "Pair" }));

    const message = await screen.findByText(/pairing code was not accepted/);
    expect(message.closest("[aria-live]")?.getAttribute("aria-live")).toBe("polite");
    expect(screen.queryByText(/Step 2/)).toBeNull();
    expect((screen.getByRole("button", { name: "Pair" }) as HTMLButtonElement).disabled).toBe(
      false,
    );
  });

  it("says it is pairing while the phone answers, and does not pair twice", async () => {
    const answer = deferred<null>();
    api.pairDevice.mockReturnValue(answer.promise);
    const { user } = setup();

    await fillPairing(user);
    await user.click(screen.getByRole("button", { name: "Pair" }));

    expect(screen.getByText("Pairing with the phone…")).toBeTruthy();
    expect((screen.getByRole("button", { name: "Pairing…" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
    answer.resolve(null);
    await screen.findByText(/Step 2/);
    expect(api.pairDevice).toHaveBeenCalledTimes(1);
  });

  it("never shows the code anywhere once it was sent, and does not keep it", async () => {
    api.pairDevice.mockRejectedValue(commandError("device", "Pairing failed: nope."));
    const { user } = setup();

    await fillPairing(user);
    await user.click(screen.getByRole("button", { name: "Pair" }));
    await screen.findByText("Pairing failed: nope.");

    expect(document.body.textContent).not.toContain(CODE);
    expect(localStorage.length).toBe(0);
    expect(sessionStorage.length).toBe(0);

    api.pairDevice.mockResolvedValue(null);
    await user.click(screen.getByRole("button", { name: "Pair" }));
    await screen.findByText(/Step 2/);
    expect(document.body.textContent).not.toContain(CODE);
    expect(document.querySelector("input[type=text]")).not.toBeNull();
    for (const input of document.querySelectorAll("input")) expect(input.value).not.toContain(CODE);
  });

  it("empties the code field once the phone accepted it", async () => {
    api.pairDevice.mockResolvedValue(null);
    const { user } = setup();
    await fillPairing(user);
    await user.click(screen.getByRole("button", { name: "Pair" }));
    await screen.findByText(/Step 2/);

    // Going back must not bring the code back.
    await user.click(screen.getByRole("button", { name: "Pair another phone" }));
    expect((screen.getByLabelText("Wi-Fi pairing code") as HTMLInputElement).value).toBe("");
  });
});

describe("WifiPanel, connecting", () => {
  async function toConnect() {
    const view = setup();
    await view.user.click(screen.getByRole("button", { name: /Skip to connect/ }));
    return view;
  }

  it("can skip pairing for a phone this computer already knows", async () => {
    await toConnect();

    expect(screen.getByText(/Step 2/)).toBeTruthy();
    expect(screen.queryByText(/^Paired with/)).toBeNull();
    expect(api.pairDevice).not.toHaveBeenCalled();
  });

  it("connects to the typed address and lets the list look again", async () => {
    api.connectWireless.mockResolvedValue(null);
    const { user, onConnected } = await toConnect();

    await user.type(screen.getByLabelText("IP address & port"), CONNECT);
    await user.click(screen.getByRole("button", { name: "Connect" }));

    expect(api.connectWireless).toHaveBeenCalledWith({ address: CONNECT });
    expect(
      await screen.findByText(`Connected to ${CONNECT}. It is in the list above.`),
    ).toBeTruthy();
    expect(onConnected).toHaveBeenCalledTimes(1);
  });

  it("shows why connecting failed and does not report a connection", async () => {
    api.connectWireless.mockRejectedValue(
      commandError("device", "Could not connect to 192.168.1.20:37099."),
    );
    const { user, onConnected } = await toConnect();

    await user.type(screen.getByLabelText("IP address & port"), CONNECT);
    await user.click(screen.getByRole("button", { name: "Connect" }));

    expect(await screen.findByText("Could not connect to 192.168.1.20:37099.")).toBeTruthy();
    expect(onConnected).not.toHaveBeenCalled();
  });

  it("lists the phones found on the network and connects to the one picked", async () => {
    api.wirelessServices.mockResolvedValue([
      { name: "adb-R5CX1234-AbCdEf", address: CONNECT },
      { name: "adb-ZZ99-GhIjKl", address: "192.168.1.31:40001" },
    ]);
    api.connectWireless.mockResolvedValue(null);
    const { user, onConnected } = await toConnect();

    expect(await screen.findByText("adb-R5CX1234-AbCdEf")).toBeTruthy();
    expect(screen.getByText("Found on this Wi-Fi")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: "Connect to 192.168.1.31:40001" }));

    expect(api.connectWireless).toHaveBeenCalledWith({ address: "192.168.1.31:40001" });
    await screen.findByText(/^Connected to 192.168.1.31:40001/);
    expect(onConnected).toHaveBeenCalled();
  });

  it("offers only the typing box when nothing is found, or discovery fails", async () => {
    api.wirelessServices.mockRejectedValue(commandError("device", "no mdns"));
    await toConnect();

    await screen.findByLabelText("IP address & port");
    expect(screen.queryByText("Found on this Wi-Fi")).toBeNull();
  });

  it("mentions the pairing it just did, and goes back to pair another phone", async () => {
    api.pairDevice.mockResolvedValue(null);
    const { user } = setup();
    await fillPairing(user);
    await user.click(screen.getByRole("button", { name: "Pair" }));
    await screen.findByText(`Paired with ${PAIRING}.`);

    await user.click(screen.getByRole("button", { name: "Pair another phone" }));

    expect(screen.getByRole("button", { name: "Pair" })).toBeTruthy();
    expect(screen.queryByText(/^Paired with/)).toBeNull();
  });
});

describe("WifiPanel, opening", () => {
  it("survives a scrollIntoView that returns a promise, as Chromium's smooth one does", () => {
    const original = Element.prototype.scrollIntoView;
    const scroll = vi.fn(() => Promise.resolve());
    Element.prototype.scrollIntoView = scroll as unknown as typeof original;
    try {
      const { unmount } = render(<WifiPanel id="wifi" onConnected={vi.fn()} />);
      expect(scroll).toHaveBeenCalled();
      expect(screen.getByRole("region", { name: "Connect over Wi-Fi" })).toBeTruthy();
      expect(() => unmount()).not.toThrow();
    } finally {
      Element.prototype.scrollIntoView = original;
    }
  });
});
