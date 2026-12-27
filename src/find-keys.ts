import { COMMAND, letterOf } from "./browser-keys";
import { el } from "./dom";

/** The names match `FindKeys` in src-tauri/src/shortcut.rs. */
export interface FindKeys {
  /** Like "Control+Alt+KeyN", or null when they are turned off. */
  keys: string | null;
  /** Why they don't work, if they don't. */
  problem: string | null;
}

const isMac = COMMAND === "Cmd";

/** Like "Ctrl + Alt + N". */
export function shown(keys: string): string {
  const names: Record<string, string> = isMac
    ? { CommandOrControl: "Cmd", Command: "Cmd", Control: "Ctrl", Alt: "Option" }
    : { CommandOrControl: "Ctrl", Control: "Ctrl" };
  return keys
    .split("+")
    .map((key) => names[key] ?? key.replace(/^(Key|Digit)/, ""))
    .join(" + ");
}

/** What was pressed. Undefined when it can't be used, or while only Ctrl and so on are down. */
export function keysOf(e: KeyboardEvent): string | undefined {
  const altGr = e.getModifierState("AltGraph");
  const held = [
    (e.ctrlKey || altGr) && "Control",
    (e.altKey || altGr) && "Alt",
    e.shiftKey && "Shift",
    // The Windows key belongs to Windows.
    isMac && e.metaKey && "Command",
  ].filter((key) => typeof key === "string");
  // Windows goes by the letter on the key, and macOS by where the key is.
  const letter = isMac ? "" : letterOf(e).toUpperCase();
  const key = letter ? `Key${letter}` : e.code;
  const isFunction = /^F([1-9]|1[0-2])$/.test(key);
  if (!isFunction && !/^(Key[A-Z]|Digit\d|Space)$/.test(key)) return undefined;
  // Fewer than two would take keys that people need everywhere, such as Ctrl+C or a capital.
  if (held.length < (isFunction ? 1 : 2)) return undefined;
  return [...held, key].join("+");
}

/** The part of the Settings page about the keys that work in any app. */
export class FindKeysSetting {
  readonly root = el("div", {});

  constructor(private readonly set: (keys: string | null) => Promise<void>) {}

  show(now: FindKeys, said = ""): void {
    const button = (name: string, click: () => void, quiet = false) =>
      el("button", { type: "button", class: quiet ? "quiet" : "", click }, name);
    const change = button(now.keys ? "Change the keys" : "Choose keys", () => this.ask(now));
    const off = button("Turn off", () => void this.save(now, null), true);
    this.root.replaceChildren(
      now.keys
        ? el("p", {}, "Press ", el("kbd", {}, shown(now.keys)), " in any app to write something down, or to find it on your notes.")
        : el("p", {}, "No keys are set. You can open Find or add from the Stickybase icon's menu, or with ", el("kbd", {}, shown("CommandOrControl+KeyF")), " on a note."),
      el("p", { class: "said", role: "status" }, now.problem ? `These keys don't work now. ${now.problem}` : said),
      el("p", { class: "actions" }, change, ...(now.keys ? [off] : [])),
    );
  }

  private ask(now: FindKeys): void {
    const problem = el("p", { class: "said", role: "status" });
    const cancel = () => {
      this.show(now);
      this.root.querySelector("button")!.focus();
    };
    const box = el(
      "button",
      {
        type: "button",
        class: "press",
        keydown: (e: KeyboardEvent) => {
          if (e.key === "Tab" && !e.ctrlKey && !e.altKey) return;
          e.preventDefault();
          e.stopPropagation();
          if (e.key === "Escape") return cancel();
          if (["Control", "Alt", "AltGraph", "Shift", "Meta"].includes(e.key)) return;
          const keys = keysOf(e);
          if (keys) void this.save(now, keys, problem);
          else
            problem.textContent = isMac
              ? "Hold two of Cmd, Option, Ctrl and Shift, and press a letter, a number or Space."
              : "Hold two of Ctrl, Alt and Shift, and press a letter, a number or Space.";
        },
      },
      "Press the new keys now",
    );
    this.root.replaceChildren(
      el(
        "div",
        { class: "question", role: "group", "aria-label": "New keys" },
        box,
        problem,
        el("p", { class: "actions" }, el("button", { type: "button", class: "quiet", click: cancel }, "Cancel")),
      ),
    );
    box.focus();
  }

  private async save(now: FindKeys, keys: string | null, problem?: HTMLElement): Promise<void> {
    try {
      await this.set(keys);
      this.show({ keys, problem: null }, keys ? "Saved." : "");
      this.root.querySelector("button")!.focus();
    } catch (error) {
      if (problem) problem.textContent = `${keys ? shown(keys) : ""}: ${String(error)}`;
      else this.show(now, String(error));
    }
  }
}
