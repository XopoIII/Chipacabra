import { afterEach, describe, expect, it } from "vitest";
import { focusableElements, trapDialogFocus } from "./focus";

function mount(html: string): HTMLElement {
  const root = document.createElement("div");
  root.innerHTML = html;
  document.body.append(root);
  return root;
}

afterEach(() => {
  document.body.innerHTML = "";
});

describe("trapDialogFocus", () => {
  it("focuses the first control and restores focus when released", () => {
    const opener = document.createElement("button");
    opener.textContent = "open";
    document.body.append(opener);
    opener.focus();
    const root = mount('<div id="dialog"><button id="a">A</button><button id="b">B</button></div>');
    const dialog = root.querySelector<HTMLElement>("#dialog");
    if (!dialog) throw new Error("missing dialog");

    const release = trapDialogFocus(dialog);
    expect(document.activeElement?.id).toBe("a");
    expect(dialog.getAttribute("tabindex")).toBe("-1");
    release();
    expect(document.activeElement).toBe(opener);
  });

  it("wraps Tab and Shift+Tab inside the dialog", () => {
    const root = mount('<div id="dialog"><button id="a">A</button><button id="b">B</button></div>');
    const dialog = root.querySelector<HTMLElement>("#dialog");
    if (!dialog) throw new Error("missing dialog");
    const release = trapDialogFocus(dialog);
    const first = root.querySelector<HTMLButtonElement>("#a");
    const last = root.querySelector<HTMLButtonElement>("#b");
    if (!first || !last) throw new Error("missing buttons");

    last.focus();
    const forward = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    dialog.dispatchEvent(forward);
    expect(forward.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(first);

    first.focus();
    const backward = new KeyboardEvent("keydown", {
      key: "Tab",
      shiftKey: true,
      bubbles: true,
      cancelable: true,
    });
    dialog.dispatchEvent(backward);
    expect(backward.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(last);
    release();
  });

  it("keeps focus on the dialog when it has no focusable children", () => {
    const root = mount('<div id="dialog"><p>empty</p></div>');
    const dialog = root.querySelector<HTMLElement>("#dialog");
    if (!dialog) throw new Error("missing dialog");
    const release = trapDialogFocus(dialog);
    expect(document.activeElement).toBe(dialog);
    const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    dialog.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(dialog);
    release();
  });

  it("ignores hidden and aria-hidden controls", () => {
    const root = mount(
      '<div id="dialog"><button hidden>A</button><button aria-hidden="true">B</button><button id="c">C</button></div>',
    );
    const dialog = root.querySelector<HTMLElement>("#dialog");
    if (!dialog) throw new Error("missing dialog");
    expect(focusableElements(dialog).map((element) => element.id)).toEqual(["c"]);
  });
});
