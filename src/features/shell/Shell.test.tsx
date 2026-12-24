import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import App from "../../App";
import { SECTIONS, type SectionId } from "../../sections";
import { resetMedia } from "../../test/matchMedia";
import { SectionView } from "./SectionView";

beforeEach(() => {
  resetMedia();
  window.localStorage.clear();
});
afterEach(cleanup);

const nav = () => screen.getByRole("navigation", { name: "Main" });
const visibleHeading = () => screen.getByRole("heading", { level: 1 });

describe("navigation", () => {
  it("lists the three sections in the fixed order", () => {
    render(<App />);
    const names = within(nav())
      .getAllByRole("button")
      .map((b) => b.textContent);
    expect(names).toEqual(["Download", "History", "Settings"]);
  });

  it("starts on Download with that entry marked as the current page", () => {
    render(<App />);
    expect(visibleHeading().textContent).toBe("Download");
    const current = within(nav())
      .getAllByRole("button")
      .filter((b) => b.getAttribute("aria-current") === "page");
    expect(current.map((b) => b.textContent)).toEqual(["Download"]);
  });

  it("switches content and moves the marker when another section is selected", () => {
    render(<App />);
    for (const section of ["History", "Settings", "Download"]) {
      fireEvent.click(within(nav()).getByRole("button", { name: section }));
      expect(visibleHeading().textContent).toBe(section);
      const current = within(nav())
        .getAllByRole("button")
        .filter((b) => b.getAttribute("aria-current") === "page");
      expect(current.map((b) => b.textContent)).toEqual([section]);
    }
  });

  it("never shows an empty section: each has more than its heading", () => {
    const { container } = render(<App />);
    for (const section of SECTIONS) {
      fireEvent.click(within(nav()).getByRole("button", { name: section.label }));
      const shown = container.querySelector("section:not([hidden])");
      expect(shown).not.toBeNull();
      const text = shown?.textContent ?? "";
      expect(text.length).toBeGreaterThan(section.label.length + 20);
    }
  });

  it("uses an empty state for History and unavailable states for Download and the folder setting", () => {
    const { container } = render(<App />);
    expect(container.querySelector('[data-state="unavailable"]')).not.toBeNull();
    fireEvent.click(within(nav()).getByRole("button", { name: "History" }));
    expect(container.querySelector('section:not([hidden]) [data-state="empty"]')).not.toBeNull();
    fireEvent.click(within(nav()).getByRole("button", { name: "Settings" }));
    expect(container.querySelector('section:not([hidden]) [data-state="unavailable"]')).not.toBeNull();
  });
});

describe("keyboard use", () => {
  it("makes every entry a native button in DOM order, so Tab reaches and Enter activates it", () => {
    render(<App />);
    const buttons = within(nav()).getAllByRole("button");
    expect(buttons).toHaveLength(SECTIONS.length);
    for (const b of buttons) {
      expect(b.tagName).toBe("BUTTON");
      expect(b.getAttribute("tabindex")).not.toBe("-1");
      expect(b.hasAttribute("disabled")).toBe(false);
    }
    expect(buttons.map((b) => b.textContent)).toEqual(SECTIONS.map((s) => s.label));
  });

  it("keeps the label in the DOM as the accessible name of each entry", () => {
    render(<App />);
    for (const section of SECTIONS) {
      expect(within(nav()).getByRole("button", { name: section.label })).toBeTruthy();
    }
  });
});

describe("switching sections loses nothing (FR-019)", () => {
  function Field({ id }: { id: string }) {
    return <input aria-label={`field-${id}`} />;
  }
  const views = {
    download: () => <Field id="download" />,
    history: () => <Field id="history" />,
    settings: () => <Field id="settings" />,
  };

  it("keeps a typed value after switching away and back", () => {
    const { rerender } = render(<SectionView active="download" views={views} />);
    const input = screen.getByLabelText("field-download") as HTMLInputElement;
    fireEvent.change(input, { target: { value: "https://example.com/video" } });
    for (const other of ["history", "settings", "download"] as SectionId[]) {
      rerender(<SectionView active={other} views={views} />);
    }
    const again = screen.getByLabelText("field-download") as HTMLInputElement;
    expect(again.value).toBe("https://example.com/video");
  });
});

describe("startup preferences (FR-020)", () => {
  it("shows no notice on a normal first run", () => {
    render(<App />);
    expect(screen.queryByText("Your preferences were reset.")).toBeNull();
  });

  it("shows one dismissible notice when a saved value is invalid, and the app stays usable", () => {
    window.localStorage.setItem("remora.theme", "purple");
    render(<App />);
    expect(screen.getAllByText("Your preferences were reset.")).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "Dismiss message" }));
    expect(screen.queryByText("Your preferences were reset.")).toBeNull();
    fireEvent.click(within(nav()).getByRole("button", { name: "History" }));
    expect(visibleHeading().textContent).toBe("History");
  });
});
