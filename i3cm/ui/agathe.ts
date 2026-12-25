// Entry of the module's browser code: the frame imports modules/agathe/agathe.js.
// The page `setup` uses it: each fee class with its revenue account, those without one first; and the
// view of a fee run, whose button books it. The server checks every request.
import { I3cmElement, el, fetchAll, objectHref } from "@i3cm/ui";

/** A row of a list route: id and display name. */
interface Summary {
  id: string;
  displayName: string;
}

/** Runs `f` over `items` with at most `limit` requests at a time; results in the order of `items`. */
async function inBatches<T, R>(items: T[], f: (item: T) => Promise<R>, limit = 8): Promise<R[]> {
  const out: R[] = [];
  for (let i = 0; i < items.length; i += limit) out.push(...(await Promise.all(items.slice(i, i + limit).map(f))));
  return out;
}

/** Whether a failed request leaves open what became of it: no answer, or an error of the server or a gateway. */
function noOutcome(e: unknown): boolean {
  const status = (e as { status?: number }).status;
  return !status || status >= 500;
}

/** The end of a booking whose outcome could not be learned: it may be valid or not. */
class Unclear extends Error {}

/** Waits `ms` milliseconds. */
const pause = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** The text of an error answer, with its hint where the server gives one. */
function errorText(e: unknown): string {
  const err = e as { description?: string | null; hint?: string | null; message?: string };
  const text = err.description ?? err.message ?? String(e);
  return err.hint ? `${text} ${err.hint}` : text;
}

/**
 * `<agathe-setup>`: the fee classes with their revenue accounts, each a link to the object in the
 * frame, where the treasurer sets the account. A fee run stops on a fee class without one, so these
 * come first.
 */
class Setup extends I3cmElement {
  private loaded = false;

  override update(): void {
    if (!this.api || this.loaded) return;
    this.loaded = true;
    void this.load();
  }

  private link(s: Summary): HTMLElement {
    return el("a", { href: objectHref(s.id) }, s.displayName);
  }

  private async load(): Promise<void> {
    this.replaceChildren(el("p", { class: "agathe-status" }, this.t("agathe-page-loading")));
    try {
      const classes = await fetchAll<Summary>(this.api, "/v1/types/agathe%3AFeeClassPosting/objects");
      const accounts = await inBatches(classes.items, (c) =>
        fetchAll<Summary>(this.api, `/v1/objects/${encodeURIComponent(c.id)}/ends/revenueAccount`));
      const rows = classes.items.map((c, i) => ({ feeClass: c, account: accounts[i].items[0] ?? null }));
      rows.sort((a, b) => Number(a.account !== null) - Number(b.account !== null));
      const truncated = classes.truncated;
      // TODO: give the cell of a fee class without a revenue account the warning class for states
      // once the colour scheme names them. No fixed colour values here.
      this.replaceChildren(
        rows.length
          ? el("table", { class: "agathe-setup" },
            el("tr", {}, el("th", {}, this.t("agathe-setup-fee-class")), el("th", {}, this.t("agathe-setup-revenue-account"))),
            rows.map((r) => el("tr", {},
              el("td", {}, this.link(r.feeClass)),
              el("td", {}, r.account ? this.link(r.account) : el("strong", { class: "agathe-unassigned" }, this.t("agathe-setup-unassigned"))))))
          : el("p", { class: "agathe-status" }, this.t("agathe-setup-none")),
        ...(truncated ? [el("p", { class: "agathe-status" }, this.t("agathe-setup-truncated"))] : []));
    } catch (e) {
      this.replaceChildren(el("p", { class: "agathe-error" }, errorText(e)));
    }
  }
}

/** What a call of the operation `run` with `portion` answers. */
interface Portion {
  done: boolean;
  booked: number;
  skipped: number;
  withoutDebtor: number;
  /** Only of a run with invoices: the entries that get no invoice until their member has billing data. */
  missingDebtor?: { memberNumber: string }[];
}

/**
 * The bookings of this page, per fee run. They belong to the page, not to the element: the frame
 * builds the element anew after a write or when the user comes back, while a booking goes on.
 */
interface Booking {
  state: "running" | "done" | "failed";
  text: string;
}
const bookings = new Map<string, Booking>();
const shown = new Set<Run>();

/**
 * `<agathe-run>`: books a fee run of any size. It opens an explicit transaction, calls `run` in it
 * portion by portion, and ends it: until then nobody else sees any of it, and on an error, or when
 * the browser leaves the page, all of it is thrown away. Only when the outcome of the end cannot be
 * learned, nothing is thrown away, and the text asks to check the run.
 */
class Run extends I3cmElement {
  override update(): void {
    if (!this.api || !this.context?.id) return;
    shown.add(this);
    this.show();
  }

