import { el } from "./dom";

/** The names match `Health` in src-tauri/src/phone/mod.rs. */
export type PhoneState = "waiting" | "nofolder" | "missing" | "refused" | "fine";

/** The names match `View` in src-tauri/src/phone/mod.rs. */
export interface Phone {
  on: boolean;
  folder: string | null;
  /** There can be a copy in the folder. */
  copied: boolean;
  health: PhoneState;
  /** When the copy was made, in seconds since 1970. */
  copiedAt: number | null;
  /** How many items did not fit in the copy. */
  leftOut: number;
  notes: { id: number; name: string; picked: boolean }[];
}

export interface PhoneActions {
  setPhone(on: boolean): Promise<void>;
  setNoteOnPhone(note: number, on: boolean): Promise<void>;
  /** Asks for a folder. Fails with a reason. */
  choosePhoneFolder(): Promise<void>;
  removePhoneCopy(): Promise<void>;
}

/** The part of the Settings page about seeing notes on a phone. */
export class PhoneSetting {
  readonly root: HTMLElement;
  private readonly on = el("input", {
    type: "checkbox",
    change: () => void this.run(() => this.actions.setPhone(this.on.checked)),
  });
  private readonly folder = el("p", { class: "path" });
  private readonly choose = el("button", {
    type: "button",
    click: () => void this.run(() => this.actions.choosePhoneFolder()),
  });
  private readonly state = el("p", { class: "said", role: "status" });
  private readonly problem = el("p", { class: "said", role: "status" });
  private readonly notes = el("ul", { class: "picks" });
  private readonly details = el(
    "div",
    {},
    this.folder,
    el("p", { class: "actions" }, this.choose),
    this.state,
    el("h3", {}, "Notes on your phone"),
    this.notes,
  );
  private readonly leftover = el(
    "div",
    {},
    el("p", {}, "The last copy is still in the folder, so your phone can still show it."),
    el(
      "p",
      { class: "actions" },
      el("button", { type: "button", click: () => void this.run(() => this.actions.removePhoneCopy()) }, "Remove the copy"),
    ),
  );
  private listed = "";

  /** `changed` loads the settings again and shows them here. */
  constructor(private readonly actions: PhoneActions, private readonly changed: () => Promise<void>) {
    this.root = el(
      "div",
      {},
      el(
        "p",
        {},
        "Puts a copy of the notes you pick in a folder, and picks up what you tick, add or delete on your phone there. If the folder is in Google Drive, Google gets that copy, and can keep older versions of it for a while.",
      ),
      el("label", { class: "switch" }, this.on, "Show notes on my phone"),
      this.problem,
      this.details,
      this.leftover,
    );
  }

  show(now: Phone): void {
    this.on.checked = now.on;
    this.details.hidden = !now.on;
    this.leftover.hidden = now.on || !now.copied;
    this.folder.textContent = now.folder ? `Folder: ${now.folder}` : "";
    this.folder.hidden = !now.folder;
    this.choose.textContent = now.folder ? "Change the folder" : "Choose a folder";
    const state = stateOf(now);
    // Saying the same again would make a screen reader read it again.
    if (this.state.textContent !== state) this.state.textContent = state;
    this.showNotes(now.notes);
  }

  /** Only when something is different, so that the keyboard stays where it is. */
  private showNotes(notes: Phone["notes"]): void {
    const now = JSON.stringify(notes);
    if (now === this.listed) return;
    this.listed = now;
    const at = [...this.notes.querySelectorAll("input")].findIndex((box) => box === document.activeElement);
    this.notes.replaceChildren(...notes.map((note) => this.pick(note)));
    if (!notes.length) this.notes.append(el("li", {}, "There are no notes now."));
    this.notes.querySelectorAll("input")[at]?.focus();
  }

  private pick({ id, name, picked }: Phone["notes"][number]): HTMLElement {
    const box = el("input", {
      type: "checkbox",
      change: () => void this.run(() => this.actions.setNoteOnPhone(id, box.checked)),
    });
    box.checked = picked;
    return el("li", {}, el("label", { class: "switch" }, box, el("span", {}, name || "Blank note")));
  }

  private async run(action: () => Promise<void>): Promise<void> {
    this.problem.textContent = "";
    try {
      await action();
    } catch (error) {
      this.problem.textContent = String(error);
    }
    await this.changed();
  }
}

function stateOf({ health, folder, notes, copiedAt, leftOut }: Phone): string {
  if (!folder) return "Choose a folder first. Nothing is copied until then.";
  if (health === "missing") return "This folder is not there now. Stickybase keeps looking for it.";
  if (health === "refused") return "Stickybase can't write in this folder. It keeps trying.";
  if (!notes.some((note) => note.picked)) return "Pick the notes that you want on your phone.";
  if (health !== "fine" || copiedAt === null) return "One moment…";
  const left = leftOut === 1 ? " One item did not fit." : leftOut ? ` ${leftOut} items did not fit.` : "";
  return `Last copied ${when(new Date(copiedAt * 1000))}.${left}`;
}

function when(at: Date): string {
  const time = at.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  if (at.toDateString() === new Date().toDateString()) return `today at ${time}`;
  return `on ${at.toLocaleDateString("en-GB", { day: "numeric", month: "long" })} at ${time}`;
}
