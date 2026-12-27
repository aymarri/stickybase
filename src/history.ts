/** One change to a note: how it was before and after, and where the cursor was. */
interface Step<State, Cursor> {
  from: State;
  to: State;
  before: Cursor;
  after: Cursor;
  /** Changes in a row with the same group become one step, such as typing in one item. */
  group?: string;
  at: number;
}

const STEPS = 50;
/** A pause in typing this long starts a new step. */
const PAUSE = 1000;

/**
 * Undo and redo for everything in a note.
 *
 * The text boxes have a history of their own in the browser, but it knows nothing about items
 * that come and go, so the two together would undo things in the wrong order.
 */
export class History<State, Cursor> {
  private steps: Step<State, Cursor>[] = [];
  /** How many of the steps are done. The ones after it can be redone. */
  private done = 0;

  constructor(private now: State, private readonly same: (a: State, b: State) => boolean) {}

  get state(): State {
    return this.now;
  }

  /** What `undo` would take back. It is only the same object while nothing else has changed. */
  get last(): unknown {
    return this.steps[this.done - 1];
  }

  get canUndo(): boolean {
    return this.done > 0;
  }

  get canRedo(): boolean {
    return this.done < this.steps.length;
  }

  /**
   * Adds a change. It becomes part of the last step when that has the same `group` and was
   * a moment ago, or when that is the step `with`. Returns false when nothing is different.
   */
  record(to: State, before: Cursor, after: Cursor, how: { group?: string; with?: unknown } = {}): boolean {
    if (this.same(this.now, to)) return false;
    const at = Date.now();
    const last = this.steps[this.done - 1];
    this.steps.length = this.done;
    const { group } = how;
    if (last && (how.with === last || (group && last.group === group && at - last.at < PAUSE))) {
      Object.assign(last, { to, after, at });
    } else {
      this.steps.push({ from: this.now, to, before, after, group, at });
      if (this.steps.length > STEPS) this.steps.shift();
      this.done = this.steps.length;
    }
    this.now = to;
    return true;
  }

  undo(): { state: State; cursor: Cursor } | undefined {
    const step = this.steps[this.done - 1];
    if (!step) return undefined;
    this.done -= 1;
    this.now = step.from;
    return { state: step.from, cursor: step.before };
  }

  redo(): { state: State; cursor: Cursor } | undefined {
    const step = this.steps[this.done];
    if (!step) return undefined;
    this.done += 1;
    // Typing after this must not become part of a step from before.
    step.group = undefined;
    this.now = step.to;
    return { state: step.to, cursor: step.after };
  }
}