  show(): void {
    const id = this.context?.id;
    if (!id) return;
    const booking = bookings.get(id);
    const status = el("p", { class: booking?.state === "failed" ? "agathe-error" : "agathe-status", role: "status" }, booking?.text ?? "");
    const booked = this.context?.attrs.status === "booked" || booking?.state === "done";
    this.replaceChildren(
      ...(booked ? [] : [el("button", { type: "button", disabled: booking?.state === "running", onclick: () => void this.book(id) }, this.t("agathe-run-action"))]),
      status);
  }

  private set(id: string, state: Booking["state"], text: string): void {
    bookings.set(id, { state, text });
    for (const run of shown) {
      if (!run.isConnected) shown.delete(run);
      else if (run.context?.id === id) run.show();
    }
  }

  private async post<T>(path: string, body: unknown, init: RequestInit = {}): Promise<T> {
    const response = await this.api(path, {
      ...init, method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body),
    });
    return (await response.json()) as T;
  }

  /**
   * The state of the transaction once its end is over: asks again for up to ten minutes while it is
   * ending ("ending" if it still is) or while no answer comes ("unknown"); "refused" if the caller may
   * not ask (any more), for example because the session is over.
   */
  private async settled(tx: string): Promise<string> {
    const until = performance.now() + 10 * 60_000;
    for (;;) {
      const state = await this.api(`/v1/transactions/${tx}`)
        .then(async (r) => ((await r.json()) as { state: string }).state,
          // no answer, or an error of the server or a gateway: ask again; a refusal: give up
          (err) => (noOutcome(err) ? "unknown" : "refused"))
        .catch(() => "unknown"); // an answer that is not the kernel's
      if ((state !== "ending" && state !== "unknown") || performance.now() >= until) return state;
      await pause(2000);
    }
  }

  /**
   * Ends the transaction. When the answer is lost, its state tells whether it became valid. When the
   * transaction is still open then, or because the end ran into a lock (`order.retry`), it is ended
   * again, five times in all; the kernel makes a transaction valid only once. Throws `Unclear` when it
   * cannot learn whether the transaction became valid.
   */
  private async end(tx: string): Promise<void> {
    let anyLost = false;
    for (let attempt = 1; ; attempt++) {
      try {
        await this.post(`/v1/transactions/${tx}/end`, {});
        return;
      } catch (e) {
        const lost = noOutcome(e);
        anyLost ||= lost;
        if (lost) await pause(2000); // the end may only be about to begin
        const state = await this.settled(tx);
        if (state === "committed") return;
        if (state === "ending" || (anyLost && (state === "unknown" || state === "refused"))) throw new Unclear();
        const again = state === "open" && (lost || (e as { error_id?: string | null }).error_id === "order.retry");
        if (!again || attempt >= 5) throw e;
        await pause(attempt * 1000);
      }
    }
  }

  private async book(id: string): Promise<void> {
    if (bookings.get(id)?.state === "running") return;
    this.set(id, "running", this.t("agathe-run-progress", { count: 0 }));
    let tx = "";
    const rollback = (init?: RequestInit) => this.post(`/v1/transactions/${tx}/rollback`, {}, init).catch(() => undefined);
    const leave = () => { if (tx) void rollback({ keepalive: true }); };
    addEventListener("pagehide", leave);
    try {
      tx = encodeURIComponent((await this.post<{ id: string }>("/v1/transactions", {})).id);
      const sum = { booked: 0, skipped: 0, withoutDebtor: 0 };
      const missing: string[] = [];
      for (let done = false; !done;) {
        const p = await this.post<Portion>(`/v1/modules/agathe/ops/run?transaction=${tx}`, { id, portion: true });
        sum.booked += p.booked;
        sum.skipped += p.skipped;
        sum.withoutDebtor += p.withoutDebtor;
        missing.push(...(p.missingDebtor ?? []).map((m) => m.memberNumber));
        done = p.done;
        this.set(id, "running", this.t("agathe-run-progress", { count: sum.booked }));
      }
      this.set(id, "running", this.t("agathe-run-ending", { count: sum.booked }));
      await this.end(tx);
      tx = "";
      const numbers = missing.slice(0, 20).join(", ") + (missing.length > 20 ? ", …" : "");
      this.set(id, "done", [this.t("agathe-run-done", sum), ...(numbers ? [this.t("agathe-run-no-invoice", { count: missing.length, numbers })] : [])].join(" "));
      // the element that began the booking may have been replaced meanwhile
      [...shown].find((run) => run.isConnected && run.context?.id === id)?.changed();
    } catch (e) {
      // an end that may have succeeded is neither rolled back nor called failed
      const unclear = e instanceof Unclear;
      if (tx && !unclear) await rollback();
      this.set(id, "failed", unclear ? this.t("agathe-run-unclear") : errorText(e));
    } finally {
      removeEventListener("pagehide", leave);
    }
  }
}

customElements.define("agathe-setup", Setup);
customElements.define("agathe-run", Run);
