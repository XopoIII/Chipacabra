import { afterEach, describe, expect, it } from "vitest";
import { focusableElements, trapDialogFocus } from "./focus";

function mount(html: string): HTMLElement {
  const root = document.createElement("div");
  root.innerHTML = html;
  document.body.append(root);
  return root;
}

function mountDialog(html: string): HTMLElement {
  const dialog = mount(html).querySelector<HTMLElement>("#dialog");
  if (!dialog) throw new Error("missing dialog");
  return dialog;
}

function key(keyName: string, init: KeyboardEventInit = {}): KeyboardEvent {
  return new KeyboardEvent("keydown", { key: keyName, bubbles: true, cancelable: true, ...init });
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
    const dialog = mountDialog(
      '<div id="dialog"><button id="a">A</button><button id="b">B</button></div>',
    );
    const release = trapDialogFocus(dialog);
    expect(document.activeElement?.id).toBe("a");
    expect(dialog.getAttribute("tabindex")).toBe("-1");
    release();
    expect(document.activeElement).toBe(opener);
  });

  it("wraps Tab and Shift+Tab inside the dialog", () => {
    const dialog = mountDialog(
      '<div id="dialog"><button id="a">A</button><button id="b">B</button></div>',
    );
    const release = trapDialogFocus(dialog);
    const first = dialog.querySelector<HTMLButtonElement>("#a");
    const last = dialog.querySelector<HTMLButtonElement>("#b");
    if (!first || !last) throw new Error("missing buttons");

    last.focus();
    const forward = key("Tab");
    dialog.dispatchEvent(forward);
    expect(forward.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(first);

    first.focus();
    const backward = key("Tab", { shiftKey: true });
    dialog.dispatchEvent(backward);
    expect(backward.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(last);
    release();
  });

  it("keeps focus on the dialog when it has no focusable children", () => {
    const dialog = mountDialog('<div id="dialog"><p>empty</p></div>');
    const release = trapDialogFocus(dialog);
    expect(document.activeElement).toBe(dialog);
    const tab = key("Tab");
    dialog.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(dialog);
    release();
  });

  it("leaves non-Tab presses and middle-element navigation to the browser", () => {
    const dialog = mountDialog(
      '<div id="dialog" tabindex="0"><button id="a">A</button><button id="b">B</button><button id="c">C</button></div>',
    );
    const release = trapDialogFocus(dialog);
    expect(dialog.getAttribute("tabindex")).toBe("0");
    const enter = key("Enter");
    dialog.dispatchEvent(enter);
    expect(enter.defaultPrevented).toBe(false);
    const middle = dialog.querySelector<HTMLButtonElement>("#b");
    if (!middle) throw new Error("missing middle button");
    middle.focus();
    const forward = key("Tab");
    dialog.dispatchEvent(forward);
    expect(forward.defaultPrevented).toBe(false);
    const backward = key("Tab", { shiftKey: true });
    dialog.dispatchEvent(backward);
    expect(backward.defaultPrevented).toBe(false);
    release();
  });

  it("wraps Shift+Tab from the dialog container to the last control", () => {
    const dialog = mountDialog(
      '<div id="dialog"><button id="a">A</button><button id="b">B</button></div>',
    );
    const release = trapDialogFocus(dialog);
    dialog.focus();
    const event = key("Tab", { shiftKey: true });
    dialog.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(document.activeElement?.id).toBe("b");
    release();
  });

  it("ignores a disconnected previous element on release", () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    const dialog = mountDialog('<div id="dialog"><button id="a">A</button></div>');
    const release = trapDialogFocus(dialog);
    opener.remove();
    release();
    expect(dialog.isConnected).toBe(true);
  });

  it("ignores hidden and aria-hidden controls", () => {
    const dialog = mountDialog(
      '<div id="dialog"><button hidden>A</button><button aria-hidden="true">B</button><button id="c">C</button></div>',
    );
    expect(focusableElements(dialog).map((element) => element.id)).toEqual(["c"]);
  });
});
