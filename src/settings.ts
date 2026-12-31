import { el } from "./dom";
import { FindKeysSetting, type FindKeys } from "./find-keys";
import type { Style } from "./model";
import { PhoneSetting, type Phone, type PhoneActions } from "./phone";
import { lookFields } from "./style-panel";

export interface NewNotes extends Style {
  finishedLast: boolean;
}

/** One copy of all notes. The names match `Copy` in src-tauri/src/storage/copies.rs. */
export interface Copy {
  name: string;
  /** Like 2026-12-27. */
  day: string;
  /** Like 140509, only for a copy made just before going back to another one. */
  time: string | null;
  notes: string[];
}

export interface Settings {
  startAtLogin: boolean;
  newNotes: NewNotes;
  findKeys: FindKeys;
  copies: Copy[];
  deleted: number;
  phone: Phone;
}

export interface SettingsActions extends PhoneActions {
  load(): Promise<Settings>;
  /** Gives what is really set. */
  setStartAtLogin(on: boolean): Promise<boolean>;
  setNewNotes(newNotes: NewNotes): Promise<void>;
  /** Fails with a reason when the keys can't be used. The old ones then stay. */
  setFindKeys(keys: string | null): Promise<void>;
  useCopy(name: string): Promise<void>;
  forgetDeleted(): Promise<void>;
  fonts(): Promise<string[]>;
}

const NOT_CHANGED =
  "That did not work, and your notes have not been changed. Your disk may be full, or another program may be using the notes file.";
const NOT_REMOVED =
  "Not everything could be removed. Another program may be using one of the files. Wait a moment and try again.";

/** The Settings page. */
export class SettingsPage {
  private readonly login = el("input", {
    type: "checkbox",
    change: () => void this.actions.setStartAtLogin(this.login.checked).then((on) => (this.login.checked = on)),
  });
  private readonly findKeys = new FindKeysSetting((keys) => this.actions.setFindKeys(keys));
  private readonly phone: PhoneSetting;
  private readonly look = el("div", { class: "look" });
  private readonly copies = el("ul", { class: "copies" });
  private readonly deleted = el("p", {});
  private readonly forget = el("div", { class: "ask" });
  private readonly said = el("p", { role: "status", class: "said" });
  private lookOf = "";

  constructor(private readonly root: HTMLElement, private readonly actions: SettingsActions) {
    this.phone = new PhoneSetting(actions, () => this.lookAtPhone());
    root.replaceChildren(
      el("h1", {}, "Settings"),
      el("label", { class: "switch" }, this.login, "Start at login"),

      el("h2", {}, "Find or add"),
      this.findKeys.root,

      el("h2", {}, "New notes"),
      el(
        "p",
        {},
        "How a note looks when you make it from the Stickybase icon's menu. A note that you make with the plus button copies the note you clicked it on.",
      ),
      this.look,

      el("h2", {}, "Phone"),
      this.phone.root,

      el("h2", {}, "Back up your notes"),
      el(
        "p",
        {},
        "All your notes are in one file, notes.json. To keep a copy of your own, open its folder, quit Stickybase and copy the file somewhere safe.",
      ),
      // The click is handled in info.ts, together with the same button in Help.
      el("p", { class: "actions" }, el("button", { type: "button", "data-do": "open_notes_folder" }, "Open the notes folder")),

      el("h2", {}, "Copies of your notes"),
      el(
        "p",
        {},
        "On each day that you change something, Stickybase first keeps a copy of all your notes as they were. It keeps the last 7 of these, on this computer only.",
      ),
      this.said,
      this.copies,

      el("h2", {}, "Deleted notes"),
      this.deleted,
      this.forget,
    );
  }

  async refresh(): Promise<void> {
    this.show(await this.actions.load());
  }

  /** For when something may have changed elsewhere. A question that is open stays, also when
      someone opened it while this was still loading. */
  async lookAgain(): Promise<void> {
    if (this.isAsking()) return;
    const settings = await this.actions.load();
    if (!this.isAsking()) this.show(settings);
  }

  /** For when only that part has changed. The rest of the page stays as it is. */
  async lookAtPhone(): Promise<void> {
    this.phone.show((await this.actions.load()).phone);
  }

  private isAsking(): boolean {
    return this.root.querySelector(".question") !== null;
  }

