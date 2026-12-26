import { el } from "./dom";

/** What the app says about updates. The names match `Status` in src-tauri/src/update/mod.rs. */
export type Status =
  | { state: "idle" }
  | { state: "checking" }
  | { state: "byHand" }
  | { state: "newest" }
  | { state: "available"; version: string; notes: string }
  | { state: "downloading"; percent: number | null }
  | { state: "installing" }
  | { state: "problem"; message: string };

export interface UpdateActions {
  check(): Promise<Status>;
  /** What happens next arrives through `show`. */
  install(): Promise<void>;
}

/** The part of the About page that looks for a new version. Nothing here runs without a click. */
export class UpdatePanel {
  private readonly text = el("p", { role: "status" });
  private readonly bar = el("progress", { max: "100", "aria-label": "Download" });
  private readonly notes = el("pre", { tabindex: "0", "aria-label": "What is new" });
  private readonly hint = el("p", { class: "hint" });
  private readonly main = el("button", { type: "button", click: () => this.press() });
  // The page opens every address that has a name like this in the browser.
  private readonly versions = el("button", { type: "button", "data-page": "releases" }, "See all versions");
  private press: () => void = () => {};

  constructor(root: HTMLElement, private readonly actions: UpdateActions) {
    root.replaceChildren(
      this.text,
      this.bar,
      this.notes,
      this.hint,
      el("p", { class: "actions" }, this.main, this.versions),
    );
    this.show({ state: "idle" });
  }

  async check(): Promise<void> {
    this.show({ state: "checking" });
    try {
      this.show(await this.actions.check());
    } catch (error) {
      this.show({ state: "problem", message: `That did not work: ${String(error)}` });
    }
  }

  show(status: Status): void {
    const check = () => void this.check();
    switch (status.state) {
      case "idle":
        return this.draw("", { button: "Check for updates", press: check, hint: "Stickybase only looks for updates when you click this." });
      case "checking":
        return this.draw("Asking GitHub for the newest version…");
      case "byHand":
        return this.draw("On a Mac, you install updates yourself.", {
          hint: "Download the newest version, quit Stickybase, and drag the new one into Applications. Your notes stay.",
          versions: true,
        });
      case "newest":
        return this.draw("You have the newest version.", { button: "Check again", press: check });
      case "available":
        return this.draw(`Version ${status.version} is available.`, {
          button: "Update and restart",
          press: () => {
            this.show({ state: "downloading", percent: null });
            void this.actions.install().catch((error) =>
              this.show({ state: "problem", message: `That did not work: ${String(error)}` }),
            );
          },
          notes: status.notes.trim(),
          hint: "Stickybase saves your notes, closes for a few seconds and opens again.",
        });
      case "downloading":
        return this.draw("Downloading the update…", { percent: status.percent });
      case "installing":
        return this.draw("Installing. Stickybase will close and open again.");
      case "problem":
        return this.draw(status.message, { button: "Try again", press: check, versions: true });
    }
  }

  private draw(
    text: string,
    more: {
      button?: string;
      press?: () => void;
      hint?: string;
      notes?: string;
      percent?: number | null;
      versions?: boolean;
    } = {},
  ): void {
    this.text.textContent = text;
    this.main.textContent = more.button ?? "";
    this.main.hidden = !more.button;
    this.press = more.press ?? (() => {});
    this.hint.textContent = more.hint ?? "";
    this.notes.textContent = more.notes ?? "";
    this.notes.hidden = !more.notes;
    this.versions.hidden = !more.versions;
    this.bar.hidden = more.percent === undefined;
    // Without a value the bar moves back and forth.
    if (more.percent == null) this.bar.removeAttribute("value");
    else this.bar.value = more.percent;
  }
}
