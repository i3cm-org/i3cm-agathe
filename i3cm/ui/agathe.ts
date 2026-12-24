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
 * the browser leaves the page, all of it is thrown away.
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

  /** Ends the transaction. When the answer is lost, its state tells whether it became valid. */
  private async end(tx: string): Promise<void> {
    try {
      await this.post(`/v1/transactions/${tx}/end`, {});
    } catch (e) {
      for (let i = 0; i < 150; i++) {
        const state = await this.api(`/v1/transactions/${tx}`)
          .then(async (r) => ((await r.json()) as { state: string }).state,
            // no answer: ask again; an error answer: give up
            (err) => ((err as { status?: number }).status ? "refused" : "unknown"));
        if (state === "committed") return;
        if (state !== "ending" && state !== "unknown") break;
        await new Promise((resolve) => setTimeout(resolve, 2000));
      }
      throw e;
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
      for (let done = false; !done;) {
        const p = await this.post<Portion>(`/v1/modules/agathe/ops/run?transaction=${tx}`, { id, portion: true });
        sum.booked += p.booked;
        sum.skipped += p.skipped;
        sum.withoutDebtor += p.withoutDebtor;
        done = p.done;
        this.set(id, "running", this.t("agathe-run-progress", { count: sum.booked }));
      }
      this.set(id, "running", this.t("agathe-run-ending", { count: sum.booked }));
      await this.end(tx);
      tx = "";
      this.set(id, "done", this.t("agathe-run-done", sum));
      // the element that began the booking may have been replaced meanwhile
      [...shown].find((run) => run.isConnected && run.context?.id === id)?.changed();
    } catch (e) {
      if (tx) await rollback();
      this.set(id, "failed", errorText(e));
    } finally {
      removeEventListener("pagehide", leave);
    }
  }
}

customElements.define("agathe-setup", Setup);
customElements.define("agathe-run", Run);