  private show(settings: Settings): void {
    this.login.checked = settings.startAtLogin;
    this.findKeys.show(settings.findKeys);
    this.phone.show(settings.phone);
    this.showLook(settings.newNotes);
    this.copies.replaceChildren(
      ...(settings.copies.length
        ? settings.copies.map((copy) => this.copy(copy))
        : [el("li", {}, "There are no copies yet. The first one is made on the next day that you change something.")]),
    );
    const { deleted } = settings;
    const now = deleted === 0 ? "There are none now." : deleted === 1 ? "There is one now." : `There are ${deleted} now.`;
    this.deleted.textContent = `Stickybase keeps your last 10 deleted notes for 30 days, so that Bring back deleted note in the icon's menu can return them. ${now} What you deleted can also still be in the copies above.`;
    const nothing = deleted === 0 && settings.copies.length === 0;
    this.forget.replaceChildren(
      ...(nothing
        ? []
        : [
            this.ask(
              "Remove deleted notes and old copies",
              "This removes all deleted notes, every copy in the list above and any damaged files that were set aside. The notes on your desktop stay. It can't be undone.",
              "Remove for good",
              async () => {
                await this.run(() => this.actions.forgetDeleted(), "Deleted notes and old copies are gone.", NOT_REMOVED);
              },
            ),
          ]),
    );
  }

  /** Only when something is different, so that it doesn't close a list that is open. */
  private showLook(newNotes: NewNotes): void {
    const now = JSON.stringify(newNotes);
    if (now === this.lookOf) return;
    this.lookOf = now;
    const save = (part: Partial<NewNotes>) => {
      newNotes = { ...newNotes, ...part };
      this.lookOf = JSON.stringify(newNotes);
      void this.actions.setNewNotes(newNotes);
    };
    const finished = el("input", { type: "checkbox", change: () => save({ finishedLast: finished.checked }) });
    finished.checked = newNotes.finishedLast;
    this.look.replaceChildren(
      ...lookFields(newNotes, save, () => this.actions.fonts()),
      el("label", { class: "switch" }, finished, "Move finished items to the bottom"),
    );
  }

  private copy({ name, day, time, notes }: Copy): HTMLElement {
    const date = dayName(day);
    const title = time ? `Before you went back, on ${date} at ${time.slice(0, 2)}:${time.slice(2, 4)}` : date;
    const names = notes.map((note) => note || "Blank note");
    const count = notes.length === 1 ? "1 note" : `${notes.length} notes`;
    const listed = names.length > 4 ? `${names.slice(0, 4).join(", ")} and more` : names.join(", ");
    return el(
      "li",
      {},
      el("div", {}, el("b", {}, title), el("p", { class: "hint" }, names.length ? `${count}: ${listed}` : "No notes")),
      this.ask(
        "Use these notes",
        "This replaces all the notes on your desktop with these. The notes you have now are added to this list first, so you can go back.",
        "Replace my notes",
        () => this.run(() => this.actions.useCopy(name), `Your notes are now the ones from ${date}.`, NOT_CHANGED),
        title,
      ),
    );
  }

  private async run(action: () => Promise<void>, done: string, failed: string): Promise<void> {
    this.said.textContent = "One moment…";
    try {
      await action();
      this.said.textContent = done;
    } catch {
      this.said.textContent = failed;
    }
    await this.refresh();
    this.said.scrollIntoView?.({ block: "nearest" });
  }

  /** A button that asks first. */
  private ask(name: string, question: string, yes: string, act: () => Promise<void>, about = ""): HTMLElement {
    const root = el("div", { class: "ask" });
    const start = el(
      "button",
      { type: "button", "aria-label": about ? `${name}: ${about}` : name, click: () => open() },
      name,
    );
    const open = () => {
      const no = el("button", { type: "button", class: "quiet", click: () => close() }, "Cancel");
      const go = el(
        "button",
        {
          type: "button",
          click: () => {
            go.disabled = no.disabled = true;
            void act();
          },
        },
        yes,
      );
      root.replaceChildren(
        el("div", { class: "question", role: "group", "aria-label": question }, el("p", {}, question), el("p", { class: "actions" }, go, no)),
      );
      no.focus();
    };
    const close = () => {
      root.replaceChildren(start);
      start.focus();
    };
    root.append(start);
    return root;
  }
}

/** Like "Sunday 27 December". */
export function dayName(day: string): string {
  const [year, month, date] = day.split("-").map(Number) as [number, number, number];
  const at = new Date(year, month - 1, date);
  const thisYear = year === new Date().getFullYear();
  const words = at.toLocaleDateString("en-GB", { weekday: "long", day: "numeric", month: "long" });
  return thisYear ? words : `${words} ${year}`;
}
