import { HORIZON_SECONDS } from "@ai-fantasy/engine";
import { act, render, screen, fireEvent, waitFor } from "@testing-library/react";
import { it, expect, vi, afterEach } from "vitest";
import { archive, connections, inProcessVillage } from "../../test/village.ts";
import * as client from "./client.ts";
import { VillagePage } from "./VillagePage.tsx";

afterEach(() => {
  vi.restoreAllMocks();
  window.localStorage.clear();
});

const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
const change = (name: string, value: string) =>
  fireEvent.change(screen.getByLabelText(name), { target: { value } });
const date = () => screen.getByLabelText("Última data confirmada").textContent;

it("given an invalid population when submitted then the named field can be corrected before any worker starts", () => {
  const creator = vi.spyOn(client, "browserPort");
  render(<VillagePage />);
  change("Moradores", "301");
  click("Criar vila");
  expect(screen.getByRole("alert").textContent).toContain("100 a 300");
  expect(creator).not.toHaveBeenCalled();
});

it("given too few places when the worker refuses then the same form can open a valid campaign", async () => {
  const disk = archive();
  vi.spyOn(client, "browserPort").mockImplementation(() => inProcessVillage(disk));
  render(<VillagePage />);
  fireEvent.click(screen.getByText("Configurar moradias e famílias"));
  change("Vagas por casa", "3");
  click("Criar vila");
  expect((await screen.findByRole("alert")).textContent).toContain("vagas");
  change("Vagas por casa", "5");
  click("Criar vila");
  await waitFor(() => {
    expect(date()).toBe("01/01/0001");
  });
  expect(screen.getByLabelText("Revisão confirmada").textContent).toBe("1");
  expect(disk.blocks).toHaveLength(1);
});

it("given a frozen panel when a new date is confirmed then refreshing and reopening need no new writes", async () => {
  const disk = archive();
  vi.spyOn(client, "browserPort").mockImplementation(() => inProcessVillage(disk));
  const page = render(<VillagePage />);
  click("Criar vila");
  await waitFor(() => {
    expect(date()).toBe("01/01/0001");
  });
  click("Pausar painel");
  change("Data de destino", "03/01/0001");
  click("Avançar");
  await waitFor(() => {
    expect(date()).toBe("03/01/0001");
  });
  expect(screen.getByLabelText("Data do painel").textContent).toBe("01/01/0001");
  click("Atualizar painel");
  expect(screen.getByLabelText("Data do painel").textContent).toBe("03/01/0001");
  page.unmount();
  render(<VillagePage />);
  click("Reabrir última vila");
  await waitFor(() => {
    expect(date()).toBe("03/01/0001");
  });
  expect(disk.blocks).toHaveLength(2);
});

it("given a lost response when checking the archive then the last displayed date stays until verified", async () => {
  const disk = archive();
  vi.spyOn(client, "browserPort").mockImplementation(() => inProcessVillage(disk));
  render(<VillagePage />);
  click("Criar vila");
  await waitFor(() => {
    expect(date()).toBe("01/01/0001");
  });
  disk.loseReceipt();
  click("Avançar");
  expect((await screen.findByRole("alert")).textContent).toContain("servidor");
  expect(date()).toBe("01/01/0001");
  click("Verificar arquivo");
  await waitFor(() => {
    expect(date()).toBe("01/04/0001");
  });
  expect(disk.blocks).toHaveLength(2);
});

it("given a new campaign when opening then the calendar receives focus once", async () => {
  const disk = archive();
  const focus = vi.spyOn(HTMLElement.prototype, "focus");
  vi.spyOn(client, "browserPort").mockImplementation(() => inProcessVillage(disk));
  render(<VillagePage />);
  click("Criar vila");
  await waitFor(() => {
    expect(date()).toBe("01/01/0001");
  });
  const calendar = screen.getByRole("region", { name: "Calendário da vila" });
  await waitFor(() => {
    expect(document.activeElement).toBe(calendar);
  });
  click("Pausar painel");
  expect(focus).toHaveBeenCalledTimes(1);
});

it("given a completed target when showing the next action then the proposed date can advance", async () => {
  const disk = archive();
  vi.spyOn(client, "browserPort").mockImplementation(() => inProcessVillage(disk));
  render(<VillagePage />);
  click("Criar vila");
  await waitFor(() => {
    expect(date()).toBe("01/01/0001");
  });
  click("Avançar");
  await waitFor(() => {
    expect(date()).toBe("01/01/0002");
  });
  expect(screen.getByDisplayValue("01/01/0003")).toBe(screen.getByLabelText("Data de destino"));
});

it("given the end of fifty years when reopening then the calendar stops requesting another date", async () => {
  const worker = await connections();
  vi.spyOn(client, "browserPort").mockReturnValue(worker.port);
  render(<VillagePage />);
  change("Código da campanha", "133");
  click("Abrir por código");
  const view = {
    ...worker.client.state().view,
    revision: 204,
    at: HORIZON_SECONDS,
    target: HORIZON_SECONDS,
    date: "01/01/0051",
    targetDate: "01/01/0051",
  };
  act(() => {
    worker.deliver({ v: 1, ok: true, id: 1, view });
  });
  expect(screen.getByText("Fim dos 50 anos do calendário.")).toBeTruthy();
  expect(screen.queryByLabelText("Data de destino")).toBeNull();
  expect(screen.queryByText(/Informe uma data posterior/)).toBeNull();
});
