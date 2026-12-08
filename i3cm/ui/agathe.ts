// Entry of the module's browser code: the frame imports modules/agathe/agathe.js.
// The page `setup` uses it: each fee class with its revenue account, those without one first.
// It only reads; the server checks every request.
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
      // TODO: give the cell of a fee class without a revenue account the warning signal class of the
      // colour scheme once its class names exist. No fixed colour values here.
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

customElements.define("agathe-setup", Setup);
