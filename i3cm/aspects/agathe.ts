import { aspect } from "@i3cm/lib";

/*
 * `icons` gives the icon of each type a view shows (files under ui/icons/ of the package), also for
 * types of other modules; inside the view it replaces the icon of the type's default view. An
 * object with several types shows their icons side by side, ordered by the types' icon weight.
 */

/** Fee runs by year, with the entries they booked. */
export const feeRuns = aspect("feeRuns", {
  entry: { type: "agathe:FeeRun", groupBy: ["year.toString()"] },
  icons: { "agathe:FeeRun": "fee-run.svg" },
  nodes: {
    "agathe:FeeRun": {
      attributes: { year: "year", postingDate: "postingDate", reminderDate: "reminderDate", status: "status", bookingText: "bookingText",
        withInvoices: "withInvoices", entryCount: "entries.count()" },
      tabs: {
        receivablesAccount: { path: "receivablesAccount" },
        entries: { path: "entries", columns: { documentNumber: "documentNumber", status: "status", invoiceState: "invoiceState",
          debtorCount: "debtor.count()" } },
      },
    },
  },
});

/** Fee classes without a revenue account: a fee run stops on them. */
export const unassigned = aspect("unassigned", {
  entry: { type: "agathe:FeeClassPosting", where: "@unassigned" },
  icons: { "agathe:FeeClassPosting": "fee-class-posting.svg", "members:FeeClass": "fee-class.svg" },
  nodes: {
    "agathe:FeeClassPosting": { attributes: { name: "name", annualFee: "annualFee", active: "active" } },
  },
});

/** Fee classes with their revenue account. */
export const feeClasses = aspect("feeClasses", {
  entry: { type: "agathe:FeeClassPosting" },
  icons: { "agathe:FeeClassPosting": "fee-class-posting.svg", "members:FeeClass": "fee-class.svg" },
  nodes: {
    "agathe:FeeClassPosting": {
      attributes: { name: "name", annualFee: "annualFee", active: "active" },
      tabs: { revenueAccount: { path: "revenueAccount", columns: { number: "number", name: "name" } } },
    },
  },
});
